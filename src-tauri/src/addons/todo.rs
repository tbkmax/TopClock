//! Todo tasks and completed occurrences live in their own SQLite database.
use crate::state::ClockState;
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
}

#[derive(Clone, Serialize)]
pub(crate) struct TodoEditorRequest {
    pub(crate) task: Option<TodoTask>,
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
}

fn no_repeat() -> String {
    "none".into()
}
fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}
fn db_error(error: impl std::fmt::Display) -> String {
    format!("Todo database: {error}")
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
    }
    Ok(())
}
fn read_task(row: &Row<'_>) -> rusqlite::Result<TodoTask> {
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
    })
}
fn next_date_on(task: &TodoTask, anchor_day: u32, today: NaiveDate) -> Result<String, String> {
    let due = parse_date(
        task.due_date
            .as_deref()
            .ok_or("Repeating Todo has no due date")?,
    )?;
    let base = due.max(today);
    let next = match task.repeat_kind.as_str() {
        "daily" | "weekly" if !task.repeat_days.is_empty() => (1..=7)
            .map(|offset| base + Duration::days(offset))
            .find(|date| {
                task.repeat_days
                    .contains(&(date.weekday().num_days_from_monday() as u8))
            })
            .ok_or("No next weekday")?,
        "daily" => base + Duration::days(1),
        "weekly" => (1..=7)
            .map(|days| base + Duration::days(days))
            .find(|date| date.weekday() == due.weekday())
            .ok_or("No next week")?,
        "monthly" => {
            let candidate = monthly_date(base.year(), base.month(), anchor_day)?;
            if candidate > base {
                candidate
            } else {
                let (year, month) = if base.month() == 12 {
                    (base.year() + 1, 1)
                } else {
                    (base.year(), base.month() + 1)
                };
                monthly_date(year, month, anchor_day)?
            }
        }
        _ => return Err("Todo does not repeat".into()),
    };
    Ok(next.format("%Y-%m-%d").to_string())
}
fn monthly_date(year: i32, month: u32, anchor_day: u32) -> Result<NaiveDate, String> {
    let next_month = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    }
    .ok_or("Invalid next month")?;
    let last_day = (next_month - Duration::days(1)).day();
    NaiveDate::from_ymd_opt(year, month, anchor_day.min(last_day))
        .ok_or("Invalid monthly date".into())
}

pub(crate) struct TodoDatabase {
    connection: Connection,
}
impl TodoDatabase {
    pub(crate) fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(db_error)?;
        }
        let connection = Connection::open(path).map_err(db_error)?;
        connection
            .execute_batch("PRAGMA busy_timeout=5000;")
            .map_err(db_error)?;
        let version: i64 = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .map_err(db_error)?;
        if version > 2 {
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
        Ok(Self { connection })
    }
    fn list(&self, archive: bool) -> Result<Vec<TodoTask>, String> {
        let cutoff = now_ms() - RECENT_MS;
        let sql = if archive {
            "SELECT id,series_id,name,description,due_date,repeat_kind,repeat_days,completed_at_ms,created_at_ms,recurrence_head,anchor_day
             FROM todo_task WHERE completed_at_ms IS NOT NULL AND completed_at_ms <= ?1
             ORDER BY completed_at_ms DESC"
        } else {
            "SELECT id,series_id,name,description,due_date,repeat_kind,repeat_days,completed_at_ms,created_at_ms,recurrence_head,anchor_day
             FROM todo_task WHERE completed_at_ms IS NULL OR completed_at_ms > ?1
             ORDER BY completed_at_ms IS NOT NULL, due_date IS NOT NULL, due_date, created_at_ms"
        };
        let mut statement = self.connection.prepare(sql).map_err(db_error)?;
        let rows = statement.query_map([cutoff], read_task).map_err(db_error)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(db_error)
    }
    pub(crate) fn active(&self, id: &str) -> Result<TodoTask, String> {
        self.connection.query_row("SELECT id,series_id,name,description,due_date,repeat_kind,repeat_days,completed_at_ms,created_at_ms,recurrence_head,anchor_day
            FROM todo_task WHERE id=?1 AND completed_at_ms IS NULL", [id], read_task)
            .optional().map_err(db_error)?.ok_or("Todo is no longer active".into())
    }
    fn create(&mut self, mut input: TodoInput) -> Result<Vec<TodoTask>, String> {
        validate(&mut input)?;
        let id = Uuid::new_v4().to_string();
        self.connection
            .execute(
                "INSERT INTO todo_task (id,series_id,name,description,due_date,repeat_kind,repeat_days,completed_at_ms,created_at_ms,recurrence_head,anchor_day)
                 VALUES (?1,?1,?2,?3,?4,?5,?6,NULL,?7,1,?8)",
                params![
                    id,
                    input.name,
                    input.description,
                    input.due_date,
                    input.repeat_kind,
                    serde_json::to_string(&input.repeat_days).map_err(db_error)?,
                    now_ms(), input.due_date.as_deref().map(parse_date).transpose()?.map(|date| date.day())
                ],
            )
            .map_err(db_error)?;
        self.list(false)
    }
    fn update(&mut self, id: &str, mut input: TodoInput) -> Result<Vec<TodoTask>, String> {
        validate(&mut input)?;
        let previous = self.active(id)?;
        let new_series = previous.due_date != input.due_date
            || previous.repeat_kind != input.repeat_kind
            || previous.repeat_days != input.repeat_days;
        let series_id = if new_series {
            Uuid::new_v4().to_string()
        } else {
            previous.series_id.clone()
        };
        let anchor_day = if new_series {
            input
                .due_date
                .as_deref()
                .map(parse_date)
                .transpose()?
                .map(|date| date.day())
        } else {
            previous.anchor_day
        };
        let changed = self.connection.execute("UPDATE todo_task SET series_id=?7,name=?2,description=?3,due_date=?4,repeat_kind=?5,repeat_days=?6,
            recurrence_head=?8,anchor_day=?9 WHERE id=?1 AND completed_at_ms IS NULL", params![id, input.name, input.description,
                input.due_date, input.repeat_kind, serde_json::to_string(&input.repeat_days).map_err(db_error)?, series_id,
                new_series || previous.recurrence_head, anchor_day])
            .map_err(db_error)?;
        if changed == 0 {
            return Err("Todo is no longer active".into());
        }
        self.list(false)
    }
    fn complete(&mut self, id: &str) -> Result<Vec<TodoTask>, String> {
        let tx = self.connection.transaction().map_err(db_error)?;
        let task = tx.query_row("SELECT id,series_id,name,description,due_date,repeat_kind,repeat_days,completed_at_ms,created_at_ms,recurrence_head,anchor_day
            FROM todo_task WHERE id=?1 AND completed_at_ms IS NULL", [id], read_task)
            .optional().map_err(db_error)?.ok_or("Todo is no longer active")?;
        tx.execute(
            "UPDATE todo_task SET completed_at_ms=?2, recurrence_head=0 WHERE id=?1",
            params![id, now_ms()],
        )
        .map_err(db_error)?;
        if task.recurrence_head && task.repeat_kind != "none" {
            let anchor_day = task.anchor_day.ok_or("Repeating Todo has no anchor day")?;
            let next = next_date_on(&task, anchor_day, Local::now().date_naive())?;
            tx.execute(
                "INSERT INTO todo_task (id,series_id,name,description,due_date,repeat_kind,repeat_days,completed_at_ms,created_at_ms,recurrence_head,anchor_day)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,NULL,?8,1,?9)",
                params![
                    Uuid::new_v4().to_string(),
                    task.series_id,
                    task.name,
                    task.description,
                    next,
                    task.repeat_kind,
                    serde_json::to_string(&task.repeat_days).map_err(db_error)?,
                    now_ms(), anchor_day
                ],
            )
            .map_err(db_error)?;
        }
        tx.commit().map_err(db_error)?;
        self.list(false)
    }
    fn uncomplete(&mut self, id: &str) -> Result<Vec<TodoTask>, String> {
        let changed = self.connection.execute(
            "UPDATE todo_task SET completed_at_ms=NULL WHERE id=?1 AND completed_at_ms IS NOT NULL", [id]
        ).map_err(db_error)?;
        if changed == 0 {
            return Err("Todo is not completed".into());
        }
        self.list(false)
    }
    fn delete(&mut self, id: &str) -> Result<Vec<TodoTask>, String> {
        let changed = self
            .connection
            .execute("DELETE FROM todo_task WHERE id=?1", [id])
            .map_err(db_error)?;
        if changed == 0 {
            return Err("Todo was not found".into());
        }
        self.list(false)
    }
}

#[tauri::command]
pub(crate) fn get_todos(state: tauri::State<'_, Arc<ClockState>>) -> Result<Vec<TodoTask>, String> {
    state.todo_db.lock().unwrap().list(false)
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
) -> Result<Vec<TodoTask>, String> {
    let tasks = state.todo_db.lock().unwrap().create(input)?;
    let _ = app.emit("todos-changed", &tasks);
    Ok(tasks)
}
#[tauri::command]
pub(crate) fn update_todo(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
    input: TodoInput,
) -> Result<Vec<TodoTask>, String> {
    let tasks = state.todo_db.lock().unwrap().update(&id, input)?;
    let _ = app.emit("todos-changed", &tasks);
    Ok(tasks)
}
#[tauri::command]
pub(crate) fn complete_todo(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
) -> Result<Vec<TodoTask>, String> {
    let tasks = state.todo_db.lock().unwrap().complete(&id)?;
    let _ = app.emit("todos-changed", &tasks);
    Ok(tasks)
}
#[tauri::command]
pub(crate) fn uncomplete_todo(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
) -> Result<Vec<TodoTask>, String> {
    let tasks = state.todo_db.lock().unwrap().uncomplete(&id)?;
    let _ = app.emit("todos-changed", &tasks);
    Ok(tasks)
}
#[tauri::command]
pub(crate) fn delete_todo(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
) -> Result<Vec<TodoTask>, String> {
    let tasks = state.todo_db.lock().unwrap().delete(&id)?;
    let _ = app.emit("todos-changed", &tasks);
    Ok(tasks)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(due: &str, repeat: &str, days: Vec<u8>) -> TodoTask {
        TodoTask {
            id: "one".into(),
            series_id: "one".into(),
            name: "Read".into(),
            description: String::new(),
            due_date: Some(due.into()),
            repeat_kind: repeat.into(),
            repeat_days: days,
            completed_at_ms: None,
            created_at_ms: 0,
            recurrence_head: true,
            anchor_day: Some(2),
        }
    }
    fn date(text: &str) -> NaiveDate {
        parse_date(text).unwrap()
    }

    #[test]
    fn missed_repeats_advance_to_the_next_scheduled_day() {
        assert_eq!(
            next_date_on(&task("2026-11-02", "weekly", vec![]), 2, date("2026-11-25")).unwrap(),
            "2026-11-30"
        );
        assert_eq!(
            next_date_on(
                &task("2026-11-02", "daily", vec![0, 2]),
                2,
                date("2026-11-25")
            )
            .unwrap(),
            "2026-11-30"
        );
        assert_eq!(
            next_date_on(&task("2026-11-02", "daily", vec![]), 2, date("2026-11-25")).unwrap(),
            "2026-11-26"
        );
    }

    #[test]
    fn monthly_repeats_keep_the_original_day_after_short_months() {
        let first = task("2026-01-31", "monthly", vec![]);
        assert_eq!(
            next_date_on(&first, 31, date("2026-02-05")).unwrap(),
            "2026-02-28"
        );
        let second = task("2026-02-28", "monthly", vec![]);
        assert_eq!(
            next_date_on(&second, 31, date("2026-03-15")).unwrap(),
            "2026-03-31"
        );
    }

    #[test]
    fn task_storage_keeps_completion_and_next_occurrence_separate() {
        let path = std::env::temp_dir().join(format!("topclock-todo-{}.db", Uuid::new_v4()));
        let mut db = TodoDatabase::open(&path).unwrap();
        let tasks = db
            .create(TodoInput {
                name: " Read ".into(),
                description: String::new(),
                due_date: Some("2026-01-31".into()),
                repeat_kind: "monthly".into(),
                repeat_days: vec![],
            })
            .unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].name, "Read");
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
    fn undoing_older_occurrence_preserves_newest_repeat_and_deletion_stops_it() {
        let path = std::env::temp_dir().join(format!("topclock-todo-{}.db", Uuid::new_v4()));
        let mut db = TodoDatabase::open(&path).unwrap();
        let first = db
            .create(TodoInput {
                name: "Review".into(),
                description: String::new(),
                due_date: Some("2026-01-31".into()),
                repeat_kind: "monthly".into(),
                repeat_days: vec![],
            })
            .unwrap()[0]
            .id
            .clone();
        let after_first = db.complete(&first).unwrap();
        let newest = after_first
            .iter()
            .find(|task| task.completed_at_ms.is_none())
            .unwrap()
            .id
            .clone();
        assert!(db
            .uncomplete(&first)
            .unwrap()
            .iter()
            .any(|task| task.id == newest));
        assert_eq!(db.complete(&first).unwrap().len(), 2);
        db.delete(&first).unwrap();
        assert_eq!(db.complete(&newest).unwrap().len(), 2);
        let latest = db
            .list(false)
            .unwrap()
            .into_iter()
            .find(|task| task.completed_at_ms.is_none())
            .unwrap();
        assert_eq!(latest.anchor_day, Some(31));
        db.delete(&latest.id).unwrap();
        db.uncomplete(&newest).unwrap();
        assert_eq!(db.complete(&newest).unwrap().len(), 1);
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
    fn editing_an_undone_older_occurrence_starts_an_independent_series() {
        let path = std::env::temp_dir().join(format!("topclock-todo-{}.db", Uuid::new_v4()));
        let mut db = TodoDatabase::open(&path).unwrap();
        let original = db
            .create(TodoInput {
                name: "Review".into(),
                description: String::new(),
                due_date: Some("2026-01-31".into()),
                repeat_kind: "monthly".into(),
                repeat_days: vec![],
            })
            .unwrap()[0]
            .id
            .clone();
        let next = db
            .complete(&original)
            .unwrap()
            .into_iter()
            .find(|task| task.completed_at_ms.is_none())
            .unwrap();
        db.uncomplete(&original).unwrap();
        db.update(
            &original,
            TodoInput {
                name: "Review again".into(),
                description: String::new(),
                due_date: Some("2026-12-01".into()),
                repeat_kind: "weekly".into(),
                repeat_days: vec![],
            },
        )
        .unwrap();
        assert_ne!(db.active(&original).unwrap().series_id, next.series_id);
        assert!(db.active(&original).unwrap().recurrence_head);
        assert!(db.active(&next.id).unwrap().recurrence_head);
        assert_eq!(db.complete(&original).unwrap().len(), 3);
        drop(db);
        std::fs::remove_file(path).unwrap();
    }
}
