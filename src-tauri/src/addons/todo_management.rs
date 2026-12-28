//! Project, tag, dependency and order operations for the local Todo database.
use super::todo::{now_ms, TodoDatabase, TodoTask};
use crate::state::ClockState;
use rusqlite::{params, OptionalExtension, Transaction};
use serde::Serialize;
use std::{collections::HashSet, sync::Arc};
use tauri::Emitter;
use uuid::Uuid;

fn error(value: impl std::fmt::Display) -> String {
    format!("Todo database: {value}")
}

#[derive(Clone, Serialize)]
pub(crate) struct TodoProject {
    id: String,
    name: String,
    color: String,
    manual_order: i64,
}
#[derive(Clone, Serialize)]
pub(crate) struct TodoTag {
    id: String,
    project_id: Option<String>,
    name: String,
}
#[derive(Clone, Serialize)]
pub(crate) struct TodoDependency {
    prerequisite_id: String,
    dependent_id: String,
}
#[derive(Clone, Serialize)]
pub(crate) struct TodoSnapshot {
    tasks: Vec<TodoTask>,
    projects: Vec<TodoProject>,
    tags: Vec<TodoTag>,
    dependencies: Vec<TodoDependency>,
}

fn validate_project(name: &str, color: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 40 {
        return Err("Project name must be 1–40 characters".into());
    }
    if color.len() != 7
        || !color.starts_with('#')
        || !color[1..].bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err("Project color must be #RRGGBB".into());
    }
    Ok(name.into())
}
fn validate_tag(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 40 {
        return Err("Tag name must be 1–40 characters".into());
    }
    Ok(name.into())
}
fn check_project(tx: &Transaction<'_>, project_id: Option<&str>) -> Result<(), String> {
    if let Some(id) = project_id {
        let found: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM todo_project WHERE id=?1)",
                [id],
                |row| row.get(0),
            )
            .map_err(error)?;
        if !found {
            return Err("Todo project no longer exists".into());
        }
    }
    Ok(())
}
fn delete_with_rewire(tx: &Transaction<'_>, id: &str) -> Result<(), String> {
    // A deleted task can be the final unfinished member of an archived group.
    // Remember its former neighbors before removing the edges.
    tx.execute("UPDATE todo_task SET archive_had_links=1 WHERE id IN
        (SELECT prerequisite_id FROM todo_dependency WHERE dependent_id=?1
         UNION SELECT dependent_id FROM todo_dependency WHERE prerequisite_id=?1)", [id]).map_err(error)?;
    let mut parents = tx
        .prepare("SELECT prerequisite_id FROM todo_dependency WHERE dependent_id=?1")
        .map_err(error)?;
    let parents = parents
        .query_map([id], |row| row.get::<_, String>(0))
        .map_err(error)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(error)?;
    let mut children = tx
        .prepare("SELECT dependent_id FROM todo_dependency WHERE prerequisite_id=?1")
        .map_err(error)?;
    let children = children
        .query_map([id], |row| row.get::<_, String>(0))
        .map_err(error)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(error)?;
    tx.execute(
        "DELETE FROM todo_dependency WHERE prerequisite_id=?1 OR dependent_id=?1",
        [id],
    )
    .map_err(error)?;
    for parent in &parents {
        for child in &children {
            if parent != child {
                tx.execute(
                    "INSERT OR IGNORE INTO todo_dependency VALUES (?1,?2)",
                    params![parent, child],
                )
                .map_err(error)?;
            }
        }
    }
    tx.execute("DELETE FROM todo_task WHERE id=?1", [id])
        .map_err(error)?;
    Ok(())
}
pub(crate) fn apply_dependencies_tx(
    tx: &Transaction<'_>,
    id: &str,
    prerequisites: &[String],
) -> Result<(), String> {
    if prerequisites.len() > 100
        || prerequisites.iter().collect::<HashSet<_>>().len() != prerequisites.len()
    {
        return Err("Invalid dependency list".into());
    }
    let project: Option<Option<String>> = tx
        .query_row(
            "SELECT project_id FROM todo_task WHERE id=?1",
            [id],
            |row| row.get(0),
        )
        .optional()
        .map_err(error)?;
    let project = project.ok_or("Todo not found")?;
    tx.execute("DELETE FROM todo_dependency WHERE dependent_id=?1", [id])
        .map_err(error)?;
    for parent in prerequisites {
        if parent == id {
            return Err("Todo cannot depend on itself".into());
        }
        let parent_project: Option<Option<String>> = tx
            .query_row(
                "SELECT project_id FROM todo_task WHERE id=?1",
                [parent],
                |row| row.get(0),
            )
            .optional()
            .map_err(error)?;
        if parent_project != Some(project.clone()) {
            return Err("Dependencies must stay in one project".into());
        }
        let cycle: bool = tx.query_row("WITH RECURSIVE reach(id) AS (
            SELECT dependent_id FROM todo_dependency WHERE prerequisite_id=?1
            UNION SELECT d.dependent_id FROM todo_dependency d JOIN reach r ON d.prerequisite_id=r.id)
            SELECT EXISTS(SELECT 1 FROM reach WHERE id=?2)",params![id,parent],|row| row.get(0)).map_err(error)?;
        if cycle {
            return Err("Todo dependency cycle".into());
        }
        tx.execute(
            "INSERT INTO todo_dependency VALUES (?1,?2)",
            params![parent, id],
        )
        .map_err(error)?;
    }
    Ok(())
}
pub(crate) fn apply_future_dependencies_tx(
    tx: &Transaction<'_>,
    id: &str,
    prerequisites: &[String],
    strict: bool,
) -> Result<(), String> {
    let dependent: Option<(String, String)> = tx
        .query_row(
            "SELECT series_id,due_date FROM todo_task WHERE id=?1 AND repeat_kind<>'none'",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(error)?;
    let Some((series_id, due)) = dependent else {
        if strict {
            return Err("This Todo does not repeat".into());
        } else {
            return Ok(());
        }
    };
    let signature: Option<(String,String,String,Option<String>)> = tx.query_row(
        "SELECT start_date,repeat_kind,repeat_days,project_id FROM todo_series WHERE id=?1 AND active=1",[&series_id],
        |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?))).optional().map_err(error)?;
    let Some(signature) = signature else {
        if strict {
            return Err("Recurring series is unavailable".into());
        } else {
            return Ok(());
        }
    };
    let mut parent_series = Vec::new();
    for parent_id in prerequisites {
        let parent: Option<(String,String,String,Option<String>)> = tx.query_row(
            "SELECT s.id,s.start_date,s.repeat_kind,s.project_id FROM todo_task t JOIN todo_series s ON s.id=t.series_id
             WHERE t.id=?1 AND s.active=1 AND t.repeat_kind<>'none' AND t.due_date=?2",params![parent_id,due],
            |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?))).optional().map_err(error)?;
        let Some((parent_series_id, start, kind, project)) = parent else {
            if strict {
                return Err("Future dependency needs matching recurring tasks".into());
            } else {
                continue;
            }
        };
        let parent_days: String = tx
            .query_row(
                "SELECT repeat_days FROM todo_series WHERE id=?1",
                [&parent_series_id],
                |row| row.get(0),
            )
            .map_err(error)?;
        if parent_series_id == series_id || (start, kind, parent_days, project) != signature {
            if strict {
                return Err("Recurring dependencies must share schedule and start date".into());
            } else {
                continue;
            }
        }
        parent_series.push(parent_series_id);
    }
    tx.execute(
        "DELETE FROM todo_series_dependency WHERE dependent_series_id=?1",
        [&series_id],
    )
    .map_err(error)?;
    tx.execute(
        "DELETE FROM todo_dependency WHERE dependent_id IN
        (SELECT id FROM todo_task WHERE series_id=?1 AND due_date>?2 AND completed_at_ms IS NULL)",
        params![series_id, due],
    )
    .map_err(error)?;
    for parent in parent_series {
        let cycle: bool = tx.query_row("WITH RECURSIVE reach(id) AS (
            SELECT dependent_series_id FROM todo_series_dependency WHERE prerequisite_series_id=?1
            UNION SELECT e.dependent_series_id FROM todo_series_dependency e JOIN reach r ON e.prerequisite_series_id=r.id)
            SELECT EXISTS(SELECT 1 FROM reach WHERE id=?2)",params![series_id,parent],|row| row.get(0)).map_err(error)?;
        if cycle {
            return Err("Recurring dependency cycle".into());
        }
        tx.execute(
            "INSERT INTO todo_series_dependency VALUES (?1,?2)",
            params![parent, series_id],
        )
        .map_err(error)?;
        tx.execute(
            "INSERT OR IGNORE INTO todo_dependency(prerequisite_id,dependent_id)
            SELECT p.id,d.id FROM todo_task p JOIN todo_task d ON p.due_date=d.due_date
            WHERE p.series_id=?1 AND d.series_id=?2 AND d.due_date>?3 AND d.completed_at_ms IS NULL
            AND p.project_id IS d.project_id",
            params![parent, series_id, due],
        )
        .map_err(error)?;
    }
    Ok(())
}

impl TodoDatabase {
    pub(crate) fn snapshot(&self) -> Result<TodoSnapshot, String> {
        let projects = self
            .connection
            .prepare("SELECT id,name,color,manual_order FROM todo_project ORDER BY manual_order,id")
            .map_err(error)?
            .query_map([], |row| {
                Ok(TodoProject {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    color: row.get(2)?,
                    manual_order: row.get(3)?,
                })
            })
            .map_err(error)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(error)?;
        let tags = self
            .connection
            .prepare("SELECT id,project_id,name FROM todo_tag ORDER BY name COLLATE NOCASE,id")
            .map_err(error)?
            .query_map([], |row| {
                Ok(TodoTag {
                    id: row.get(0)?,
                    project_id: row.get(1)?,
                    name: row.get(2)?,
                })
            })
            .map_err(error)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(error)?;
        let dependencies = self
            .connection
            .prepare("SELECT prerequisite_id,dependent_id FROM todo_dependency")
            .map_err(error)?
            .query_map([], |row| {
                Ok(TodoDependency {
                    prerequisite_id: row.get(0)?,
                    dependent_id: row.get(1)?,
                })
            })
            .map_err(error)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(error)?;
        Ok(TodoSnapshot {
            tasks: self.list(false)?,
            projects,
            tags,
            dependencies,
        })
    }

    fn create_project(&mut self, name: String, color: String) -> Result<TodoSnapshot, String> {
        let name = validate_project(&name, &color)?;
        let order: i64 = self
            .connection
            .query_row(
                "SELECT COALESCE(MAX(manual_order),0)+1 FROM todo_project",
                [],
                |row| row.get(0),
            )
            .map_err(error)?;
        self.connection
            .execute(
                "INSERT INTO todo_project VALUES (?1,?2,?3,?4)",
                params![Uuid::new_v4().to_string(), name, color, order],
            )
            .map_err(error)?;
        self.snapshot()
    }
    fn update_project(
        &mut self,
        id: &str,
        name: String,
        color: String,
    ) -> Result<TodoSnapshot, String> {
        let name = validate_project(&name, &color)?;
        if self
            .connection
            .execute(
                "UPDATE todo_project SET name=?2,color=?3 WHERE id=?1",
                params![id, name, color],
            )
            .map_err(error)?
            == 0
        {
            return Err("Todo project not found".into());
        }
        self.snapshot()
    }
    fn delete_project(&mut self, id: &str, delete_completed: bool) -> Result<TodoSnapshot, String> {
        let tx = self.connection.transaction().map_err(error)?;
        check_project(&tx, Some(id))?;
        let mut stmt = tx
            .prepare(
                "SELECT id FROM todo_task WHERE project_id=?1 AND (completed_at_ms IS NULL OR ?2)",
            )
            .map_err(error)?;
        let ids = stmt
            .query_map(params![id, delete_completed], |row| row.get::<_, String>(0))
            .map_err(error)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(error)?;
        drop(stmt);
        for task_id in ids {
            delete_with_rewire(&tx, &task_id)?;
        }
        tx.execute("UPDATE todo_series SET active=0 WHERE project_id=?1", [id])
            .map_err(error)?;
        tx.execute(
            "DELETE FROM todo_series_dependency WHERE prerequisite_series_id IN
            (SELECT id FROM todo_series WHERE project_id=?1) OR dependent_series_id IN
            (SELECT id FROM todo_series WHERE project_id=?1)",
            [id],
        )
        .map_err(error)?;
        if !delete_completed {
            tx.execute("INSERT OR IGNORE INTO todo_tag (id,project_id,name) SELECT lower(hex(randomblob(16))),NULL,name FROM todo_tag WHERE project_id=?1", [id]).map_err(error)?;
            tx.execute(
                "UPDATE todo_task SET project_id=NULL WHERE project_id=?1",
                [id],
            )
            .map_err(error)?;
        }
        tx.execute("DELETE FROM todo_tag WHERE project_id=?1", [id])
            .map_err(error)?;
        tx.execute("DELETE FROM todo_project WHERE id=?1", [id])
            .map_err(error)?;
        tx.commit().map_err(error)?;
        self.refresh_archive_ready(now_ms())?;
        self.snapshot()
    }
    fn create_tag(
        &mut self,
        project_id: Option<String>,
        name: String,
    ) -> Result<TodoSnapshot, String> {
        let name = validate_tag(&name)?;
        let tx = self.connection.transaction().map_err(error)?;
        check_project(&tx, project_id.as_deref())?;
        tx.execute(
            "INSERT INTO todo_tag VALUES (?1,?2,?3)",
            params![Uuid::new_v4().to_string(), project_id, name],
        )
        .map_err(error)?;
        tx.commit().map_err(error)?;
        self.snapshot()
    }
    fn rename_tag(&mut self, id: &str, name: String) -> Result<TodoSnapshot, String> {
        let name = validate_tag(&name)?;
        let tx = self.connection.transaction().map_err(error)?;
        let old: String = tx
            .query_row("SELECT name FROM todo_tag WHERE id=?1", [id], |row| {
                row.get(0)
            })
            .optional()
            .map_err(error)?
            .ok_or("Todo tag not found")?;
        tx.execute("UPDATE todo_tag SET name=?2 WHERE id=?1", params![id, name])
            .map_err(error)?;
        let mut stmt = tx.prepare("SELECT id,tags FROM todo_task WHERE EXISTS (SELECT 1 FROM todo_tag WHERE id=?1 AND todo_tag.project_id IS todo_task.project_id)").map_err(error)?;
        let rows = stmt
            .query_map([id], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(error)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(error)?;
        drop(stmt);
        for (task_id, json) in rows {
            let mut tags: Vec<String> = serde_json::from_str(&json).map_err(error)?;
            for tag in &mut tags {
                if tag.eq_ignore_ascii_case(&old) {
                    *tag = name.clone();
                }
            }
            tx.execute(
                "UPDATE todo_task SET tags=?2 WHERE id=?1",
                params![task_id, serde_json::to_string(&tags).map_err(error)?],
            )
            .map_err(error)?;
        }
        tx.commit().map_err(error)?;
        self.snapshot()
    }
    fn delete_tag(&mut self, id: &str) -> Result<TodoSnapshot, String> {
        let tx = self.connection.transaction().map_err(error)?;
        let name: String = tx
            .query_row("SELECT name FROM todo_tag WHERE id=?1", [id], |row| {
                row.get(0)
            })
            .optional()
            .map_err(error)?
            .ok_or("Todo tag not found")?;
        let mut stmt = tx.prepare("SELECT id,tags FROM todo_task WHERE EXISTS (SELECT 1 FROM todo_tag WHERE id=?1 AND todo_tag.project_id IS todo_task.project_id)").map_err(error)?;
        let rows = stmt
            .query_map([id], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(error)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(error)?;
        drop(stmt);
        for (task_id, json) in rows {
            let mut tags: Vec<String> = serde_json::from_str(&json).map_err(error)?;
            tags.retain(|tag| !tag.eq_ignore_ascii_case(&name));
            tx.execute(
                "UPDATE todo_task SET tags=?2 WHERE id=?1",
                params![task_id, serde_json::to_string(&tags).map_err(error)?],
            )
            .map_err(error)?;
        }
        tx.execute("DELETE FROM todo_tag WHERE id=?1", [id])
            .map_err(error)?;
        tx.commit().map_err(error)?;
        self.snapshot()
    }
    fn set_dependencies(
        &mut self,
        id: &str,
        prerequisites: Vec<String>,
        scope: &str,
    ) -> Result<TodoSnapshot, String> {
        let tx = self.connection.transaction().map_err(error)?;
        apply_dependencies_tx(&tx, id, &prerequisites)?;
        if scope == "future" {
            apply_future_dependencies_tx(&tx, id, &prerequisites, true)?;
        } else if scope != "one" {
            return Err("Invalid dependency scope".into());
        }
        tx.commit().map_err(error)?;
        self.snapshot()
    }
    fn move_todo(
        &mut self,
        id: &str,
        project_id: Option<String>,
        connected: bool,
    ) -> Result<TodoSnapshot, String> {
        let tx = self.connection.transaction().map_err(error)?;
        check_project(&tx, project_id.as_deref())?;
        let exists: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM todo_task WHERE id=?1)",
                [id],
                |row| row.get(0),
            )
            .map_err(error)?;
        if !exists {
            return Err("Todo not found".into());
        }
        let ids: Vec<String> = if connected {
            tx.prepare("WITH RECURSIVE connected(id) AS (
                SELECT ?1 UNION SELECT d.prerequisite_id FROM todo_dependency d JOIN connected c ON d.dependent_id=c.id
                UNION SELECT d.dependent_id FROM todo_dependency d JOIN connected c ON d.prerequisite_id=c.id)
                SELECT id FROM connected").map_err(error)?.query_map([id], |row| row.get(0)).map_err(error)?
                .collect::<rusqlite::Result<Vec<_>>>().map_err(error)?
        } else {
            vec![id.into()]
        };
        for task_id in &ids {
            let json: String = tx
                .query_row("SELECT tags FROM todo_task WHERE id=?1", [task_id], |row| {
                    row.get(0)
                })
                .map_err(error)?;
            let tags: Vec<String> = serde_json::from_str(&json).map_err(error)?;
            for tag in tags {
                tx.execute(
                    "INSERT OR IGNORE INTO todo_tag VALUES (?1,?2,?3)",
                    params![Uuid::new_v4().to_string(), project_id, tag],
                )
                .map_err(error)?;
            }
            tx.execute(
                "UPDATE todo_task SET project_id=?2 WHERE id=?1",
                params![task_id, project_id],
            )
            .map_err(error)?;
        }
        if !connected {
            tx.execute("DELETE FROM todo_dependency WHERE (prerequisite_id=?1 OR dependent_id=?1)
                AND NOT EXISTS (SELECT 1 FROM todo_task a JOIN todo_task b ON a.id=todo_dependency.prerequisite_id
                    AND b.id=todo_dependency.dependent_id WHERE a.project_id IS b.project_id)", [id]).map_err(error)?;
        }
        tx.commit().map_err(error)?;
        self.snapshot()
    }
    fn reorder(
        &mut self,
        project_id: Option<String>,
        ids: Vec<String>,
    ) -> Result<TodoSnapshot, String> {
        let tx = self.connection.transaction().map_err(error)?;
        check_project(&tx, project_id.as_deref())?;
        let active: Vec<String> = tx
            .prepare("SELECT id FROM todo_task WHERE project_id IS ?1 AND completed_at_ms IS NULL")
            .map_err(error)?
            .query_map(params![project_id], |row| row.get(0))
            .map_err(error)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(error)?;
        if active.len() != ids.len()
            || active.iter().collect::<HashSet<_>>() != ids.iter().collect::<HashSet<_>>()
        {
            return Err("Manual order must include each active task once".into());
        }
        for (index, id) in ids.iter().enumerate() {
            tx.execute(
                "UPDATE todo_task SET manual_order=?2 WHERE id=?1",
                params![id, index as i64],
            )
            .map_err(error)?;
        }
        tx.commit().map_err(error)?;
        self.snapshot()
    }
    pub(crate) fn delete_task_with_rewire(&mut self, id: &str) -> Result<TodoSnapshot, String> {
        let tx = self.connection.transaction().map_err(error)?;
        if !tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM todo_task WHERE id=?1)",
                [id],
                |row| row.get::<_, bool>(0),
            )
            .map_err(error)?
        {
            return Err("Todo was not found".into());
        }
        delete_with_rewire(&tx, id)?;
        tx.commit().map_err(error)?;
        self.snapshot()
    }
}

fn publish(
    app: &tauri::AppHandle,
    result: Result<TodoSnapshot, String>,
) -> Result<TodoSnapshot, String> {
    let snapshot = result?;
    let _ = app.emit("todos-changed", &snapshot);
    Ok(snapshot)
}
#[tauri::command]
pub(crate) fn get_todo_snapshot(
    state: tauri::State<'_, Arc<ClockState>>,
) -> Result<TodoSnapshot, String> {
    state.todo_db.lock().unwrap().snapshot()
}
#[tauri::command]
pub(crate) fn create_todo_project(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    name: String,
    color: String,
) -> Result<TodoSnapshot, String> {
    publish(
        &app,
        state.todo_db.lock().unwrap().create_project(name, color),
    )
}
#[tauri::command]
pub(crate) fn update_todo_project(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
    name: String,
    color: String,
) -> Result<TodoSnapshot, String> {
    publish(
        &app,
        state
            .todo_db
            .lock()
            .unwrap()
            .update_project(&id, name, color),
    )
}
#[tauri::command]
pub(crate) fn delete_todo_project(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
    delete_completed: bool,
) -> Result<TodoSnapshot, String> {
    let mut db = state.todo_db.lock().unwrap();
    let removed = db
        .connection
        .prepare("SELECT id FROM todo_task WHERE project_id=?1 AND completed_at_ms IS NULL")
        .map_err(error)?
        .query_map([&id], |row| row.get::<_, String>(0))
        .map_err(error)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(error)?;
    let snapshot = db.delete_project(&id, delete_completed)?;
    drop(db);
    let _ = app.emit("todos-changed", &snapshot);
    for task_id in removed {
        crate::notifications::cancel_todo_overdue(&app, state.inner(), &task_id, false)?;
    }
    Ok(snapshot)
}
#[tauri::command]
pub(crate) fn create_todo_tag(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    project_id: Option<String>,
    name: String,
) -> Result<TodoSnapshot, String> {
    publish(
        &app,
        state.todo_db.lock().unwrap().create_tag(project_id, name),
    )
}
#[tauri::command]
pub(crate) fn rename_todo_tag(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
    name: String,
) -> Result<TodoSnapshot, String> {
    publish(&app, state.todo_db.lock().unwrap().rename_tag(&id, name))
}
#[tauri::command]
pub(crate) fn delete_todo_tag(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
) -> Result<TodoSnapshot, String> {
    publish(&app, state.todo_db.lock().unwrap().delete_tag(&id))
}
#[tauri::command]
pub(crate) fn set_todo_dependencies(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
    prerequisites: Vec<String>,
    scope: Option<String>,
) -> Result<TodoSnapshot, String> {
    publish(
        &app,
        state.todo_db.lock().unwrap().set_dependencies(
            &id,
            prerequisites,
            scope.as_deref().unwrap_or("one"),
        ),
    )
}
#[tauri::command]
pub(crate) fn move_todo_to_project(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
    project_id: Option<String>,
    connected: bool,
) -> Result<TodoSnapshot, String> {
    publish(
        &app,
        state
            .todo_db
            .lock()
            .unwrap()
            .move_todo(&id, project_id, connected),
    )
}
#[tauri::command]
pub(crate) fn reorder_todos(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    project_id: Option<String>,
    ids: Vec<String>,
) -> Result<TodoSnapshot, String> {
    publish(&app, state.todo_db.lock().unwrap().reorder(project_id, ids))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn db() -> (TodoDatabase, std::path::PathBuf) {
        let path =
            std::env::temp_dir().join(format!("topclock-todo-management-{}.db", Uuid::new_v4()));
        (TodoDatabase::open(&path).unwrap(), path)
    }
    fn insert(db: &TodoDatabase, id: &str, project: Option<&str>) {
        db.connection.execute("INSERT INTO todo_task
            (id,series_id,name,description,due_date,repeat_kind,repeat_days,completed_at_ms,created_at_ms,project_id)
            VALUES (?1,?1,?1,'',NULL,'none','[]',NULL,1,?2)",params![id,project]).unwrap();
    }
    #[test]
    fn deleting_middle_task_reconnects_every_parent_to_every_child() {
        let (mut db, path) = db();
        for id in ["a", "b", "middle", "c", "d"] {
            insert(&db, id, None);
        }
        for parent in ["a", "b"] {
            db.connection
                .execute("INSERT INTO todo_dependency VALUES (?1,'middle')", [parent])
                .unwrap();
        }
        for child in ["c", "d"] {
            db.connection
                .execute("INSERT INTO todo_dependency VALUES ('middle',?1)", [child])
                .unwrap();
        }
        let snapshot = db.delete_task_with_rewire("middle").unwrap();
        assert_eq!(snapshot.dependencies.len(), 4);
        assert!(snapshot
            .dependencies
            .iter()
            .any(|edge| edge.prerequisite_id == "a" && edge.dependent_id == "d"));
        drop(db);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn dependency_rejects_cycle_and_single_move_unlinks_cross_project_edge() {
        let (mut db, path) = db();
        let project = db
            .create_project("Work".into(), "#123456".into())
            .unwrap()
            .projects[0]
            .id
            .clone();
        insert(&db, "a", None);
        insert(&db, "b", None);
        db.set_dependencies("b", vec!["a".into()], "one").unwrap();
        assert!(db.set_dependencies("a", vec!["b".into()], "one").is_err());
        let snapshot = db.move_todo("a", Some(project), false).unwrap();
        assert!(snapshot.dependencies.is_empty());
        drop(db);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn deleting_project_stops_series_and_moves_completed_history_to_default() {
        let (mut db, path) = db();
        let project = db
            .create_project("Work".into(), "#123456".into())
            .unwrap()
            .projects[0]
            .id
            .clone();
        insert(&db, "active", Some(&project));
        insert(&db, "done", Some(&project));
        db.connection
            .execute(
                "UPDATE todo_task SET completed_at_ms=1,status='completed' WHERE id='done'",
                [],
            )
            .unwrap();
        db.connection.execute("INSERT INTO todo_series
            (id,last_generated,start_date,name,description,project_id,priority,tags,notify_overdue,repeat_kind,repeat_days,anchor_day)
            VALUES ('series','2026-01-01','2026-01-01','Series','',?1,'medium','[]',0,'daily','[]',1)",[&project]).unwrap();
        db.delete_project(&project, false).unwrap();
        let remaining: (i64, Option<String>) = db
            .connection
            .query_row(
                "SELECT count(*),max(project_id) FROM todo_task",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(remaining, (1, None));
        let active: i64 = db
            .connection
            .query_row(
                "SELECT active FROM todo_series WHERE id='series'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(active, 0);
        drop(db);
        std::fs::remove_file(path).unwrap();
    }
}
