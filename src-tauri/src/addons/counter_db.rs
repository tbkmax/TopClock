//! Local Counter state and transition history. All mutations use one SQLite transaction.
use super::counter::CounterSession;
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use std::path::Path;
use uuid::Uuid;

pub(crate) struct CounterDatabase {
    connection: Connection,
    active_tick_ms: Option<u64>,
}

pub(crate) struct StagedAction {
    pub(crate) active_run_id: Option<i64>,
    pub(crate) applied: bool,
}

pub(crate) const DEFAULT_COUNTER_ID: &str = "default";

#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct CounterProfileSnapshot {
    pub(crate) id: String,
    pub(crate) ordinal: i64,
    pub(crate) name: Option<String>,
    #[serde(flatten)]
    pub(crate) session: CounterSession,
}

#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct CounterCollection {
    pub(crate) selected_id: String,
    pub(crate) profiles: Vec<CounterProfileSnapshot>,
}

#[derive(Debug, serde::Serialize)]
pub(crate) struct CounterChartSnapshot {
    pub(crate) selected_id: String,
    pub(crate) revision: i64,
    pub(crate) earliest_at_utc_ms: Option<i64>,
    pub(crate) opening_balance_ms: i64,
    pub(crate) runs: Vec<CounterRun>,
}

#[derive(Clone)]
struct StoredState {
    id: String,
    ordinal: i64,
    name: Option<String>,
    value_ms: i64,
    running: bool,
    direction: i8,
    active_run_id: Option<i64>,
    revision: i64,
    reset_epoch: i64,
}

fn map_state(row: &rusqlite::Row<'_>) -> rusqlite::Result<StoredState> {
    Ok(StoredState {
        id: row.get(0)?,
        ordinal: row.get(1)?,
        name: row.get(2)?,
        value_ms: row.get(3)?,
        running: row.get::<_, i64>(4)? != 0,
        direction: row.get(5)?,
        active_run_id: row.get(6)?,
        revision: row.get(7)?,
        reset_epoch: row.get(8)?,
    })
}

fn database_error(error: impl std::fmt::Display) -> String {
    format!("Counter database: {error}")
}

pub(super) fn validate_action(action: &str, confirmed_reset: bool) -> Result<(), String> {
    match action {
        "start_positive" | "start_negative" | "stop" | "recover" => Ok(()),
        "reset" if confirmed_reset => Ok(()),
        "reset" => Err("Counter reset requires confirmation".into()),
        _ => Err("Unknown Counter action".into()),
    }
}

fn selected_id(connection: &Connection) -> Result<String, String> {
    connection
        .query_row(
            "SELECT selected_id FROM counter_meta WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .map_err(database_error)
}

fn next_profile_ordinal(connection: &Connection) -> Result<i64, String> {
    let highest: i64 = connection
        .query_row(
            "SELECT COALESCE(MAX(ordinal), 0) FROM counter_profile_state",
            [],
            |row| row.get(0),
        )
        .map_err(database_error)?;
    highest
        .checked_add(1)
        .ok_or("Counter number limit reached".into())
}

fn load_state(connection: &Connection, id: &str) -> Result<StoredState, String> {
    if id == DEFAULT_COUNTER_ID {
        connection
            .query_row(
                "SELECT 'default', 0, m.default_name, s.value_ms, s.running, s.direction,
                    s.active_run_id, s.revision, s.reset_epoch
             FROM counter_state s CROSS JOIN counter_meta m WHERE s.id = 1 AND m.id = 1",
                [],
                map_state,
            )
            .map_err(database_error)
    } else {
        connection
            .query_row(
                "SELECT id, ordinal, name, value_ms, running, direction,
                    active_run_id, revision, reset_epoch
             FROM counter_profile_state WHERE id = ?1",
                [id],
                map_state,
            )
            .map_err(database_error)
    }
}

fn stored_state(tx: &Transaction<'_>) -> Result<StoredState, String> {
    load_state(tx, &selected_id(tx)?)
}

impl CounterDatabase {
    pub(crate) fn open(
        path: &Path,
        legacy: &CounterSession,
        counter_disabled: bool,
    ) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(database_error)?;
        }
        let mut connection = Connection::open(path).map_err(database_error)?;
        connection
            .execute_batch("PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;")
            .map_err(database_error)?;
        let version: i64 = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .map_err(database_error)?;
        if version > 2 {
            return Err(format!(
                "Counter database schema {version} is newer than this build"
            ));
        }
        if version == 0 {
            let tx = connection.transaction().map_err(database_error)?;
            tx.execute_batch(
                "CREATE TABLE counter_state (
                    id INTEGER PRIMARY KEY CHECK (id = 1),
                    value_ms INTEGER NOT NULL,
                    running INTEGER NOT NULL CHECK (running IN (0, 1)),
                    direction INTEGER NOT NULL CHECK (direction BETWEEN -1 AND 1),
                    active_run_id INTEGER,
                    revision INTEGER NOT NULL,
                    reset_epoch INTEGER NOT NULL,
                    imported_legacy INTEGER NOT NULL CHECK (imported_legacy = 1),
                    last_reset_action_id TEXT,
                    CHECK ((running = 1) = (active_run_id IS NOT NULL))
                );
                CREATE TABLE counter_run (
                    id INTEGER PRIMARY KEY,
                    direction INTEGER NOT NULL CHECK (direction IN (-1, 1)),
                    started_at_utc_ms INTEGER NOT NULL,
                    ended_at_utc_ms INTEGER,
                    measured_duration_ms INTEGER CHECK (measured_duration_ms >= 0),
                    close_reason TEXT,
                    reset_epoch INTEGER NOT NULL,
                    CHECK ((ended_at_utc_ms IS NULL) = (measured_duration_ms IS NULL))
                );
                CREATE UNIQUE INDEX counter_one_open_run
                    ON counter_run ((1)) WHERE ended_at_utc_ms IS NULL;
                CREATE INDEX counter_runs_by_start
                    ON counter_run (started_at_utc_ms);
                CREATE INDEX counter_runs_by_epoch
                    ON counter_run (reset_epoch, started_at_utc_ms);
                CREATE TABLE counter_event (
                    event_id TEXT PRIMARY KEY,
                    sequence INTEGER NOT NULL UNIQUE,
                    action TEXT NOT NULL,
                    captured_at_utc_ms INTEGER NOT NULL,
                    resulting_revision INTEGER NOT NULL,
                    run_id INTEGER,
                    resulting_balance_ms INTEGER NOT NULL,
                    origin TEXT NOT NULL DEFAULT 'local',
                    FOREIGN KEY (run_id) REFERENCES counter_run(id)
                );
                PRAGMA user_version = 2;",
            )
            .map_err(database_error)?;
            tx.execute(
                "INSERT INTO counter_state
                 (id, value_ms, running, direction, active_run_id, revision, reset_epoch, imported_legacy)
                 VALUES (1, ?1, 0, ?2, NULL, 0, 0, 1)",
                params![legacy.value_ms, legacy.direction],
            )
            .map_err(database_error)?;
            tx.commit().map_err(database_error)?;
        } else if version == 1 {
            let tx = connection.transaction().map_err(database_error)?;
            tx.execute_batch(
                "ALTER TABLE counter_state ADD COLUMN last_reset_action_id TEXT;
                 PRAGMA user_version = 2;",
            )
            .map_err(database_error)?;
            tx.commit().map_err(database_error)?;
        }
        // The v2 tables remain the canonical Default balance. Older builds
        // ignore these additional tables and keep reading/writing Default.
        let tx = connection.transaction().map_err(database_error)?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS counter_profile_state (
                id TEXT PRIMARY KEY,
                ordinal INTEGER NOT NULL UNIQUE CHECK (ordinal > 0),
                name TEXT,
                value_ms INTEGER NOT NULL,
                running INTEGER NOT NULL CHECK (running IN (0, 1)),
                direction INTEGER NOT NULL CHECK (direction BETWEEN -1 AND 1),
                active_run_id INTEGER,
                revision INTEGER NOT NULL,
                reset_epoch INTEGER NOT NULL,
                last_reset_action_id TEXT,
                CHECK ((running = 1) = (active_run_id IS NOT NULL))
             );
             CREATE TABLE IF NOT EXISTS counter_profile_run (
                id INTEGER PRIMARY KEY,
                counter_id TEXT NOT NULL REFERENCES counter_profile_state(id) ON DELETE CASCADE,
                direction INTEGER NOT NULL CHECK (direction IN (-1, 1)),
                started_at_utc_ms INTEGER NOT NULL,
                ended_at_utc_ms INTEGER,
                measured_duration_ms INTEGER CHECK (measured_duration_ms >= 0),
                close_reason TEXT,
                reset_epoch INTEGER NOT NULL,
                CHECK ((ended_at_utc_ms IS NULL) = (measured_duration_ms IS NULL))
             );
             CREATE UNIQUE INDEX IF NOT EXISTS counter_profile_one_open_run
                ON counter_profile_run ((1)) WHERE ended_at_utc_ms IS NULL;
             CREATE INDEX IF NOT EXISTS counter_profile_runs_by_start
                ON counter_profile_run (counter_id, started_at_utc_ms);
             CREATE TABLE IF NOT EXISTS counter_profile_event (
                event_id TEXT PRIMARY KEY,
                sequence INTEGER NOT NULL UNIQUE,
                counter_id TEXT NOT NULL REFERENCES counter_profile_state(id) ON DELETE CASCADE,
                action TEXT NOT NULL,
                captured_at_utc_ms INTEGER NOT NULL,
                resulting_revision INTEGER NOT NULL,
                run_id INTEGER REFERENCES counter_profile_run(id),
                resulting_balance_ms INTEGER NOT NULL,
                origin TEXT NOT NULL DEFAULT 'local'
             );
             CREATE TABLE IF NOT EXISTS counter_meta (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                selected_id TEXT NOT NULL,
                next_ordinal INTEGER NOT NULL CHECK (next_ordinal >= 1),
                default_name TEXT
             );
             INSERT OR IGNORE INTO counter_meta VALUES (1, 'default', 1, NULL);",
        )
        .map_err(database_error)?;
        tx.commit().map_err(database_error)?;
        let mut database = Self {
            connection,
            active_tick_ms: None,
        };
        let selected = selected_id(&database.connection)?;
        let running = database
            .collection(epoch_ms(), tick_ms())?
            .profiles
            .into_iter()
            .filter(|profile| profile.session.running)
            .map(|profile| profile.id)
            .collect::<Vec<_>>();
        if !running.is_empty() {
            let reason = if counter_disabled {
                "disabled_recovery"
            } else {
                "unclean_restart"
            };
            let tx = database.transaction()?;
            for id in running {
                tx.execute(
                    "UPDATE counter_meta SET selected_id = ?1 WHERE id = 1",
                    [&id],
                )
                .map_err(database_error)?;
                Self::stage(
                    &tx,
                    "recover",
                    epoch_ms(),
                    0,
                    true,
                    Some(reason),
                    &Uuid::new_v4().to_string(),
                )?;
            }
            tx.execute(
                "UPDATE counter_meta SET selected_id = ?1 WHERE id = 1",
                [&selected],
            )
            .map_err(database_error)?;
            tx.commit().map_err(database_error)?;
        }
        Ok(database)
    }

    fn read_state(&self) -> Result<StoredState, String> {
        load_state(&self.connection, &selected_id(&self.connection)?)
    }

    fn session_for(
        &self,
        state: &StoredState,
        now_epoch_ms: u64,
        now_tick_ms: u64,
    ) -> CounterSession {
        let elapsed = if state.running {
            now_tick_ms.saturating_sub(self.active_tick_ms.unwrap_or(now_tick_ms))
        } else {
            0
        };
        let delta = i64::try_from(elapsed).unwrap_or(i64::MAX);
        CounterSession {
            value_ms: state
                .value_ms
                .saturating_add(delta.saturating_mul(i64::from(state.direction))),
            running: state.running,
            direction: state.direction,
            started_at_ms: state.running.then_some(now_epoch_ms),
        }
    }

    pub(crate) fn snapshot(
        &self,
        now_epoch_ms: u64,
        now_tick_ms: u64,
    ) -> Result<CounterSession, String> {
        let state = self.read_state()?;
        Ok(self.session_for(&state, now_epoch_ms, now_tick_ms))
    }

    pub(crate) fn collection(
        &self,
        now_epoch_ms: u64,
        now_tick_ms: u64,
    ) -> Result<CounterCollection, String> {
        let selected_id = selected_id(&self.connection)?;
        let default = load_state(&self.connection, DEFAULT_COUNTER_ID)?;
        let mut query = self
            .connection
            .prepare(
                "SELECT id, ordinal, name, value_ms, running, direction,
                    active_run_id, revision, reset_epoch
             FROM counter_profile_state ORDER BY ordinal",
            )
            .map_err(database_error)?;
        let mut states = query
            .query_map([], map_state)
            .map_err(database_error)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(database_error)?;
        states.insert(0, default);
        let profiles = states
            .into_iter()
            .map(|state| CounterProfileSnapshot {
                id: state.id.clone(),
                ordinal: state.ordinal,
                name: state.name.clone(),
                session: self.session_for(&state, now_epoch_ms, now_tick_ms),
            })
            .collect();
        Ok(CounterCollection {
            selected_id,
            profiles,
        })
    }

    pub(crate) fn transaction(&mut self) -> Result<Transaction<'_>, String> {
        self.connection.transaction().map_err(database_error)
    }

    pub(crate) fn stage(
        tx: &Transaction<'_>,
        action: &str,
        now_epoch_ms: u64,
        elapsed_ms: u64,
        confirmed_reset: bool,
        recovery_reason: Option<&str>,
        action_id: &str,
    ) -> Result<StagedAction, String> {
        validate_action(action, confirmed_reset)?;
        Uuid::parse_str(action_id).map_err(|_| "Invalid Counter action ID".to_string())?;
        let mut state = stored_state(tx)?;
        let reset_owner: Option<String> = tx
            .query_row(
                "SELECT 'default' FROM counter_state WHERE id = 1 AND last_reset_action_id = ?1
                 UNION ALL SELECT id FROM counter_profile_state WHERE last_reset_action_id = ?1",
                [action_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(database_error)?;
        if let Some(owner) = reset_owner {
            if action != "reset" || owner != state.id {
                return Err("Counter action ID was already used for Reset".into());
            }
            return Ok(StagedAction {
                active_run_id: None,
                applied: false,
            });
        }
        let existing_action: Option<(String, String)> = tx
            .query_row(
                "SELECT action, 'default' FROM counter_event WHERE event_id = ?1
                 UNION ALL SELECT action, counter_id FROM counter_profile_event WHERE event_id = ?1",
                [action_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(database_error)?;
        if let Some((existing_action, owner)) = existing_action {
            if existing_action != action || owner != state.id {
                return Err("Counter action ID was already used for another action".into());
            }
            return Ok(StagedAction {
                active_run_id: state.active_run_id,
                applied: false,
            });
        }
        if action == "reset" {
            // Reset only this profile; another balance and its history survive.
            if state.id == DEFAULT_COUNTER_ID {
                tx.execute("DELETE FROM counter_event", [])
                    .map_err(database_error)?;
                tx.execute("DELETE FROM counter_run", [])
                    .map_err(database_error)?;
                tx.execute(
                    "UPDATE counter_state SET value_ms = 0, running = 0, direction = 0,
                     active_run_id = NULL, revision = revision + 1,
                     reset_epoch = reset_epoch + 1, last_reset_action_id = ?1 WHERE id = 1",
                    [action_id],
                )
                .map_err(database_error)?;
            } else {
                tx.execute(
                    "DELETE FROM counter_profile_event WHERE counter_id = ?1",
                    [&state.id],
                )
                .map_err(database_error)?;
                tx.execute(
                    "DELETE FROM counter_profile_run WHERE counter_id = ?1",
                    [&state.id],
                )
                .map_err(database_error)?;
                tx.execute(
                    "UPDATE counter_profile_state SET value_ms = 0, running = 0, direction = 0,
                     active_run_id = NULL, revision = revision + 1,
                     reset_epoch = reset_epoch + 1, last_reset_action_id = ?1 WHERE id = ?2",
                    params![action_id, state.id],
                )
                .map_err(database_error)?;
            }
            return Ok(StagedAction {
                active_run_id: None,
                applied: true,
            });
        }
        let now = i64::try_from(now_epoch_ms).unwrap_or(i64::MAX);
        let mut event_run_id = state.active_run_id;
        if state.running {
            let duration = i64::try_from(elapsed_ms).unwrap_or(i64::MAX);
            let reason = recovery_reason.unwrap_or(action);
            if state.id == DEFAULT_COUNTER_ID {
                tx.execute(
                    "UPDATE counter_run SET ended_at_utc_ms = ?1,
                     measured_duration_ms = ?2, close_reason = ?3
                     WHERE id = ?4 AND ended_at_utc_ms IS NULL",
                    params![now, duration, reason, state.active_run_id],
                )
                .map_err(database_error)?;
            } else {
                tx.execute(
                    "UPDATE counter_profile_run SET ended_at_utc_ms = ?1,
                     measured_duration_ms = ?2, close_reason = ?3
                     WHERE id = ?4 AND counter_id = ?5 AND ended_at_utc_ms IS NULL",
                    params![now, duration, reason, state.active_run_id, state.id],
                )
                .map_err(database_error)?;
            }
            if action != "recover" {
                state.value_ms = state
                    .value_ms
                    .saturating_add(duration.saturating_mul(i64::from(state.direction)));
            }
            state.running = false;
            state.active_run_id = None;
        }
        match action {
            "start_positive" | "start_negative" => {
                let another_running: bool = tx
                    .query_row(
                        "SELECT EXISTS(
                        SELECT 1 FROM counter_state WHERE id = 1 AND running = 1 AND ?1 != 'default'
                        UNION ALL SELECT 1 FROM counter_profile_state WHERE running = 1 AND id != ?1
                    )",
                        [&state.id],
                        |row| row.get(0),
                    )
                    .map_err(database_error)?;
                if another_running {
                    return Err("Another Counter balance is running".into());
                }
                state.direction = if action == "start_positive" { 1 } else { -1 };
                if state.id == DEFAULT_COUNTER_ID {
                    tx.execute(
                        "INSERT INTO counter_run (direction, started_at_utc_ms, reset_epoch)
                         VALUES (?1, ?2, ?3)",
                        params![state.direction, now, state.reset_epoch],
                    )
                    .map_err(database_error)?;
                } else {
                    tx.execute(
                        "INSERT INTO counter_profile_run (counter_id, direction, started_at_utc_ms, reset_epoch)
                         VALUES (?1, ?2, ?3, ?4)",
                        params![state.id, state.direction, now, state.reset_epoch],
                    ).map_err(database_error)?;
                }
                state.active_run_id = Some(tx.last_insert_rowid());
                event_run_id = state.active_run_id;
                state.running = true;
            }
            _ => {}
        }
        state.revision += 1;
        if state.id == DEFAULT_COUNTER_ID {
            tx.execute(
                "UPDATE counter_state SET value_ms = ?1, running = ?2, direction = ?3,
                 active_run_id = ?4, revision = ?5, reset_epoch = ?6 WHERE id = 1",
                params![
                    state.value_ms,
                    state.running as i64,
                    state.direction,
                    state.active_run_id,
                    state.revision,
                    state.reset_epoch
                ],
            )
            .map_err(database_error)?;
            tx.execute(
                "INSERT INTO counter_event
                 (event_id, sequence, action, captured_at_utc_ms,
                  resulting_revision, run_id, resulting_balance_ms)
                 VALUES (?1, (SELECT COALESCE(MAX(sequence), 0) + 1 FROM counter_event),
                         ?2, ?3, ?4, ?5, ?6)",
                params![
                    action_id,
                    action,
                    now,
                    state.revision,
                    event_run_id,
                    state.value_ms
                ],
            )
            .map_err(database_error)?;
        } else {
            tx.execute(
                "UPDATE counter_profile_state SET value_ms = ?1, running = ?2, direction = ?3,
                 active_run_id = ?4, revision = ?5, reset_epoch = ?6 WHERE id = ?7",
                params![
                    state.value_ms,
                    state.running as i64,
                    state.direction,
                    state.active_run_id,
                    state.revision,
                    state.reset_epoch,
                    state.id
                ],
            )
            .map_err(database_error)?;
            tx.execute(
                "INSERT INTO counter_profile_event
                 (event_id, sequence, counter_id, action, captured_at_utc_ms,
                  resulting_revision, run_id, resulting_balance_ms)
                 VALUES (?1, (SELECT COALESCE(MAX(sequence), 0) + 1 FROM counter_profile_event),
                         ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    action_id,
                    state.id,
                    action,
                    now,
                    state.revision,
                    event_run_id,
                    state.value_ms
                ],
            )
            .map_err(database_error)?;
        }
        Ok(StagedAction {
            active_run_id: state.active_run_id,
            applied: true,
        })
    }

    pub(crate) fn elapsed(&self, now_tick_ms: u64) -> u64 {
        now_tick_ms.saturating_sub(self.active_tick_ms.unwrap_or(now_tick_ms))
    }

    pub(crate) fn active_start_tick(&self) -> Option<u64> {
        self.active_tick_ms
    }

    /// Close at a monotonic cutoff. The transaction keeps the balance, run
    /// duration, and transition timestamp aligned even when handled later.
    pub(crate) fn stop_at(
        &mut self,
        now_epoch_ms: u64,
        now_tick_ms: u64,
        cutoff_tick_ms: u64,
        cutoff_epoch_ms: u64,
        reason: &str,
    ) -> Result<Option<CounterCollection>, String> {
        let state = self.read_state()?;
        if !state.running {
            return Ok(None);
        }
        let started_tick = self.active_tick_ms.unwrap_or(now_tick_ms);
        if cutoff_tick_ms < started_tick || (cutoff_tick_ms == started_tick && reason != "afk") {
            return Ok(None);
        }
        let cutoff_tick = cutoff_tick_ms.min(now_tick_ms);
        let elapsed = cutoff_tick - started_tick;
        let started_epoch: i64 = if state.id == DEFAULT_COUNTER_ID {
            self.connection.query_row("SELECT started_at_utc_ms FROM counter_run WHERE id=?1",
                [state.active_run_id], |row| row.get(0)).map_err(database_error)?
        } else {
            self.connection.query_row("SELECT started_at_utc_ms FROM counter_profile_run WHERE id=?1 AND counter_id=?2",
                params![state.active_run_id, state.id], |row| row.get(0)).map_err(database_error)?
        };
        let cutoff_epoch_ms = cutoff_epoch_ms.max(started_epoch.max(0) as u64);
        let tx = self.transaction()?;
        Self::stage(
            &tx,
            "stop",
            cutoff_epoch_ms,
            elapsed,
            true,
            Some(reason),
            &Uuid::new_v4().to_string(),
        )?;
        tx.commit().map_err(database_error)?;
        self.committed(None, now_tick_ms);
        Ok(Some(self.collection(now_epoch_ms, now_tick_ms)?))
    }

    pub(crate) fn committed(&mut self, active_run_id: Option<i64>, now_tick_ms: u64) {
        self.active_tick_ms = active_run_id.map(|_| now_tick_ms);
    }

    pub(crate) fn apply(
        &mut self,
        action: &str,
        now_epoch_ms: u64,
        now_tick_ms: u64,
        confirmed_reset: bool,
        recovery_reason: Option<&str>,
        action_id: Option<&str>,
    ) -> Result<CounterSession, String> {
        let elapsed = self.elapsed(now_tick_ms);
        let tx = self.transaction()?;
        let generated_id = Uuid::new_v4().to_string();
        let staged = Self::stage(
            &tx,
            action,
            now_epoch_ms,
            if recovery_reason.is_some() {
                0
            } else {
                elapsed
            },
            confirmed_reset,
            recovery_reason,
            action_id.unwrap_or(&generated_id),
        )?;
        tx.commit().map_err(database_error)?;
        if staged.applied {
            self.committed(staged.active_run_id, now_tick_ms);
        }
        self.snapshot(now_epoch_ms, now_tick_ms)
    }

    pub(crate) fn manage(
        &mut self,
        operation: &str,
        id: Option<&str>,
        name: Option<&str>,
        confirmed_delete: bool,
        now_epoch_ms: u64,
        now_tick_ms: u64,
    ) -> Result<CounterCollection, String> {
        let elapsed = self.elapsed(now_tick_ms);
        let tx = self.transaction()?;
        let selected = stored_state(&tx)?;
        let mut stop_active = false;
        match operation {
            "add" | "select" => {
                let target_id = if operation == "add" {
                    let ordinal = next_profile_ordinal(&tx)?;
                    let next = ordinal
                        .checked_add(1)
                        .ok_or("Counter number limit reached")?;
                    let new_id = Uuid::new_v4().to_string();
                    tx.execute(
                        "INSERT INTO counter_profile_state
                         (id, ordinal, name, value_ms, running, direction, active_run_id,
                          revision, reset_epoch, last_reset_action_id)
                         VALUES (?1, ?2, NULL, 0, 0, 0, NULL, 0, 0, NULL)",
                        params![new_id, ordinal],
                    )
                    .map_err(database_error)?;
                    tx.execute(
                        "UPDATE counter_meta SET next_ordinal = ?1 WHERE id = 1",
                        [next],
                    )
                    .map_err(database_error)?;
                    new_id
                } else {
                    let target = id.ok_or("Missing Counter ID")?;
                    let exists: bool = tx
                        .query_row(
                            "SELECT (?1 = 'default') OR EXISTS(
                                SELECT 1 FROM counter_profile_state WHERE id = ?1)",
                            [target],
                            |row| row.get(0),
                        )
                        .map_err(database_error)?;
                    if !exists {
                        return Err("Counter no longer exists".into());
                    }
                    target.to_owned()
                };
                if target_id != selected.id {
                    if selected.running {
                        Self::stage(
                            &tx,
                            "stop",
                            now_epoch_ms,
                            elapsed,
                            true,
                            Some("switch"),
                            &Uuid::new_v4().to_string(),
                        )?;
                        stop_active = true;
                    }
                    tx.execute(
                        "UPDATE counter_meta SET selected_id = ?1 WHERE id = 1",
                        [&target_id],
                    )
                    .map_err(database_error)?;
                }
            }
            "rename" => {
                let target = id.ok_or("Missing Counter ID")?;
                let trimmed = name.ok_or("Missing Counter name")?.trim();
                if trimmed.is_empty()
                    || trimmed.chars().count() > 40
                    || trimmed.chars().any(char::is_control)
                {
                    return Err("Counter name must contain 1–40 visible characters".into());
                }
                let updated = if target == DEFAULT_COUNTER_ID {
                    tx.execute(
                        "UPDATE counter_meta SET default_name = ?1 WHERE id = 1",
                        [trimmed],
                    )
                    .map_err(database_error)?
                } else {
                    tx.execute(
                        "UPDATE counter_profile_state SET name = ?1 WHERE id = ?2",
                        params![trimmed, target],
                    )
                    .map_err(database_error)?
                };
                if updated != 1 {
                    return Err("Counter no longer exists".into());
                }
            }
            "delete" => {
                if !confirmed_delete {
                    return Err("Counter deletion requires confirmation".into());
                }
                let target = id.ok_or("Missing Counter ID")?;
                if target == DEFAULT_COUNTER_ID {
                    return Err("Default Counter cannot be deleted".into());
                }
                if target == selected.id {
                    tx.execute(
                        "UPDATE counter_meta SET selected_id = ?1 WHERE id = 1",
                        [DEFAULT_COUNTER_ID],
                    )
                    .map_err(database_error)?;
                    stop_active = selected.running;
                }
                tx.execute(
                    "DELETE FROM counter_profile_event WHERE counter_id = ?1",
                    [target],
                )
                .map_err(database_error)?;
                tx.execute(
                    "DELETE FROM counter_profile_run WHERE counter_id = ?1",
                    [target],
                )
                .map_err(database_error)?;
                if tx
                    .execute(
                        "DELETE FROM counter_profile_state WHERE id = ?1 AND ordinal > 0",
                        [target],
                    )
                    .map_err(database_error)?
                    != 1
                {
                    return Err("Counter no longer exists".into());
                }
                tx.execute(
                    "UPDATE counter_meta SET next_ordinal = ?1 WHERE id = 1",
                    [next_profile_ordinal(&tx)?],
                )
                .map_err(database_error)?;
            }
            _ => return Err("Unknown Counter management operation".into()),
        }
        tx.commit().map_err(database_error)?;
        if stop_active {
            self.committed(None, now_tick_ms);
        }
        self.collection(now_epoch_ms, now_tick_ms)
    }

    pub(crate) fn history(&self, limit: u32) -> Result<Vec<CounterRun>, String> {
        let selected_id = self.read_state()?.id;
        let mut query = self
            .connection
            .prepare(
                "SELECT id, 'default' AS counter_id, direction, started_at_utc_ms, ended_at_utc_ms,
                    measured_duration_ms, close_reason, reset_epoch
             FROM counter_run WHERE ?1 = 'default'
             UNION ALL
             SELECT id, counter_id, direction, started_at_utc_ms, ended_at_utc_ms,
                    measured_duration_ms, close_reason, reset_epoch
             FROM counter_profile_run WHERE counter_id = ?1
             ORDER BY started_at_utc_ms DESC, id DESC LIMIT ?2",
            )
            .map_err(database_error)?;
        let rows = query
            .query_map(params![selected_id, limit.min(1000)], |row| {
                Ok(CounterRun {
                    id: row.get(0)?,
                    counter_id: row.get(1)?,
                    direction: row.get(2)?,
                    started_at_utc_ms: row.get(3)?,
                    ended_at_utc_ms: row.get(4)?,
                    measured_duration_ms: row.get(5)?,
                    close_reason: row.get(6)?,
                    reset_epoch: row.get(7)?,
                })
            })
            .map_err(database_error)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(database_error)
    }

    /// Read the selected balance's runs for a chart window. The opening value is
    /// reconstructed from the durable balance, so a range never needs to load
    /// older rows and the All range is not subject to the history-list limit.
    pub(crate) fn chart(&self, from_utc_ms: i64) -> Result<CounterChartSnapshot, String> {
        let state = self.read_state()?;
        let earliest_at_utc_ms = self
            .connection
            .query_row(
                "SELECT MIN(started_at_utc_ms) FROM (
                SELECT started_at_utc_ms FROM counter_run WHERE ?1 = 'default'
                UNION ALL
                SELECT started_at_utc_ms FROM counter_profile_run WHERE counter_id = ?1
             )",
                [&state.id],
                |row| row.get(0),
            )
            .map_err(database_error)?;
        let mut query = self
            .connection
            .prepare(
                "SELECT id, 'default', direction, started_at_utc_ms, ended_at_utc_ms,
                    measured_duration_ms, close_reason, reset_epoch
             FROM counter_run WHERE ?1 = 'default' AND
                 (ended_at_utc_ms IS NULL OR ended_at_utc_ms >= ?2)
             UNION ALL
             SELECT id, counter_id, direction, started_at_utc_ms, ended_at_utc_ms,
                    measured_duration_ms, close_reason, reset_epoch
             FROM counter_profile_run WHERE counter_id = ?1 AND
                 (ended_at_utc_ms IS NULL OR ended_at_utc_ms >= ?2)
             ORDER BY started_at_utc_ms, id",
            )
            .map_err(database_error)?;
        let runs = query
            .query_map(params![state.id, from_utc_ms], |row| {
                Ok(CounterRun {
                    id: row.get(0)?,
                    counter_id: row.get(1)?,
                    direction: row.get(2)?,
                    started_at_utc_ms: row.get(3)?,
                    ended_at_utc_ms: row.get(4)?,
                    measured_duration_ms: row.get(5)?,
                    close_reason: row.get(6)?,
                    reset_epoch: row.get(7)?,
                })
            })
            .map_err(database_error)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(database_error)?;
        let opening_balance_ms = runs.iter().rev().fold(state.value_ms, |balance, run| {
            balance.saturating_sub(
                run.measured_duration_ms
                    .unwrap_or(0)
                    .saturating_mul(i64::from(run.direction)),
            )
        });
        Ok(CounterChartSnapshot {
            selected_id: state.id,
            revision: state.revision,
            earliest_at_utc_ms,
            opening_balance_ms,
            runs,
        })
    }
}

#[derive(Debug, serde::Serialize)]
pub(crate) struct CounterRun {
    pub(crate) id: i64,
    pub(crate) counter_id: String,
    pub(crate) direction: i8,
    pub(crate) started_at_utc_ms: i64,
    pub(crate) ended_at_utc_ms: Option<i64>,
    pub(crate) measured_duration_ms: Option<i64>,
    pub(crate) close_reason: Option<String>,
    pub(crate) reset_epoch: i64,
}

pub(crate) fn epoch_ms() -> u64 {
    super::runtime::epoch_ms()
}

#[cfg(windows)]
pub(crate) fn tick_ms() -> u64 {
    // GetTickCount64 is monotonic across wall-clock corrections and includes
    // sleep/hibernation, matching the old Counter's elapsed-time behavior.
    unsafe extern "system" {
        fn GetTickCount64() -> u64;
    }
    unsafe { GetTickCount64() }
}

#[cfg(not(windows))]
pub(crate) fn tick_ms() -> u64 {
    use std::sync::OnceLock;
    use std::time::Instant;
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

#[cfg(test)]
#[path = "counter_db_tests.rs"]
mod tests;
