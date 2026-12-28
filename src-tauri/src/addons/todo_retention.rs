//! Durable archive eligibility and cleanup for Todo occurrence rows.
use super::todo::TodoDatabase;
use crate::state::ClockState;
use chrono::{DateTime, Duration, Local, Months};
use rusqlite::params;
use std::{collections::HashMap, sync::Arc};
use tauri::Emitter;

fn error(value: impl std::fmt::Display) -> String { format!("Todo retention: {value}") }
fn valid(value: &str) -> bool { matches!(value, "never" | "week" | "month" | "year") }

fn cutoff(now: DateTime<Local>, retention: &str) -> Result<Option<i64>, String> {
    let before = match retention {
        "never" => return Ok(None),
        "week" => now.checked_sub_signed(Duration::weeks(1)),
        "month" => now.checked_sub_months(Months::new(1)),
        "year" => now.checked_sub_months(Months::new(12)),
        _ => return Err("Invalid archive retention".into()),
    };
    Ok(Some(before.ok_or("Archive retention date is out of range")?.timestamp_millis()))
}

impl TodoDatabase {
    pub(crate) fn archive_retention(&self) -> Result<String, String> {
        self.connection.query_row("SELECT archive_retention FROM todo_preferences WHERE id=1", [],
            |row| row.get(0)).map_err(error)
    }

    // The graph is small enough to inspect as one component pass. Eligibility is
    // saved, so a deleted final member still starts the clock at deletion time.
    pub(crate) fn refresh_archive_ready(&mut self, now_ms: i64) -> Result<(), String> {
        let mut statement = self.connection.prepare("SELECT id,completed_at_ms,archive_ready_at_ms,archive_had_links FROM todo_task").map_err(error)?;
        let rows = statement.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<i64>>(1)?,
            row.get::<_, Option<i64>>(2)?, row.get::<_, bool>(3)?))).map_err(error)?
            .collect::<rusqlite::Result<Vec<_>>>().map_err(error)?;
        drop(statement);
        let by_id: HashMap<_, _> = rows.iter().enumerate().map(|(index, row)| (row.0.as_str(), index)).collect();
        let mut neighbors = vec![Vec::<usize>::new(); rows.len()];
        let mut edges = self.connection.prepare("SELECT prerequisite_id,dependent_id FROM todo_dependency").map_err(error)?;
        let links = edges.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))
            .map_err(error)?.collect::<rusqlite::Result<Vec<_>>>().map_err(error)?;
        drop(edges);
        for (a, b) in links {
            if let (Some(&left), Some(&right)) = (by_id.get(a.as_str()), by_id.get(b.as_str())) {
                neighbors[left].push(right);
                neighbors[right].push(left);
            }
        }
        let mut seen = vec![false; rows.len()];
        let mut updates = Vec::new();
        for first in 0..rows.len() {
            if seen[first] { continue; }
            let mut component = vec![first];
            seen[first] = true;
            let mut cursor = 0;
            while cursor < component.len() {
                for &next in &neighbors[component[cursor]] {
                    if !seen[next] { seen[next] = true; component.push(next); }
                }
                cursor += 1;
            }
            let complete = component.iter().all(|&index| rows[index].1.is_some());
            let shared_ready = component.first().and_then(|&index| rows[index].2)
                .filter(|ready| component.iter().all(|&index| rows[index].2 == Some(*ready)));
            let ready = if !complete { None } else if component.len() == 1 && !rows[first].3 && neighbors[first].is_empty() {
                Some(rows[first].1.unwrap())
            } else { Some(shared_ready.unwrap_or(now_ms)) };
            for &index in &component {
                let had_links = rows[index].3 || !neighbors[index].is_empty();
                if rows[index].2 != ready || rows[index].3 != had_links {
                    updates.push((rows[index].0.clone(), ready, had_links));
                }
            }
        }
        if updates.is_empty() { return Ok(()); }
        let tx = self.connection.transaction().map_err(error)?;
        for (id, ready, had_links) in updates {
            tx.execute("UPDATE todo_task SET archive_ready_at_ms=?2,archive_had_links=?3 WHERE id=?1",
                params![id, ready, had_links]).map_err(error)?;
        }
        tx.commit().map_err(error)
    }

    fn eligible_count(&self, cutoff_ms: i64) -> Result<i64, String> {
        self.connection.query_row("SELECT COUNT(*) FROM todo_task WHERE completed_at_ms IS NOT NULL
            AND archive_ready_at_ms IS NOT NULL AND archive_ready_at_ms<=?1", [cutoff_ms],
            |row| row.get(0)).map_err(error)
    }

    pub(crate) fn preview_archive_retention(&mut self, retention: &str, now: DateTime<Local>) -> Result<i64, String> {
        let Some(cutoff_ms) = cutoff(now, retention)? else { return Ok(0); };
        self.refresh_archive_ready(now.timestamp_millis())?;
        self.eligible_count(cutoff_ms)
    }

    pub(crate) fn set_archive_retention(&mut self, retention: &str, confirmed: bool, now: DateTime<Local>) -> Result<(), String> {
        if !valid(retention) { return Err("Invalid archive retention".into()); }
        if retention != self.archive_retention()? && !confirmed && self.preview_archive_retention(retention, now)? > 0 {
            return Err("Confirm deletion of existing archived tasks".into());
        }
        self.connection.execute("UPDATE todo_preferences SET archive_retention=?1 WHERE id=1", [retention]).map_err(error)?;
        Ok(())
    }

    pub(crate) fn prune_archive(&mut self, now: DateTime<Local>) -> Result<bool, String> {
        self.refresh_archive_ready(now.timestamp_millis())?;
        let retention = self.archive_retention()?;
        let Some(cutoff_ms) = cutoff(now, &retention)? else { return Ok(false); };
        if self.eligible_count(cutoff_ms)? == 0 { return Ok(false); }
        let tx = self.connection.transaction().map_err(error)?;
        tx.execute("DELETE FROM todo_dependency WHERE prerequisite_id IN
            (SELECT id FROM todo_task WHERE completed_at_ms IS NOT NULL AND archive_ready_at_ms<=?1)
            OR dependent_id IN (SELECT id FROM todo_task WHERE completed_at_ms IS NOT NULL AND archive_ready_at_ms<=?1)",
            [cutoff_ms]).map_err(error)?;
        let removed = tx.execute("DELETE FROM todo_task WHERE completed_at_ms IS NOT NULL AND archive_ready_at_ms<=?1",
            [cutoff_ms]).map_err(error)?;
        tx.commit().map_err(error)?;
        Ok(removed > 0)
    }
}

pub(crate) fn run_cleanup(app: &tauri::AppHandle, state: &Arc<ClockState>) -> Result<(), String> {
    let mut db = state.todo_db.lock().unwrap();
    if db.prune_archive(Local::now())? {
        let snapshot = db.snapshot()?;
        let _ = app.emit("todos-changed", snapshot);
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn get_todo_retention(state: tauri::State<'_, Arc<ClockState>>) -> Result<String, String> {
    state.todo_db.lock().unwrap().archive_retention()
}

#[tauri::command]
pub(crate) fn preview_todo_retention(state: tauri::State<'_, Arc<ClockState>>, retention: String) -> Result<i64, String> {
    state.todo_db.lock().unwrap().preview_archive_retention(&retention, Local::now())
}

#[tauri::command]
pub(crate) fn set_todo_retention(app: tauri::AppHandle, state: tauri::State<'_, Arc<ClockState>>,
    retention: String, confirmed: bool) -> Result<String, String> {
    state.todo_db.lock().unwrap().set_archive_retention(&retention, confirmed, Local::now())?;
    run_cleanup(&app, state.inner())?;
    Ok(retention)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use uuid::Uuid;

    fn db() -> (TodoDatabase, std::path::PathBuf) {
        let path = std::env::temp_dir().join(format!("topclock-retention-{}.db", Uuid::new_v4()));
        (TodoDatabase::open(&path).unwrap(), path)
    }
    fn insert(db: &TodoDatabase, id: &str, completed: Option<i64>) {
        db.connection.execute("INSERT INTO todo_task
            (id,series_id,name,description,repeat_kind,repeat_days,completed_at_ms,created_at_ms)
            VALUES (?1,?1,?1,'','none','[]',?2,0)", params![id, completed]).unwrap();
    }
    fn ready(db: &TodoDatabase, id: &str) -> Option<i64> {
        db.connection.query_row("SELECT archive_ready_at_ms FROM todo_task WHERE id=?1", [id],
            |row| row.get(0)).unwrap()
    }
    fn at(ms: i64) -> DateTime<Local> { Local.timestamp_millis_opt(ms).single().unwrap() }

    #[test]
    fn linked_group_waits_for_last_completion_and_prunes_together() {
        let (mut db, path) = db();
        insert(&db, "a", Some(1_000));
        insert(&db, "b", None);
        db.connection.execute("INSERT INTO todo_series
            (id,last_generated,start_date,name,description,priority,tags,notify_overdue,repeat_kind,repeat_days,anchor_day)
            VALUES ('a','1970-01-01','1970-01-01','a','','medium','[]',0,'daily','[]',1)", []).unwrap();
        db.connection.execute("INSERT INTO todo_dependency VALUES ('a','b')", []).unwrap();
        db.refresh_archive_ready(1_000).unwrap();
        assert_eq!(ready(&db, "a"), None);
        db.connection.execute("UPDATE todo_task SET completed_at_ms=?1 WHERE id='b'", [5 * 86_400_000_i64]).unwrap();
        db.refresh_archive_ready(5 * 86_400_000).unwrap();
        assert_eq!(ready(&db, "a"), Some(5 * 86_400_000));
        assert_eq!(ready(&db, "b"), Some(5 * 86_400_000));
        db.set_archive_retention("week", true, at(8 * 86_400_000)).unwrap();
        assert!(!db.prune_archive(at(8 * 86_400_000)).unwrap());
        assert!(db.prune_archive(at(13 * 86_400_000)).unwrap());
        let count: i64 = db.connection.query_row("SELECT COUNT(*) FROM todo_task", [], |row| row.get(0)).unwrap();
        assert_eq!(count, 0);
        let series_count: i64 = db.connection.query_row("SELECT COUNT(*) FROM todo_series", [], |row| row.get(0)).unwrap();
        assert_eq!(series_count, 1);
        drop(db); std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn deleting_final_unfinished_link_starts_clock_at_deletion() {
        let (mut db, path) = db();
        insert(&db, "done", Some(1_000));
        insert(&db, "open", None);
        db.connection.execute("INSERT INTO todo_dependency VALUES ('done','open')", []).unwrap();
        db.delete_task_with_rewire("open").unwrap();
        db.refresh_archive_ready(10_000).unwrap();
        assert_eq!(ready(&db, "done"), Some(10_000));
        db.refresh_archive_ready(20_000).unwrap();
        assert_eq!(ready(&db, "done"), Some(10_000));
        drop(db); std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn reopening_one_member_clears_group_eligibility() {
        let (mut db, path) = db();
        insert(&db, "a", Some(1_000));
        insert(&db, "b", Some(2_000));
        db.connection.execute("INSERT INTO todo_dependency VALUES ('a','b')", []).unwrap();
        db.refresh_archive_ready(3_000).unwrap();
        assert_eq!(ready(&db, "a"), Some(3_000));
        db.connection.execute("UPDATE todo_task SET completed_at_ms=NULL WHERE id='b'", []).unwrap();
        db.refresh_archive_ready(4_000).unwrap();
        assert_eq!(ready(&db, "a"), None);
        assert_eq!(ready(&db, "b"), None);
        db.connection.execute("UPDATE todo_task SET completed_at_ms=5000 WHERE id='b'", []).unwrap();
        db.refresh_archive_ready(5_000).unwrap();
        assert_eq!(ready(&db, "a"), Some(5_000));
        drop(db); std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn old_standalone_task_needs_confirmation_when_enabling_cleanup() {
        let (mut db, path) = db();
        insert(&db, "old", Some(1_000));
        assert_eq!(db.archive_retention().unwrap(), "never");
        let now = at(10 * 86_400_000);
        assert_eq!(db.preview_archive_retention("week", now).unwrap(), 1);
        assert!(db.set_archive_retention("week", false, now).is_err());
        assert_eq!(db.archive_retention().unwrap(), "never");
        db.set_archive_retention("week", true, now).unwrap();
        assert!(db.prune_archive(now).unwrap());
        drop(db); std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn version_five_upgrade_keeps_tasks_and_defaults_retention() {
        let (db, path) = db();
        db.connection.execute_batch("DROP INDEX todo_archive_ready;
            ALTER TABLE todo_task DROP COLUMN archive_ready_at_ms;
            ALTER TABLE todo_task DROP COLUMN archive_had_links;
            ALTER TABLE todo_series DROP COLUMN removed;
            ALTER TABLE todo_series DROP COLUMN paused;
            DROP TABLE todo_preferences;
            PRAGMA user_version=5;").unwrap();
        insert(&db, "kept", Some(1_000));
        drop(db);
        let mut upgraded = TodoDatabase::open(&path).unwrap();
        assert_eq!(upgraded.archive_retention().unwrap(), "never");
        assert_eq!(upgraded.preview_archive_retention("week", at(10 * 86_400_000)).unwrap(), 1);
        assert_eq!(ready(&upgraded, "kept"), Some(1_000));
        drop(upgraded); std::fs::remove_file(path).unwrap();
    }
}
