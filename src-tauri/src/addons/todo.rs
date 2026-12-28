//! Todo tasks and completed occurrences live in their own SQLite database.
use crate::state::ClockState;
use super::todo_management::TodoSnapshot;
use super::todo_management::{apply_dependencies_tx,apply_future_dependencies_tx};
use chrono::{Datelike, Duration, Local, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use std::{
    path::Path,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::Emitter;
use uuid::Uuid;

const RECENT_MS: i64 = 180_000;

#[derive(Clone, Serialize)]
pub(crate) struct TodoTask {
    id: String,
    series_id: String,
    name: String,
    description: String,
    due_date: Option<String>,
    repeat_kind: String,
    repeat_days: Vec<u8>,
    completed_at_ms: Option<i64>,
    created_at_ms: i64,
    recurrence_head: bool,
    anchor_day: Option<u32>,
    project_id: Option<String>,
    due_time: Option<String>,
    priority: String,
    status: String,
    previous_status: String,
    manual_order: i64,
    tags: Vec<String>,
    notify_overdue: bool,
    repeat_end_date: Option<String>,
}

#[derive(Clone, Serialize)]
pub(crate) struct TodoEditorRequest {
    pub(crate) task: Option<TodoTask>,
    pub(crate) project_id: Option<String>,
    pub(crate) edit_future: bool,
}

#[derive(Deserialize)]
pub(crate) struct TodoInput {
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    due_date: Option<String>,
    #[serde(default = "no_repeat")]
    repeat_kind: String,
    #[serde(default)]
    repeat_days: Vec<u8>,
    #[serde(default)]
    project_id: Option<String>,
    #[serde(default)]
    due_time: Option<String>,
    #[serde(default = "normal_priority")]
    priority: String,
    #[serde(default = "no_status")]
    status: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    notify_overdue: bool,
    #[serde(default)]
    repeat_end_date: Option<String>,
    #[serde(default)]
    prerequisites: Option<Vec<String>>,
}

fn normal_priority() -> String { "medium".into() }
fn no_status() -> String { "no".into() }

fn no_repeat() -> String {
    "none".into()
}
pub(crate) fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}
fn db_error(error: impl std::fmt::Display) -> String {
    format!("Todo database: {error}")
}
pub(crate) fn detach_series_tasks(connection: &Connection, series_id: &str) -> Result<(), String> {
    connection.execute("UPDATE todo_task SET series_id=id,repeat_kind='none',repeat_days='[]',
        repeat_end_date=NULL,anchor_day=NULL,
        recurrence_head=CASE WHEN completed_at_ms IS NULL THEN 1 ELSE 0 END
        WHERE series_id=?1", [series_id]).map_err(db_error)?;
    Ok(())
}
fn parse_date(text: &str) -> Result<NaiveDate, String> {
    if text.len() != 10 {
        return Err("Due date must be YYYY-MM-DD".into());
    }
    NaiveDate::parse_from_str(text, "%Y-%m-%d").map_err(|_| "Invalid due date".into())
}
fn validate(input: &mut TodoInput) -> Result<(), String> {
    input.name = input.name.trim().into();
    input.description = input.description.trim().into();
    if input.name.is_empty() || input.name.chars().count() > 160 {
        return Err("Todo name must be 1–160 characters".into());
    }
    if input.description.chars().count() > 4000 {
        return Err("Todo description is too long".into());
    }
    if !matches!(input.priority.as_str(), "high" | "medium" | "low") {
        return Err("Invalid Todo priority".into());
    }
    if !matches!(input.status.as_str(), "no" | "in_progress") {
        return Err("Invalid active Todo status".into());
    }
    if let Some(time) = input.due_time.as_deref() {
        if time.len() != 5 || chrono::NaiveTime::parse_from_str(time, "%H:%M").is_err() {
            return Err("Due time must be HH:MM".into());
        }
        if input.due_date.is_none() {
            return Err("Due time requires a due date".into());
        }
    }
    if input.notify_overdue && input.due_date.is_none() { return Err("Overdue alert requires a due date".into()); }
    if input.tags.len() > 20 || input.tags.iter().any(|tag| tag.trim().is_empty() || tag.chars().count() > 40) {
        return Err("Invalid Todo tags".into());
    }
    if input.prerequisites.as_ref().is_some_and(|ids| ids.len()>100) { return Err("Too many Todo dependencies".into()); }
    if !matches!(
        input.repeat_kind.as_str(),
        "none" | "daily" | "weekly" | "monthly"
    ) {
        return Err("Invalid Todo repeat".into());
    }
    if input.repeat_days.len() > 7
        || input.repeat_days.iter().any(|day| *day > 6)
        || input
            .repeat_days
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len()
            != input.repeat_days.len()
    {
        return Err("Invalid repeat weekdays".into());
    }
    if !input.repeat_days.is_empty() && !matches!(input.repeat_kind.as_str(), "daily" | "weekly") {
        return Err("Weekdays require daily or weekly repeat".into());
    }
    if let Some(date) = &input.due_date {
        parse_date(date)?;
    }
    if let Some(end) = &input.repeat_end_date {
        let end = parse_date(end)?;
        if input.repeat_kind == "none" { return Err("Repeat end needs a repeating task".into()); }
        if input.due_date.as_deref().map(parse_date).transpose()?.is_some_and(|start| end < start) {
            return Err("Repeat end must not precede due date".into());
        }
    }
    if input.repeat_kind != "none" {
        let start = input
            .due_date
            .as_deref()
            .map(parse_date)
            .transpose()?
            .unwrap_or_else(|| Local::now().date_naive());
        let first = if input.repeat_days.is_empty() {
            start
        } else {
            (0..7)
                .map(|days| start + Duration::days(days))
                .find(|date| {
                    input
                        .repeat_days
                        .contains(&(date.weekday().num_days_from_monday() as u8))
                })
                .ok_or("No selected weekday")?
        };
        input.due_date = Some(first.format("%Y-%m-%d").to_string());
        if input.repeat_end_date.as_deref().map(parse_date).transpose()?.is_some_and(|end| end < first) {
            return Err("Repeat end must not precede first occurrence".into());
        }
    }
    Ok(())
}
pub(crate) fn read_task(row: &Row<'_>) -> rusqlite::Result<TodoTask> {
    let days: String = row.get(6)?;
    Ok(TodoTask {
        id: row.get(0)?,
        series_id: row.get(1)?,
        name: row.get(2)?,
        description: row.get(3)?,
        due_date: row.get(4)?,
        repeat_kind: row.get(5)?,
        repeat_days: serde_json::from_str(&days).unwrap_or_default(),
        completed_at_ms: row.get(7)?,
        created_at_ms: row.get(8)?,
        recurrence_head: row.get(9)?,
        anchor_day: row.get(10)?,
        project_id: row.get(11)?,
        due_time: row.get(12)?,
        priority: row.get(13)?,
        status: row.get(14)?,
        previous_status: row.get(15)?,
        manual_order: row.get(16)?,
        tags: serde_json::from_str(&row.get::<_, String>(17)?).unwrap_or_default(),
        notify_overdue: row.get(18)?,
        repeat_end_date: row.get(19)?,
    })
}
pub(crate) struct TodoDatabase {
    pub(crate) connection: Connection,
}
impl TodoDatabase {
    fn check_input_refs(&self, input: &TodoInput) -> Result<(), String> {
        if let Some(id) = input.project_id.as_deref() {
            let exists: bool = self.connection.query_row("SELECT EXISTS(SELECT 1 FROM todo_project WHERE id=?1)", [id], |row| row.get(0)).map_err(db_error)?;
            if !exists { return Err("Todo project no longer exists".into()); }
        }
        let mut seen = std::collections::HashSet::new();
        for tag in &input.tags {
            if !seen.insert(tag.to_lowercase()) { return Err("Duplicate Todo tag".into()); }
            let exists: bool = self.connection.query_row(
                "SELECT EXISTS(SELECT 1 FROM todo_tag WHERE project_id IS ?1 AND name=?2 COLLATE NOCASE)",
                params![input.project_id,tag], |row| row.get(0)).map_err(db_error)?;
            if !exists { return Err("Todo tag no longer exists in this project".into()); }
        }
        Ok(())
    }
    pub(crate) fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(db_error)?;
        }
        let mut connection = Connection::open(path).map_err(db_error)?;
        connection
            .execute_batch("PRAGMA busy_timeout=5000;")
            .map_err(db_error)?;
        let version: i64 = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .map_err(db_error)?;
        if version > 8 {
            return Err(format!(
                "Todo database schema {version} is newer than this build"
            ));
        }
        if version == 0 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
        CREATE TABLE todo_task (
            id TEXT PRIMARY KEY, series_id TEXT NOT NULL, name TEXT NOT NULL,
            description TEXT NOT NULL, due_date TEXT, repeat_kind TEXT NOT NULL,
            repeat_days TEXT NOT NULL, completed_at_ms INTEGER, created_at_ms INTEGER NOT NULL,
            recurrence_head INTEGER NOT NULL DEFAULT 1, anchor_day INTEGER
        ); CREATE INDEX IF NOT EXISTS todo_pending ON todo_task(completed_at_ms, due_date);
        CREATE INDEX todo_archive ON todo_task(completed_at_ms DESC);
        CREATE UNIQUE INDEX todo_recurrence_head ON todo_task(series_id) WHERE recurrence_head=1;
        PRAGMA user_version=2;
        COMMIT;",
                )
                .map_err(db_error)?;
        }
        if version == 1 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                ALTER TABLE todo_task ADD COLUMN recurrence_head INTEGER NOT NULL DEFAULT 0;
                ALTER TABLE todo_task ADD COLUMN anchor_day INTEGER;
                UPDATE todo_task SET recurrence_head=1 WHERE rowid IN
                    (SELECT MAX(rowid) FROM todo_task GROUP BY series_id);
                UPDATE todo_task SET anchor_day=(SELECT CAST(substr(first.due_date,9,2) AS INTEGER)
                    FROM todo_task AS first WHERE first.series_id=todo_task.series_id
                    ORDER BY first.rowid LIMIT 1);
                CREATE UNIQUE INDEX todo_recurrence_head ON todo_task(series_id) WHERE recurrence_head=1;
                PRAGMA user_version=2; COMMIT;",
                )
                .map_err(db_error)?;
        }
        if version < 3 {
            connection.execute_batch("BEGIN IMMEDIATE;
                ALTER TABLE todo_task ADD COLUMN project_id TEXT;
                ALTER TABLE todo_task ADD COLUMN due_time TEXT;
                ALTER TABLE todo_task ADD COLUMN priority TEXT NOT NULL DEFAULT 'medium';
                ALTER TABLE todo_task ADD COLUMN status TEXT NOT NULL DEFAULT 'no';
                ALTER TABLE todo_task ADD COLUMN previous_status TEXT NOT NULL DEFAULT 'no';
                ALTER TABLE todo_task ADD COLUMN manual_order INTEGER NOT NULL DEFAULT 0;
                ALTER TABLE todo_task ADD COLUMN tags TEXT NOT NULL DEFAULT '[]';
                ALTER TABLE todo_task ADD COLUMN notify_overdue INTEGER NOT NULL DEFAULT 0;
                UPDATE todo_task SET status='completed' WHERE completed_at_ms IS NOT NULL;
                UPDATE todo_task SET manual_order=rowid;
                CREATE TABLE todo_project (id TEXT PRIMARY KEY, name TEXT NOT NULL, color TEXT NOT NULL, manual_order INTEGER NOT NULL);
                CREATE TABLE todo_tag (id TEXT PRIMARY KEY, project_id TEXT, name TEXT NOT NULL COLLATE NOCASE);
                CREATE UNIQUE INDEX todo_tag_name ON todo_tag(COALESCE(project_id,''), name);
                CREATE TABLE todo_dependency (prerequisite_id TEXT NOT NULL, dependent_id TEXT NOT NULL,
                    PRIMARY KEY(prerequisite_id,dependent_id), CHECK(prerequisite_id<>dependent_id));
                CREATE INDEX todo_dependency_dependent ON todo_dependency(dependent_id);
                PRAGMA user_version=3; COMMIT;").map_err(db_error)?;
        }
        if version < 4 {
            connection.execute_batch("BEGIN IMMEDIATE;
                ALTER TABLE todo_task ADD COLUMN repeat_end_date TEXT;
                CREATE TABLE todo_series (
                    id TEXT PRIMARY KEY, last_generated TEXT NOT NULL, start_date TEXT NOT NULL,
                    end_date TEXT, name TEXT NOT NULL, description TEXT NOT NULL, project_id TEXT,
                    due_time TEXT, priority TEXT NOT NULL, tags TEXT NOT NULL,
                    notify_overdue INTEGER NOT NULL, repeat_kind TEXT NOT NULL,
                    repeat_days TEXT NOT NULL, anchor_day INTEGER NOT NULL, active INTEGER NOT NULL DEFAULT 1
                );
                INSERT INTO todo_series
                    (id,last_generated,start_date,end_date,name,description,project_id,due_time,priority,tags,notify_overdue,repeat_kind,repeat_days,anchor_day)
                SELECT t.series_id,
                    (SELECT MAX(due_date) FROM todo_task x WHERE x.series_id=t.series_id),
                    (SELECT MIN(due_date) FROM todo_task x WHERE x.series_id=t.series_id),
                    NULL,t.name,t.description,t.project_id,t.due_time,t.priority,t.tags,t.notify_overdue,
                    t.repeat_kind,t.repeat_days,COALESCE(t.anchor_day,CAST(substr(t.due_date,9,2) AS INTEGER))
                FROM todo_task t WHERE t.recurrence_head=1 AND t.repeat_kind<>'none';
                CREATE TABLE todo_series_dependency (
                    prerequisite_series_id TEXT NOT NULL, dependent_series_id TEXT NOT NULL,
                    PRIMARY KEY(prerequisite_series_id,dependent_series_id));
                CREATE TABLE todo_generation_state (
                    id INTEGER PRIMARY KEY CHECK(id=1), last_check_day TEXT, pending_id TEXT,
                    pending_count INTEGER NOT NULL DEFAULT 0, pending_through TEXT, approved_through TEXT);
                INSERT INTO todo_generation_state(id) VALUES(1);
                PRAGMA user_version=4; COMMIT;").map_err(db_error)?;
        }
        if version < 5 {
            connection.execute_batch("BEGIN IMMEDIATE;
                ALTER TABLE todo_task ADD COLUMN overdue_notice_sent INTEGER NOT NULL DEFAULT 0;
                PRAGMA user_version=5; COMMIT;").map_err(db_error)?;
        }
        if version < 6 {
            connection.execute_batch("BEGIN IMMEDIATE;
                ALTER TABLE todo_task ADD COLUMN archive_ready_at_ms INTEGER;
                ALTER TABLE todo_task ADD COLUMN archive_had_links INTEGER NOT NULL DEFAULT 0;
                UPDATE todo_task SET archive_had_links=1 WHERE id IN
                    (SELECT prerequisite_id FROM todo_dependency UNION SELECT dependent_id FROM todo_dependency);
                ALTER TABLE todo_series ADD COLUMN paused INTEGER NOT NULL DEFAULT 0;
                CREATE TABLE todo_preferences (id INTEGER PRIMARY KEY CHECK(id=1),
                    archive_retention TEXT NOT NULL DEFAULT 'never');
                INSERT INTO todo_preferences(id) VALUES(1);
                CREATE INDEX todo_archive_ready ON todo_task(archive_ready_at_ms);
                PRAGMA user_version=6; COMMIT;").map_err(db_error)?;
        }
        if version < 7 {
            connection.execute_batch("BEGIN IMMEDIATE;
                ALTER TABLE todo_series ADD COLUMN removed INTEGER NOT NULL DEFAULT 0;
                PRAGMA user_version=7; COMMIT;").map_err(db_error)?;
        }
        if version < 8 {
            let tx = connection.transaction().map_err(db_error)?;
            let removed = tx.prepare("SELECT id FROM todo_series WHERE removed=1").map_err(db_error)?
                .query_map([], |row| row.get::<_, String>(0)).map_err(db_error)?
                .collect::<rusqlite::Result<Vec<_>>>().map_err(db_error)?;
            for id in removed { detach_series_tasks(&tx, &id)?; }
            tx.execute_batch("PRAGMA user_version=8;").map_err(db_error)?;
            tx.commit().map_err(db_error)?;
        }
        Ok(Self { connection })
    }
    pub(crate) fn list(&self, archive: bool) -> Result<Vec<TodoTask>, String> {
        let cutoff = now_ms() - RECENT_MS;
        let sql = if archive {
            "SELECT id,series_id,name,description,due_date,repeat_kind,repeat_days,completed_at_ms,created_at_ms,recurrence_head,anchor_day,project_id,due_time,priority,status,previous_status,manual_order,tags,notify_overdue,repeat_end_date
             FROM todo_task WHERE completed_at_ms IS NOT NULL AND completed_at_ms <= ?1
             ORDER BY completed_at_ms DESC"
        } else {
            "SELECT id,series_id,name,description,due_date,repeat_kind,repeat_days,completed_at_ms,created_at_ms,recurrence_head,anchor_day,project_id,due_time,priority,status,previous_status,manual_order,tags,notify_overdue,repeat_end_date
             FROM todo_task WHERE completed_at_ms IS NULL OR completed_at_ms > ?1
             ORDER BY completed_at_ms IS NOT NULL, due_date IS NOT NULL, due_date, created_at_ms"
        };
        let mut statement = self.connection.prepare(sql).map_err(db_error)?;
        let rows = statement.query_map([cutoff], read_task).map_err(db_error)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(db_error)
    }
    pub(crate) fn active(&self, id: &str) -> Result<TodoTask, String> {
        self.connection.query_row("SELECT id,series_id,name,description,due_date,repeat_kind,repeat_days,completed_at_ms,created_at_ms,recurrence_head,anchor_day,project_id,due_time,priority,status,previous_status,manual_order,tags,notify_overdue,repeat_end_date
            FROM todo_task WHERE id=?1 AND completed_at_ms IS NULL", [id], read_task)
            .optional().map_err(db_error)?.ok_or("Todo is no longer active".into())
    }
    fn create(&mut self, mut input: TodoInput) -> Result<Vec<TodoTask>, String> {
        validate(&mut input)?;
        self.check_input_refs(&input)?;
        let id = Uuid::new_v4().to_string();
        let repeat_days = serde_json::to_string(&input.repeat_days).map_err(db_error)?;
        let tags = serde_json::to_string(&input.tags).map_err(db_error)?;
        let anchor_day = input.due_date.as_deref().map(parse_date).transpose()?.map(|date| date.day());
        let manual_order: i64 = self.connection.query_row(
            "SELECT COALESCE(MAX(manual_order),0)+1 FROM todo_task WHERE project_id IS ?1",
            params![input.project_id], |row| row.get(0)).map_err(db_error)?;
        let tx = self.connection.transaction().map_err(db_error)?;
        tx.execute(
            "INSERT INTO todo_task (id,series_id,name,description,due_date,repeat_kind,repeat_days,completed_at_ms,created_at_ms,recurrence_head,anchor_day,project_id,due_time,priority,status,previous_status,manual_order,tags,notify_overdue,repeat_end_date)
             VALUES (?1,?1,?2,?3,?4,?5,?6,NULL,?7,1,?8,?9,?10,?11,?12,?12,?13,?14,?15,?16)",
            params![id, input.name, input.description, input.due_date, input.repeat_kind,
                repeat_days, now_ms(), anchor_day, input.project_id, input.due_time,
                input.priority, input.status, manual_order, tags, input.notify_overdue, input.repeat_end_date]
        ).map_err(db_error)?;
        if input.repeat_kind != "none" {
            tx.execute("INSERT INTO todo_series
                (id,last_generated,start_date,end_date,name,description,project_id,due_time,priority,tags,notify_overdue,repeat_kind,repeat_days,anchor_day)
                VALUES (?1,?2,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
                params![id, input.due_date, input.repeat_end_date, input.name, input.description,
                    input.project_id, input.due_time, input.priority, tags, input.notify_overdue,
                    input.repeat_kind, repeat_days, anchor_day]).map_err(db_error)?;
        }
        if let Some(prerequisites) = &input.prerequisites {
            apply_dependencies_tx(&tx,&id,prerequisites)?;
            if input.repeat_kind!="none" { apply_future_dependencies_tx(&tx,&id,prerequisites,false)?; }
        }
        tx.commit().map_err(db_error)?;
        self.list(false)
    }
    fn update(&mut self, id: &str, mut input: TodoInput) -> Result<Vec<TodoTask>, String> {
        validate(&mut input)?;
        self.check_input_refs(&input)?;
        let previous = self.active(id)?;
        if input.project_id != previous.project_id { return Err("Use Move to project to preserve dependencies".into()); }
        if previous.repeat_kind != input.repeat_kind || previous.repeat_days != input.repeat_days || previous.repeat_end_date != input.repeat_end_date {
            return Err("Change a repeat rule with This and future".into());
        }
        let tx = self.connection.transaction().map_err(db_error)?;
        let changed = tx.execute("UPDATE todo_task SET name=?2,description=?3,due_date=?4,due_time=?5,
            priority=?6,status=?7,tags=?8,notify_overdue=?9,
            overdue_notice_sent=CASE WHEN due_date IS NOT ?4 OR due_time IS NOT ?5 THEN 0 ELSE overdue_notice_sent END
            WHERE id=?1 AND completed_at_ms IS NULL",
            params![id,input.name,input.description,input.due_date,input.due_time,input.priority,input.status,
                serde_json::to_string(&input.tags).map_err(db_error)?,input.notify_overdue]).map_err(db_error)?;
        if changed == 0 {
            return Err("Todo is no longer active".into());
        }
        if let Some(prerequisites) = &input.prerequisites {
            apply_dependencies_tx(&tx,id,prerequisites)?;
        }
        tx.commit().map_err(db_error)?;
        self.list(false)
    }
    fn update_future(&mut self, id: &str, mut input: TodoInput) -> Result<Vec<TodoTask>, String> {
        validate(&mut input)?;
        self.check_input_refs(&input)?;
        let previous = self.active(id)?;
        if input.project_id != previous.project_id { return Err("Use Move to project to preserve dependencies".into()); }
        let due = input.due_date.as_deref().ok_or("Repeating Todo needs a due date")?;
        let anchor = if input.due_date == previous.due_date { previous.anchor_day.unwrap_or(parse_date(due)?.day()) }
            else { parse_date(due)?.day() };
        let days = serde_json::to_string(&input.repeat_days).map_err(db_error)?;
        let tags = serde_json::to_string(&input.tags).map_err(db_error)?;
        self.refresh_archive_ready(now_ms())?;
        let tx = self.connection.transaction().map_err(db_error)?;
        let old_due = previous.due_date.as_deref().ok_or("Repeating Todo has no due date")?;
        if previous.repeat_kind != "none" {
            tx.execute("DELETE FROM todo_dependency WHERE prerequisite_id IN
                (SELECT id FROM todo_task WHERE series_id=?1 AND due_date>?2 AND completed_at_ms IS NULL)
                OR dependent_id IN (SELECT id FROM todo_task WHERE series_id=?1 AND due_date>?2 AND completed_at_ms IS NULL)",
                params![previous.series_id,old_due]).map_err(db_error)?;
            tx.execute("DELETE FROM todo_task WHERE series_id=?1 AND due_date>?2 AND completed_at_ms IS NULL",
                params![previous.series_id,old_due]).map_err(db_error)?;
            if previous.repeat_kind != input.repeat_kind || previous.repeat_days != input.repeat_days || previous.anchor_day != Some(anchor) {
                tx.execute("DELETE FROM todo_series_dependency WHERE prerequisite_series_id=?1 OR dependent_series_id=?1",[&previous.series_id]).map_err(db_error)?;
            }
        }
        if input.repeat_kind == "none" {
            tx.execute("UPDATE todo_series SET active=0 WHERE id=?1",[&previous.series_id]).map_err(db_error)?;
        } else {
            tx.execute("INSERT INTO todo_series
                (id,last_generated,start_date,end_date,name,description,project_id,due_time,priority,tags,notify_overdue,repeat_kind,repeat_days,anchor_day,active)
                VALUES (?1,?2,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,1)
                ON CONFLICT(id) DO UPDATE SET last_generated=excluded.last_generated,start_date=excluded.start_date,
                end_date=excluded.end_date,name=excluded.name,description=excluded.description,project_id=excluded.project_id,
                due_time=excluded.due_time,priority=excluded.priority,tags=excluded.tags,notify_overdue=excluded.notify_overdue,
                repeat_kind=excluded.repeat_kind,repeat_days=excluded.repeat_days,anchor_day=excluded.anchor_day,active=1,removed=0",
                params![previous.series_id,due,input.repeat_end_date,input.name,input.description,input.project_id,
                    input.due_time,input.priority,tags,input.notify_overdue,input.repeat_kind,days,anchor]).map_err(db_error)?;
        }
        tx.execute("UPDATE todo_task SET name=?2,description=?3,due_date=?4,repeat_kind=?5,repeat_days=?6,
            anchor_day=?7,due_time=?8,priority=?9,status=?10,tags=?11,notify_overdue=?12,repeat_end_date=?13,
            overdue_notice_sent=CASE WHEN due_date IS NOT ?4 OR due_time IS NOT ?8 THEN 0 ELSE overdue_notice_sent END
            WHERE id=?1 AND completed_at_ms IS NULL",
            params![id,input.name,input.description,input.due_date,input.repeat_kind,days,anchor,input.due_time,
                input.priority,input.status,tags,input.notify_overdue,input.repeat_end_date]).map_err(db_error)?;
        if let Some(prerequisites) = &input.prerequisites {
            apply_dependencies_tx(&tx,id,prerequisites)?;
            if input.repeat_kind!="none" { apply_future_dependencies_tx(&tx,id,prerequisites,true)?; }
        }
        tx.commit().map_err(db_error)?;
        self.list(false)
    }
    fn delete_future(&mut self, id: &str) -> Result<Vec<TodoTask>, String> {
        let previous = self.active(id)?;
        if previous.repeat_kind == "none" { return Err("This Todo does not repeat".into()); }
        let due = previous.due_date.as_deref().ok_or("Repeating Todo has no due date")?;
        self.refresh_archive_ready(now_ms())?;
        let tx = self.connection.transaction().map_err(db_error)?;
        tx.execute("UPDATE todo_series SET active=0 WHERE id=?1",[&previous.series_id]).map_err(db_error)?;
        tx.execute("DELETE FROM todo_series_dependency WHERE prerequisite_series_id=?1 OR dependent_series_id=?1",[&previous.series_id]).map_err(db_error)?;
        tx.execute("DELETE FROM todo_dependency WHERE prerequisite_id IN
            (SELECT id FROM todo_task WHERE series_id=?1 AND due_date>=?2 AND completed_at_ms IS NULL)
            OR dependent_id IN (SELECT id FROM todo_task WHERE series_id=?1 AND due_date>=?2 AND completed_at_ms IS NULL)",
            params![previous.series_id,due]).map_err(db_error)?;
        tx.execute("DELETE FROM todo_task WHERE series_id=?1 AND due_date>=?2 AND completed_at_ms IS NULL",
            params![previous.series_id,due]).map_err(db_error)?;
        tx.commit().map_err(db_error)?;
        self.list(false)
    }
    fn complete(&mut self, id: &str) -> Result<Vec<TodoTask>, String> {
        let tx = self.connection.transaction().map_err(db_error)?;
        let task = tx.query_row("SELECT id,series_id,name,description,due_date,repeat_kind,repeat_days,completed_at_ms,created_at_ms,recurrence_head,anchor_day,project_id,due_time,priority,status,previous_status,manual_order,tags,notify_overdue,repeat_end_date
            FROM todo_task WHERE id=?1 AND completed_at_ms IS NULL", [id], read_task)
            .optional().map_err(db_error)?.ok_or("Todo is no longer active")?;
        tx.execute(
            "UPDATE todo_task SET completed_at_ms=?2, status='completed', previous_status=?3, recurrence_head=0 WHERE id=?1",
            params![id, now_ms(), task.status],
        )
        .map_err(db_error)?;
        tx.commit().map_err(db_error)?;
        self.list(false)
    }
    fn uncomplete(&mut self, id: &str) -> Result<Vec<TodoTask>, String> {
        let changed = self.connection.execute(
            "UPDATE todo_task SET completed_at_ms=NULL,status=previous_status WHERE id=?1 AND completed_at_ms IS NOT NULL", [id]
        ).map_err(db_error)?;
        if changed == 0 {
            return Err("Todo is not completed".into());
        }
        self.list(false)
    }
}

#[tauri::command]
pub(crate) fn get_todos(state: tauri::State<'_, Arc<ClockState>>) -> Result<Vec<TodoTask>, String> {
    state.todo_db.lock().unwrap().list(false)
}
fn emit_snapshot(app: &tauri::AppHandle, db: &TodoDatabase) -> Result<TodoSnapshot, String> {
    let snapshot = db.snapshot()?;
    let _ = app.emit("todos-changed", &snapshot);
    Ok(snapshot)
}
#[tauri::command]
pub(crate) fn get_todo_archive(
    state: tauri::State<'_, Arc<ClockState>>,
) -> Result<Vec<TodoTask>, String> {
    state.todo_db.lock().unwrap().list(true)
}
#[tauri::command]
pub(crate) fn create_todo(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    input: TodoInput,
) -> Result<TodoSnapshot, String> {
    let mut db = state.todo_db.lock().unwrap();
    db.create(input)?;
    db.refresh_archive_ready(now_ms())?;
    drop(db);
    if let Err(error)=super::todo_recurrence::generate_now(&app,state.inner()) { eprintln!("Todo generation after create failed: {error}"); }
    let db=state.todo_db.lock().unwrap();
    emit_snapshot(&app, &db)
}
#[tauri::command]
pub(crate) fn update_todo(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
    input: TodoInput,
    scope: Option<String>,
) -> Result<TodoSnapshot, String> {
    let mut db = state.todo_db.lock().unwrap();
    let previous = db.active(&id)?;
    match scope.as_deref().unwrap_or("one") {
        "one" => { db.update(&id, input)?; }
        "future" => { db.update_future(&id, input)?; }
        _ => return Err("Invalid Todo edit scope".into()),
    }
    let current = db.active(&id)?;
    db.refresh_archive_ready(now_ms())?;
    let changed_due = previous.due_date != current.due_date || previous.due_time != current.due_time || !current.notify_overdue;
    let snapshot = emit_snapshot(&app, &db)?;
    drop(db);
    if changed_due { crate::notifications::cancel_todo_overdue(&app,state.inner(),&id,false)?; }
    if scope.as_deref()==Some("future") {
        if let Err(error)=super::todo_recurrence::generate_now(&app,state.inner()) { eprintln!("Todo generation after edit failed: {error}"); }
        return emit_snapshot(&app,&state.todo_db.lock().unwrap());
    }
    Ok(snapshot)
}
#[tauri::command]
pub(crate) fn complete_todo(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
) -> Result<TodoSnapshot, String> {
    let mut db = state.todo_db.lock().unwrap();
    db.complete(&id)?;
    db.refresh_archive_ready(now_ms())?;
    let snapshot = emit_snapshot(&app, &db)?;
    drop(db);
    crate::notifications::cancel_todo_overdue(&app,state.inner(),&id,true)?;
    Ok(snapshot)
}
#[tauri::command]
pub(crate) fn uncomplete_todo(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
) -> Result<TodoSnapshot, String> {
    let mut db = state.todo_db.lock().unwrap();
    db.uncomplete(&id)?;
    db.refresh_archive_ready(now_ms())?;
    emit_snapshot(&app, &db)
}
#[tauri::command]
pub(crate) fn delete_todo(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
    scope: Option<String>,
) -> Result<TodoSnapshot, String> {
    let mut db = state.todo_db.lock().unwrap();
    let snapshot = match scope.as_deref().unwrap_or("one") {
        "one" => db.delete_task_with_rewire(&id)?,
        "future" => { db.delete_future(&id)?; db.snapshot()? }
        _ => return Err("Invalid Todo delete scope".into()),
    };
    db.refresh_archive_ready(now_ms())?;
    let _ = app.emit("todos-changed", &snapshot);
    drop(db);
    crate::notifications::cancel_todo_overdue(&app,state.inner(),&id,false)?;
    Ok(snapshot)
}

#[tauri::command]
pub(crate) fn insert_todo_between(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    prerequisite_id: String,
    dependent_id: String,
    name: String,
) -> Result<TodoSnapshot,String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count()>160 { return Err("Todo name must be 1–160 characters".into()); }
    let mut db = state.todo_db.lock().unwrap();
    let tx = db.connection.transaction().map_err(db_error)?;
    let project: Option<String> = tx.query_row("SELECT project_id FROM todo_task WHERE id=?1",[&dependent_id],|row| row.get(0))
        .optional().map_err(db_error)?.ok_or("Dependent Todo not found")?;
    let parent_project: Option<String> = tx.query_row("SELECT project_id FROM todo_task WHERE id=?1",[&prerequisite_id],|row| row.get(0))
        .optional().map_err(db_error)?.ok_or("Prerequisite Todo not found")?;
    if project!=parent_project { return Err("Dependencies must stay in one project".into()); }
    let edge: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM todo_dependency WHERE prerequisite_id=?1 AND dependent_id=?2)",
        params![prerequisite_id,dependent_id],|row| row.get(0)).map_err(db_error)?;
    if !edge { return Err("Dependency link no longer exists".into()); }
    let id = Uuid::new_v4().to_string();
    let order: i64 = tx.query_row("SELECT COALESCE(MAX(manual_order),0)+1 FROM todo_task WHERE project_id IS ?1",params![project],|row| row.get(0)).map_err(db_error)?;
    tx.execute("INSERT INTO todo_task
        (id,series_id,name,description,due_date,repeat_kind,repeat_days,completed_at_ms,created_at_ms,project_id,manual_order)
        VALUES (?1,?1,?2,'',NULL,'none','[]',NULL,?3,?4,?5)",
        params![id,name,now_ms(),project,order]).map_err(db_error)?;
    tx.execute("DELETE FROM todo_dependency WHERE prerequisite_id=?1 AND dependent_id=?2",params![prerequisite_id,dependent_id]).map_err(db_error)?;
    tx.execute("INSERT INTO todo_dependency VALUES (?1,?2)",params![prerequisite_id,id]).map_err(db_error)?;
    tx.execute("INSERT INTO todo_dependency VALUES (?1,?2)",params![id,dependent_id]).map_err(db_error)?;
    tx.commit().map_err(db_error)?;
    emit_snapshot(&app,&db)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(text: &str) -> NaiveDate {
        parse_date(text).unwrap()
    }

    #[test]
    fn task_storage_keeps_completion_and_scheduled_occurrence_separate() {
        let path = std::env::temp_dir().join(format!("topclock-todo-{}.db", Uuid::new_v4()));
        let mut db = TodoDatabase::open(&path).unwrap();
        let tasks = db
            .create(TodoInput {
                name: " Read ".into(),
                description: String::new(),
                due_date: Some("2026-01-31".into()),
                repeat_kind: "monthly".into(),
                repeat_days: vec![],
                project_id: None, due_time: None, priority: "medium".into(), status: "no".into(),
                tags: vec![], notify_overdue: false,
                repeat_end_date: None,
                prerequisites: None,
            })
            .unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].name, "Read");
        db.generate_daily(date("2026-02-01"), 4).unwrap();
        let tasks = db.complete(&tasks[0].id).unwrap();
        assert_eq!(tasks.len(), 2);
        assert_eq!(
            tasks
                .iter()
                .filter(|task| task.completed_at_ms.is_none())
                .count(),
            1
        );
        assert!(db
            .complete(
                &tasks
                    .iter()
                    .find(|task| task.completed_at_ms.is_some())
                    .unwrap()
                    .id
            )
            .is_err());
        let completed_id = &tasks
            .iter()
            .find(|task| task.completed_at_ms.is_some())
            .unwrap()
            .id;
        db.connection
            .execute(
                "UPDATE todo_task SET completed_at_ms=?1 WHERE id=?2",
                params![now_ms() - RECENT_MS - 1, completed_id],
            )
            .unwrap();
        assert_eq!(db.list(false).unwrap().len(), 1);
        assert_eq!(db.list(true).unwrap().len(), 1);
        drop(db);
        let reopened = TodoDatabase::open(&path).unwrap();
        assert_eq!(reopened.list(false).unwrap().len(), 1);
        assert_eq!(reopened.list(true).unwrap().len(), 1);
        drop(reopened);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn completion_and_undo_do_not_control_recurrence() {
        let path = std::env::temp_dir().join(format!("topclock-todo-{}.db", Uuid::new_v4()));
        let mut db = TodoDatabase::open(&path).unwrap();
        let first = db
            .create(TodoInput {
                name: "Review".into(),
                description: String::new(),
                due_date: Some("2026-01-31".into()),
                repeat_kind: "monthly".into(),
                repeat_days: vec![],
                project_id: None, due_time: None, priority: "medium".into(), status: "no".into(),
                tags: vec![], notify_overdue: false,
                repeat_end_date: None,
                prerequisites: None,
            })
            .unwrap()[0]
            .id
            .clone();
        assert_eq!(db.complete(&first).unwrap().len(), 1);
        assert_eq!(db.uncomplete(&first).unwrap().len(), 1);
        assert_eq!(db.active(&first).unwrap().status, "no");
        db.generate_daily(date("2026-02-01"), 4).unwrap();
        assert_eq!(db.list(false).unwrap().len(), 2);
        drop(db);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn schema_one_migrates_with_one_recurrence_head() {
        let path = std::env::temp_dir().join(format!("topclock-todo-{}.db", Uuid::new_v4()));
        {
            let connection = Connection::open(&path).unwrap();
            connection.execute_batch("CREATE TABLE todo_task (
                id TEXT PRIMARY KEY, series_id TEXT NOT NULL, name TEXT NOT NULL,
                description TEXT NOT NULL, due_date TEXT, repeat_kind TEXT NOT NULL,
                repeat_days TEXT NOT NULL, completed_at_ms INTEGER, created_at_ms INTEGER NOT NULL);
                INSERT INTO todo_task VALUES ('old','series','Review','','2026-01-31','monthly','[]',1,1);
                INSERT INTO todo_task VALUES ('new','series','Review','','2026-02-28','monthly','[]',NULL,2);
                PRAGMA user_version=1;").unwrap();
        }
        let mut db = TodoDatabase::open(&path).unwrap();
        assert!(
            !db.uncomplete("old")
                .unwrap()
                .iter()
                .find(|task| task.id == "old")
                .unwrap()
                .recurrence_head
        );
        assert_eq!(db.complete("old").unwrap().len(), 2);
        assert!(db.active("new").unwrap().recurrence_head);
        assert_eq!(db.active("new").unwrap().anchor_day, Some(31));
        drop(db);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn scheduled_occurrences_have_distinct_ids() {
        let path = std::env::temp_dir().join(format!("topclock-todo-{}.db", Uuid::new_v4()));
        let mut db = TodoDatabase::open(&path).unwrap();
        let original = db
            .create(TodoInput {
                name: "Review".into(),
                description: String::new(),
                due_date: Some("2026-01-31".into()),
                repeat_kind: "monthly".into(),
                repeat_days: vec![],
                project_id: None, due_time: None, priority: "medium".into(), status: "no".into(),
                tags: vec![], notify_overdue: false,
                repeat_end_date: None,
                prerequisites: None,
            })
            .unwrap()[0]
            .id
            .clone();
        db.generate_daily(date("2026-02-01"), 4).unwrap();
        let tasks = db.list(false).unwrap();
        assert_eq!(tasks.len(), 2);
        assert_ne!(tasks[0].id,tasks[1].id);
        assert!(tasks.iter().all(|task| task.series_id == original));
        drop(db);
        std::fs::remove_file(path).unwrap();
    }
}
