//! Calendar-driven Todo occurrences. Completion does not advance a series.
use super::todo::TodoDatabase;
use crate::state::ClockState;
use chrono::{Datelike, Duration, Local, NaiveDate, NaiveTime};
use rusqlite::{params, Connection, Row};
use std::{sync::Arc, thread, time::Duration as StdDuration};
use tauri::Emitter;
use uuid::Uuid;

const BATCH_SIZE: usize = 500;
const MISSED_PROMPT_THRESHOLD: usize = 20;
fn error(value: impl std::fmt::Display) -> String {
    format!("Todo recurrence: {value}")
}
fn date(value: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").map_err(error)
}
fn text(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}
fn month_day(year: i32, month: u32, anchor: u32) -> Result<NaiveDate, String> {
    let next = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    }
    .ok_or("Invalid month")?;
    NaiveDate::from_ymd_opt(year, month, anchor.min((next - Duration::days(1)).day()))
        .ok_or("Invalid month day".into())
}

#[derive(Clone)]
struct Series {
    id: String,
    last: NaiveDate,
    end: Option<NaiveDate>,
    name: String,
    description: String,
    project_id: Option<String>,
    due_time: Option<String>,
    priority: String,
    tags: String,
    notify_overdue: bool,
    kind: String,
    days: Vec<u8>,
    anchor: u32,
}
fn read_series(row: &Row<'_>) -> rusqlite::Result<Series> {
    let last: String = row.get(1)?;
    let end: Option<String> = row.get(2)?;
    let days: String = row.get(11)?;
    Ok(Series {
        id: row.get(0)?,
        last: date(&last).map_err(|_| rusqlite::Error::InvalidQuery)?,
        end: end
            .map(|value| date(&value))
            .transpose()
            .map_err(|_| rusqlite::Error::InvalidQuery)?,
        name: row.get(3)?,
        description: row.get(4)?,
        project_id: row.get(5)?,
        due_time: row.get(6)?,
        priority: row.get(7)?,
        tags: row.get(8)?,
        notify_overdue: row.get(9)?,
        kind: row.get(10)?,
        days: serde_json::from_str(&days).map_err(|_| rusqlite::Error::InvalidQuery)?,
        anchor: row.get(12)?,
    })
}
fn series(db: &Connection) -> Result<Vec<Series>, String> {
    db.prepare("SELECT id,last_generated,end_date,name,description,project_id,due_time,priority,tags,notify_overdue,repeat_kind,repeat_days,anchor_day
        FROM todo_series WHERE active=1 ORDER BY id").map_err(error)?
        .query_map([],read_series).map_err(error)?.collect::<rusqlite::Result<Vec<_>>>().map_err(error)
}
fn next(series: &Series) -> Result<NaiveDate, String> {
    let current = series.last;
    match series.kind.as_str() {
        "daily" | "weekly" if !series.days.is_empty() => (1..=7)
            .map(|days| current + Duration::days(days))
            .find(|day| {
                series
                    .days
                    .contains(&(day.weekday().num_days_from_monday() as u8))
            })
            .ok_or("Invalid recurring weekdays".into()),
        "daily" => Ok(current + Duration::days(1)),
        "weekly" => Ok(current + Duration::days(7)),
        "monthly" => {
            let this_month = month_day(current.year(), current.month(), series.anchor)?;
            if this_month > current {
                return Ok(this_month);
            }
            let (year, month) = if current.month() == 12 {
                (current.year() + 1, 1)
            } else {
                (current.year(), current.month() + 1)
            };
            month_day(year, month, series.anchor)
        }
        _ => Err("Invalid Todo recurrence".into()),
    }
}
fn due_before_end(series: &Series, candidate: NaiveDate) -> bool {
    series.end.is_none_or(|end| candidate <= end)
}

#[derive(Debug, PartialEq)]
pub(crate) enum GenerationOutcome {
    Created(usize),
    Pending(String),
    UpToDate,
}
pub(crate) fn generate_now(
    app: &tauri::AppHandle,
    state: &Arc<ClockState>,
) -> Result<GenerationOutcome, String> {
    let today = Local::now().date_naive();
    let weeks = configured_horizon(state);
    let mut total = 0;
    loop {
        let outcome = state.todo_db.lock().unwrap().generate_daily(today, weeks)?;
        match outcome {
            GenerationOutcome::Created(count) => {
                total += count;
            }
            GenerationOutcome::Pending(id) => {
                crate::notifications::publish_todo_batch(app, state, &id)?;
                return Ok(GenerationOutcome::Pending(id));
            }
            GenerationOutcome::UpToDate => {
                if total > 0 {
                    if let Ok(snapshot) = state.todo_db.lock().unwrap().snapshot() {
                        let _ = app.emit("todos-changed", snapshot);
                    }
                    return Ok(GenerationOutcome::Created(total));
                }
                return Ok(GenerationOutcome::UpToDate);
            }
        }
    }
}
fn configured_horizon(state: &Arc<ClockState>) -> u16 {
    state
        .config
        .lock()
        .unwrap()
        .settings
        .addons
        .iter()
        .find(|addon| addon.kind == "todo")
        .and_then(|addon| addon.options.get("horizon_weeks"))
        .and_then(|value| value.as_u64())
        .unwrap_or(2)
        .min(u16::MAX as u64) as u16
}
impl TodoDatabase {
    pub(crate) fn overdue_candidates(
        &self,
        now: chrono::NaiveDateTime,
    ) -> Result<Vec<(String, String)>, String> {
        let mut query = self.connection.prepare("SELECT id,name,due_date,due_time FROM todo_task
            WHERE completed_at_ms IS NULL AND notify_overdue=1 AND overdue_notice_sent=0 AND due_date IS NOT NULL
            ORDER BY due_date,due_time LIMIT 500").map_err(error)?;
        let rows = query
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                ))
            })
            .map_err(error)?;
        let mut due = Vec::new();
        for row in rows {
            let (id, name, day, time) = row.map_err(error)?;
            let date = date(&day)?;
            let moment = if let Some(time) = time {
                date.and_time(NaiveTime::parse_from_str(&time, "%H:%M").map_err(error)?)
            } else {
                (date + Duration::days(1))
                    .and_hms_opt(9, 0, 0)
                    .ok_or("Invalid overdue time")?
            };
            if moment <= now {
                due.push((id, name));
            }
        }
        Ok(due)
    }
    pub(crate) fn mark_overdue_sent(&self, id: &str) -> Result<(), String> {
        self.connection.execute("UPDATE todo_task SET overdue_notice_sent=1 WHERE id=?1 AND completed_at_ms IS NULL",[id]).map_err(error)?;
        Ok(())
    }
    pub(crate) fn pending_generation(&self) -> Result<Option<(String, i64)>, String> {
        self.connection
            .query_row(
                "SELECT pending_id,pending_count FROM todo_generation_state WHERE id=1",
                [],
                |row| Ok((row.get::<_, Option<String>>(0)?, row.get::<_, i64>(1)?)),
            )
            .map_err(error)
            .map(|(id, count)| id.map(|id| (id, count)))
    }
    pub(crate) fn generate_daily(
        &mut self,
        today: NaiveDate,
        horizon_weeks: u16,
    ) -> Result<GenerationOutcome, String> {
        if let Some((id, _)) = self.pending_generation()? {
            return Ok(GenerationOutcome::Pending(id));
        }
        let through = today + Duration::weeks(i64::from(horizon_weeks));
        let approved: Option<String> = self
            .connection
            .query_row(
                "SELECT approved_through FROM todo_generation_state WHERE id=1",
                [],
                |row| row.get(0),
            )
            .map_err(error)?;
        let approved = approved.as_deref().map(date).transpose()?;
        let all = series(&self.connection)?;
        let mut missed = 0;
        for item in &all {
            let mut cursor = item.clone();
            loop {
                let candidate = next(&cursor)?;
                if candidate >= today || !due_before_end(&cursor, candidate) {
                    break;
                }
                if approved.is_none_or(|end| candidate > end) {
                    missed += 1;
                }
                if missed > MISSED_PROMPT_THRESHOLD {
                    break;
                }
                cursor.last = candidate;
            }
            if missed > MISSED_PROMPT_THRESHOLD {
                break;
            }
        }
        if missed > MISSED_PROMPT_THRESHOLD {
            let id = Uuid::new_v4().to_string();
            self.connection.execute("UPDATE todo_generation_state SET pending_id=?1,pending_count=?2,pending_through=?3 WHERE id=1",
                params![id,missed as i64,text(today-Duration::days(1))]).map_err(error)?;
            return Ok(GenerationOutcome::Pending(id));
        }
        let tx = self.connection.transaction().map_err(error)?;
        let mut created = 0;
        let mut unfinished = false;
        let mut generated_dates = Vec::new();
        for mut item in all {
            loop {
                let candidate = next(&item)?;
                if candidate > through || !due_before_end(&item, candidate) {
                    break;
                }
                if created >= BATCH_SIZE {
                    unfinished = true;
                    break;
                }
                let date_text = text(candidate);
                let exists: bool = tx
                    .query_row(
                        "SELECT EXISTS(SELECT 1 FROM todo_task WHERE series_id=?1 AND due_date=?2)",
                        params![item.id, date_text],
                        |row| row.get(0),
                    )
                    .map_err(error)?;
                if !exists {
                    let order: i64 = tx.query_row("SELECT COALESCE(MAX(manual_order),0)+1 FROM todo_task WHERE project_id IS ?1",params![item.project_id],|row| row.get(0)).map_err(error)?;
                    let created_ms = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis() as i64;
                    tx.execute("INSERT INTO todo_task
                        (id,series_id,name,description,due_date,repeat_kind,repeat_days,completed_at_ms,created_at_ms,recurrence_head,anchor_day,
                         project_id,due_time,priority,status,previous_status,manual_order,tags,notify_overdue,repeat_end_date)
                        VALUES (?1,?2,?3,?4,?5,?6,?7,NULL,?8,0,?9,?10,?11,?12,'no','no',?13,?14,?15,?16)",
                        params![Uuid::new_v4().to_string(),item.id,item.name,item.description,date_text,item.kind,
                            serde_json::to_string(&item.days).map_err(error)?,created_ms,item.anchor,item.project_id,item.due_time,
                            item.priority,order,item.tags,item.notify_overdue,item.end.map(text)]).map_err(error)?;
                    created += 1;
                    generated_dates.push(date_text.clone());
                }
                item.last = candidate;
                tx.execute(
                    "UPDATE todo_series SET last_generated=?2 WHERE id=?1",
                    params![item.id, date_text],
                )
                .map_err(error)?;
            }
        }
        for due in generated_dates {
            tx.execute(
                "INSERT OR IGNORE INTO todo_dependency(prerequisite_id,dependent_id)
                SELECT p.id,d.id FROM todo_series_dependency e
                JOIN todo_task p ON p.series_id=e.prerequisite_series_id AND p.due_date=?1
                JOIN todo_task d ON d.series_id=e.dependent_series_id AND d.due_date=?1
                WHERE p.project_id IS d.project_id AND p.id<>d.id",
                [due],
            )
            .map_err(error)?;
        }
        if !unfinished {
            tx.execute(
                "UPDATE todo_generation_state SET last_check_day=?2 WHERE id=1",
                params![1, text(today)],
            )
            .map_err(error)?;
        }
        tx.commit().map_err(error)?;
        if created > 0 {
            Ok(GenerationOutcome::Created(created))
        } else {
            Ok(GenerationOutcome::UpToDate)
        }
    }
    pub(crate) fn resolve_generation(&mut self, id: &str, keep: bool) -> Result<(), String> {
        let tx = self.connection.transaction().map_err(error)?;
        let pending: (Option<String>, Option<String>) = tx
            .query_row(
                "SELECT pending_id,pending_through FROM todo_generation_state WHERE id=1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(error)?;
        let (Some(current), Some(through)) = pending else {
            return Err("No missed Todo batch is pending".into());
        };
        if current != id {
            return Err("Missed Todo batch changed".into());
        }
        if keep {
            tx.execute("UPDATE todo_generation_state SET approved_through=?1,pending_id=NULL,pending_count=0,pending_through=NULL WHERE id=1",params![through]).map_err(error)?;
        } else {
            for mut item in series(&tx)? {
                let limit = date(&through)?;
                loop {
                    let candidate = next(&item)?;
                    if candidate > limit || !due_before_end(&item, candidate) {
                        break;
                    }
                    item.last = candidate;
                }
                tx.execute(
                    "UPDATE todo_series SET last_generated=?2 WHERE id=?1",
                    params![item.id, text(item.last)],
                )
                .map_err(error)?;
            }
            tx.execute("UPDATE todo_generation_state SET pending_id=NULL,pending_count=0,pending_through=NULL WHERE id=1",[]).map_err(error)?;
        }
        tx.commit().map_err(error)?;
        Ok(())
    }
}

pub(crate) fn start_monitor(app: tauri::AppHandle, state: Arc<ClockState>) {
    thread::spawn(move || {
        let mut checked: Option<(NaiveDate, u16)> = None;
        loop {
            let today = Local::now().date_naive();
            let overdue = state
                .todo_db
                .lock()
                .unwrap()
                .overdue_candidates(Local::now().naive_local());
            match overdue {
                Ok(candidates) => {
                    for (id, name) in candidates {
                        if let Err(error) =
                            crate::notifications::publish_todo_overdue(&app, &state, &id, &name)
                        {
                            eprintln!("Todo overdue notice failed: {error}");
                        } else if let Err(error) =
                            state.todo_db.lock().unwrap().mark_overdue_sent(&id)
                        {
                            eprintln!("Todo overdue state failed: {error}");
                        }
                    }
                }
                Err(error) => eprintln!("Todo overdue scan failed: {error}"),
            }
            let weeks = configured_horizon(&state);
            if checked != Some((today, weeks)) {
                match generate_now(&app, &state) {
                    Ok(GenerationOutcome::Created(_) | GenerationOutcome::UpToDate) => {
                        checked = Some((today, weeks))
                    }
                    Ok(GenerationOutcome::Pending(_)) => {}
                    Err(error) => eprintln!("Todo generation failed: {error}"),
                }
            }
            thread::sleep(StdDuration::from_secs(60));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample_db() -> (TodoDatabase, std::path::PathBuf) {
        let path =
            std::env::temp_dir().join(format!("topclock-todo-recurrence-{}.db", Uuid::new_v4()));
        (TodoDatabase::open(&path).unwrap(), path)
    }
    fn add_series(db: &TodoDatabase, id: &str, start: &str, end: Option<&str>) {
        db.connection.execute("INSERT INTO todo_task
            (id,series_id,name,description,due_date,repeat_kind,repeat_days,created_at_ms,anchor_day)
            VALUES (?1,?1,?1,'',?2,'daily','[]',0,1)",params![id,start]).unwrap();
        db.connection.execute("INSERT INTO todo_series
            (id,last_generated,start_date,end_date,name,description,due_time,priority,tags,notify_overdue,repeat_kind,repeat_days,anchor_day)
            VALUES (?1,?2,?2,?3,?1,'',NULL,'medium','[]',0,'daily','[]',1)",params![id,start,end]).unwrap();
    }
    #[test]
    fn daily_generation_fills_horizon_independent_of_completion_and_respects_end() {
        let (mut db, path) = sample_db();
        add_series(&db, "a", "2026-01-01", Some("2026-01-05"));
        db.connection
            .execute(
                "UPDATE todo_task SET completed_at_ms=1,status='completed' WHERE id='a'",
                [],
            )
            .unwrap();
        assert_eq!(
            db.generate_daily(date("2026-01-02").unwrap(), 2).unwrap(),
            GenerationOutcome::Created(4)
        );
        assert_eq!(
            db.generate_daily(date("2026-01-02").unwrap(), 2).unwrap(),
            GenerationOutcome::UpToDate
        );
        let count: i64 = db
            .connection
            .query_row("SELECT count(*) FROM todo_task", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 5);
        drop(db);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn large_missed_batch_waits_for_explicit_skip_then_keeps_future() {
        let (mut db, path) = sample_db();
        add_series(&db, "a", "2025-12-01", None);
        let today = date("2026-01-01").unwrap();
        let GenerationOutcome::Pending(id) = db.generate_daily(today, 2).unwrap() else {
            panic!("expected prompt")
        };
        assert_eq!(
            db.generate_daily(today, 2).unwrap(),
            GenerationOutcome::Pending(id.clone())
        );
        db.resolve_generation(&id, false).unwrap();
        assert!(matches!(
            db.generate_daily(today, 2).unwrap(),
            GenerationOutcome::Created(_)
        ));
        let missed: i64 = db
            .connection
            .query_row(
                "SELECT count(*) FROM todo_task WHERE due_date<'2026-01-01'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(missed, 1);
        drop(db);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn matching_series_copy_edges_only_within_same_generation() {
        let (mut db, path) = sample_db();
        add_series(&db, "first", "2026-01-01", Some("2026-01-03"));
        add_series(&db, "second", "2026-01-01", Some("2026-01-03"));
        db.connection
            .execute(
                "INSERT INTO todo_series_dependency VALUES ('first','second')",
                [],
            )
            .unwrap();
        db.generate_daily(date("2026-01-01").unwrap(), 2).unwrap();
        let edges: i64 = db
            .connection
            .query_row("SELECT count(*) FROM todo_dependency", [], |row| row.get(0))
            .unwrap();
        assert_eq!(edges, 2);
        let cross: i64=db.connection.query_row("SELECT count(*) FROM todo_dependency e JOIN todo_task p ON p.id=e.prerequisite_id JOIN todo_task d ON d.id=e.dependent_id WHERE p.due_date<>d.due_date",[],|row| row.get(0)).unwrap();
        assert_eq!(cross, 0);
        drop(db);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn date_only_alert_waits_until_next_day_nine_and_timed_alert_uses_same_day() {
        let (db, path) = sample_db();
        db.connection.execute("INSERT INTO todo_task (id,series_id,name,description,due_date,due_time,repeat_kind,repeat_days,created_at_ms,notify_overdue)
            VALUES ('plain','plain','plain','','2026-01-01',NULL,'none','[]',0,1),('timed','timed','timed','','2026-01-01','14:30','none','[]',0,1)",[]).unwrap();
        let at = |day: &str, time: &str| {
            date(day)
                .unwrap()
                .and_time(NaiveTime::parse_from_str(time, "%H:%M").unwrap())
        };
        assert!(db
            .overdue_candidates(at("2026-01-01", "14:29"))
            .unwrap()
            .is_empty());
        assert_eq!(
            db.overdue_candidates(at("2026-01-01", "14:30"))
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            db.overdue_candidates(at("2026-01-02", "09:00"))
                .unwrap()
                .len(),
            2
        );
        db.mark_overdue_sent("plain").unwrap();
        assert_eq!(
            db.overdue_candidates(at("2026-01-02", "09:01"))
                .unwrap()
                .len(),
            1
        );
        drop(db);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn monthly_schedule_recovers_original_day_after_february() {
        let (mut db, path) = sample_db();
        add_series(&db, "month", "2026-01-31", Some("2026-03-31"));
        db.connection
            .execute(
                "UPDATE todo_series SET repeat_kind='monthly',anchor_day=31 WHERE id='month'",
                [],
            )
            .unwrap();
        db.generate_daily(date("2026-01-31").unwrap(), 9).unwrap();
        let days: Vec<String> = db
            .connection
            .prepare("SELECT due_date FROM todo_task WHERE series_id='month' ORDER BY due_date")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        assert_eq!(days, ["2026-01-31", "2026-02-28", "2026-03-31"]);
        drop(db);
        std::fs::remove_file(path).unwrap();
    }
}
