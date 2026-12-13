use super::*;
use std::path::PathBuf;

fn test_path() -> PathBuf {
    std::env::temp_dir().join(format!("topclock-counter-{}.db", Uuid::new_v4()))
}

#[test]
fn afk_stop_keeps_only_time_before_last_input_and_ignores_stale_events() {
    let path = test_path();
    let mut db = CounterDatabase::open(&path, &CounterSession::default(), false).unwrap();
    db.apply("start_positive", 1_000, 100, true, None, None).unwrap();
    let thirty_minutes = 30 * 60_000;
    let end_tick = 100 + 95 * 60_000;
    let stopped = db.stop_at(1_000 + 95 * 60_000, end_tick,
        100 + thirty_minutes, 1_000 + thirty_minutes, "afk")
        .unwrap().unwrap();
    assert_eq!(stopped.profiles[0].session.value_ms, thirty_minutes as i64);
    assert!(!stopped.profiles[0].session.running);
    let run = &db.history(1).unwrap()[0];
    assert_eq!(run.measured_duration_ms, Some(thirty_minutes as i64));
    assert_eq!(run.ended_at_utc_ms, Some((1_000 + thirty_minutes) as i64));
    assert_eq!(run.close_reason.as_deref(), Some("afk"));
    db.apply("start_negative", 1_000 + 96 * 60_000, end_tick + 60_000, true, None, None).unwrap();
    assert!(db.stop_at(1_000 + 97 * 60_000, end_tick + 120_000,
        end_tick, 1_000 + 95 * 60_000, "sleep").unwrap().is_none());
    assert!(db.snapshot(1_000 + 97 * 60_000, end_tick + 120_000).unwrap().running);
    let negative = db.stop_at(1_000 + 97 * 60_000, end_tick + 120_000,
        end_tick + 90_000, 1_000 + 96 * 60_000 + 30_000, "afk")
        .unwrap().unwrap();
    assert_eq!(negative.profiles[0].session.value_ms, thirty_minutes as i64 - 30_000);
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn afk_stop_targets_selected_named_balance() {
    let path = test_path();
    let mut db = CounterDatabase::open(&path, &CounterSession::default(), false).unwrap();
    let named_id = db
        .manage("add", None, None, false, 1_000, 100)
        .unwrap()
        .selected_id;
    db.apply("start_positive", 1_000, 100, true, None, None)
        .unwrap();
    let stopped = db
        .stop_at(91_000, 90_100, 30_100, 31_000, "afk")
        .unwrap()
        .unwrap();
    assert_eq!(stopped.selected_id, named_id);
    let named = stopped.profiles.iter().find(|profile| profile.id == named_id).unwrap();
    let default = stopped.profiles.iter().find(|profile| profile.id == DEFAULT_COUNTER_ID).unwrap();
    assert_eq!(named.session.value_ms, 30_000);
    assert!(!named.session.running);
    assert_eq!(default.session.value_ms, 0);
    let run = &db.history(1).unwrap()[0];
    assert_eq!(run.measured_duration_ms, Some(30_000));
    assert_eq!(run.ended_at_utc_ms, Some(31_000));
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn imports_legacy_balance_once_and_recovers_without_closed_process_time() {
    let path = test_path();
    let legacy = CounterSession {
        value_ms: -4_000,
        running: true,
        direction: -1,
        started_at_ms: Some(100),
    };
    let mut db = CounterDatabase::open(&path, &legacy, false).unwrap();
    assert_eq!(db.snapshot(1_000, 100).unwrap().value_ms, -4_000);
    assert!(!db.snapshot(1_000, 100).unwrap().running);
    db.apply("start_positive", 1_000, 100, true, None, None)
        .unwrap();
    drop(db);

    let reopened = CounterDatabase::open(
        &path,
        &CounterSession {
            value_ms: 99_999,
            ..CounterSession::default()
        },
        true,
    )
    .unwrap();
    let state = reopened.snapshot(1_000_000, 1_000_000).unwrap();
    assert_eq!(state.value_ms, -4_000);
    assert!(!state.running);
    let runs = reopened.history(10).unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].measured_duration_ms, Some(0));
    assert_eq!(runs[0].close_reason.as_deref(), Some("disabled_recovery"));
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn stores_signed_runs_then_reset_deletes_history() {
    let path = test_path();
    let mut db = CounterDatabase::open(&path, &CounterSession::default(), false).unwrap();
    db.apply("start_positive", 1_000, 100, true, None, None)
        .unwrap();
    assert_eq!(db.snapshot(3_000, 2_100).unwrap().value_ms, 2_000);
    db.apply("start_negative", 3_000, 2_100, true, None, None)
        .unwrap();
    assert_eq!(db.snapshot(6_000, 5_100).unwrap().value_ms, -1_000);
    db.apply("stop", 6_000, 5_100, true, None, None).unwrap();
    assert_eq!(db.snapshot(900_000, 900_000).unwrap().value_ms, -1_000);
    let runs = db.history(10).unwrap();
    assert_eq!(runs.len(), 2);
    assert_eq!(
        runs.iter()
            .map(|run| i64::from(run.direction) * run.measured_duration_ms.unwrap())
            .sum::<i64>(),
        -1_000
    );
    assert!(db.apply("reset", 7_000, 6_100, false, None, None).is_err());
    assert_eq!(db.history(10).unwrap().len(), 2);
    db.apply("reset", 7_000, 6_100, true, None, None).unwrap();
    assert_eq!(db.snapshot(8_000, 7_100).unwrap().value_ms, 0);
    assert!(db.history(10).unwrap().is_empty());
    let event_count: i64 = db
        .connection
        .query_row("SELECT COUNT(*) FROM counter_event", [], |row| row.get(0))
        .unwrap();
    assert_eq!(event_count, 0);
    assert_eq!(db.read_state().unwrap().reset_epoch, 1);
    db.connection.execute(
        "INSERT INTO counter_run (direction, started_at_utc_ms, reset_epoch) VALUES (1, 8_000, 1)", [],
    ).unwrap();
    assert!(db.connection.execute(
        "INSERT INTO counter_run (direction, started_at_utc_ms, reset_epoch) VALUES (1, 8_001, 1)", [],
    ).is_err());
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn chart_reads_all_runs_and_reconstructs_a_window_opening() {
    let path = test_path();
    let mut db = CounterDatabase::open(&path, &CounterSession::default(), false).unwrap();
    let tx = db.connection.transaction().unwrap();
    for i in 0..=1000_i64 {
        tx.execute(
            "INSERT INTO counter_run (direction, started_at_utc_ms, ended_at_utc_ms,
                measured_duration_ms, close_reason, reset_epoch)
             VALUES (1, ?1, ?2, 1000, 'stop', 0)",
            params![i * 2000, i * 2000 + 1000],
        )
        .unwrap();
    }
    tx.execute(
        "UPDATE counter_state SET value_ms = 1001000 WHERE id = 1",
        [],
    )
    .unwrap();
    tx.commit().unwrap();
    assert_eq!(db.history(1000).unwrap().len(), 1000);
    let all = db.chart(0).unwrap();
    assert_eq!(all.runs.len(), 1001);
    assert_eq!(all.opening_balance_ms, 0);
    assert_eq!(all.earliest_at_utc_ms, Some(0));
    let recent = db.chart(2_000_000).unwrap();
    assert_eq!(recent.runs.len(), 1);
    assert_eq!(recent.opening_balance_ms, 1_000_000);
    db.apply("start_negative", 2_100_000, 100, true, None, None)
        .unwrap();
    let active = db.chart(2_100_000).unwrap();
    assert_eq!(active.runs.len(), 1);
    assert_eq!(active.runs[0].ended_at_utc_ms, None);
    assert_eq!(active.opening_balance_ms, 1_001_000);
    db.apply("reset", 2_200_000, 100_100, true, None, None)
        .unwrap();
    assert!(db.chart(0).unwrap().runs.is_empty());
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn reset_deletes_open_run_and_retry_does_not_erase_new_work() {
    let path = test_path();
    let mut db = CounterDatabase::open(&path, &CounterSession::default(), false).unwrap();
    db.apply("start_positive", 1_000, 100, true, None, None)
        .unwrap();
    let reset_id = Uuid::new_v4().to_string();
    db.apply("reset", 3_000, 2_100, true, None, Some(&reset_id))
        .unwrap();
    assert!(!db.snapshot(3_000, 2_100).unwrap().running);
    assert!(db.history(10).unwrap().is_empty());
    db.apply("start_negative", 4_000, 3_100, true, None, None)
        .unwrap();
    db.apply("reset", 5_000, 4_100, true, None, Some(&reset_id))
        .unwrap();
    assert!(db.snapshot(5_000, 4_100).unwrap().running);
    assert_eq!(db.history(10).unwrap().len(), 1);
    drop(db);
    let reopened = CounterDatabase::open(&path, &CounterSession::default(), false).unwrap();
    assert_eq!(reopened.history(10).unwrap().len(), 1);
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn version_one_database_migrates_default_balance_and_history() {
    let path = test_path();
    let old = Connection::open(&path).unwrap();
    old.execute_batch("CREATE TABLE counter_state (
            id INTEGER PRIMARY KEY, value_ms INTEGER NOT NULL, running INTEGER NOT NULL,
            direction INTEGER NOT NULL, active_run_id INTEGER, revision INTEGER NOT NULL,
            reset_epoch INTEGER NOT NULL, imported_legacy INTEGER NOT NULL
        );
        CREATE TABLE counter_run (
            id INTEGER PRIMARY KEY, direction INTEGER NOT NULL, started_at_utc_ms INTEGER NOT NULL,
            ended_at_utc_ms INTEGER, measured_duration_ms INTEGER, close_reason TEXT,
            reset_epoch INTEGER NOT NULL
        );
        CREATE TABLE counter_event (
            event_id TEXT PRIMARY KEY, sequence INTEGER NOT NULL UNIQUE, action TEXT NOT NULL,
            captured_at_utc_ms INTEGER NOT NULL, resulting_revision INTEGER NOT NULL,
            run_id INTEGER, resulting_balance_ms INTEGER NOT NULL, origin TEXT NOT NULL DEFAULT 'local'
        );
        INSERT INTO counter_run VALUES (1, 1, 1000, NULL, NULL, NULL, 0);
        INSERT INTO counter_state VALUES (1, 1234, 1, 1, 1, 2, 0, 1);
        INSERT INTO counter_event VALUES ('legacy', 1, 'start_positive', 1000, 2, 1, 1234, 'local');
        PRAGMA user_version = 1;").unwrap();
    drop(old);
    let mut migrated = CounterDatabase::open(&path, &CounterSession::default(), false).unwrap();
    assert_eq!(migrated.snapshot(2_000, 100).unwrap().value_ms, 1234);
    assert_eq!(
        migrated.collection(2_000, 100).unwrap().profiles[0].id,
        DEFAULT_COUNTER_ID
    );
    assert_eq!(migrated.history(10).unwrap().len(), 1);
    migrated
        .apply("reset", 1_000, 100, true, None, None)
        .unwrap();
    let version: i64 = migrated
        .connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, 2);
    drop(migrated);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn version_two_database_keeps_default_history_when_adding_a_balance() {
    let path = test_path();
    let old = Connection::open(&path).unwrap();
    old.execute_batch("CREATE TABLE counter_state (
            id INTEGER PRIMARY KEY, value_ms INTEGER NOT NULL, running INTEGER NOT NULL,
            direction INTEGER NOT NULL, active_run_id INTEGER, revision INTEGER NOT NULL,
            reset_epoch INTEGER NOT NULL, imported_legacy INTEGER NOT NULL,
            last_reset_action_id TEXT
        );
        CREATE TABLE counter_run (
            id INTEGER PRIMARY KEY, direction INTEGER NOT NULL, started_at_utc_ms INTEGER NOT NULL,
            ended_at_utc_ms INTEGER, measured_duration_ms INTEGER, close_reason TEXT,
            reset_epoch INTEGER NOT NULL
        );
        CREATE TABLE counter_event (
            event_id TEXT PRIMARY KEY, sequence INTEGER NOT NULL UNIQUE, action TEXT NOT NULL,
            captured_at_utc_ms INTEGER NOT NULL, resulting_revision INTEGER NOT NULL,
            run_id INTEGER, resulting_balance_ms INTEGER NOT NULL, origin TEXT NOT NULL DEFAULT 'local'
        );
        INSERT INTO counter_state VALUES (1, -3600000, 0, -1, NULL, 4, 0, 1, NULL);
        INSERT INTO counter_run VALUES (1, -1, 1000, 3601000, 3600000, 'stop', 0);
        INSERT INTO counter_event VALUES ('old-event', 1, 'stop', 3601000, 4, 1, -3600000, 'local');
        PRAGMA user_version = 2;").unwrap();
    drop(old);
    let mut db = CounterDatabase::open(&path, &CounterSession::default(), false).unwrap();
    assert_eq!(db.snapshot(4_000_000, 100).unwrap().value_ms, -3_600_000);
    assert_eq!(db.history(10).unwrap()[0].counter_id, DEFAULT_COUNTER_ID);
    db.manage("add", None, None, false, 4_000_000, 100).unwrap();
    assert!(db.history(10).unwrap().is_empty());
    db.manage(
        "select",
        Some(DEFAULT_COUNTER_ID),
        None,
        false,
        4_000_000,
        100,
    )
    .unwrap();
    assert_eq!(db.history(10).unwrap().len(), 1);
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn duplicate_event_id_and_rolled_back_stop_do_not_change_state() {
    let path = test_path();
    let mut db = CounterDatabase::open(&path, &CounterSession::default(), false).unwrap();
    let tx = db.transaction().unwrap();
    let action_id = Uuid::new_v4().to_string();
    let active =
        CounterDatabase::stage(&tx, "start_positive", 1_000, 0, true, None, &action_id)
            .unwrap();
    assert!(active.active_run_id.is_some());
    assert!(
        !CounterDatabase::stage(&tx, "start_positive", 1_000, 0, true, None, &action_id)
            .unwrap()
            .applied
    );
    tx.commit().unwrap();
    db.committed(active.active_run_id, 100);
    assert_eq!(db.history(10).unwrap().len(), 1);
    assert!(db
        .apply("stop", 2_000, 1_100, true, None, Some(&action_id))
        .is_err());
    db.apply("start_positive", 2_000, 1_100, true, None, Some(&action_id))
        .unwrap();
    assert_eq!(db.snapshot(2_000, 1_100).unwrap().value_ms, 1_000);
    assert_eq!(db.history(10).unwrap().len(), 1);

    let tx = db.transaction().unwrap();
    CounterDatabase::stage(
        &tx,
        "stop",
        2_000,
        1_000,
        true,
        Some("disabled"),
        &Uuid::new_v4().to_string(),
    )
    .unwrap();
    drop(tx); // JSON save failed, so the SQLite stop must roll back.
    assert!(db.snapshot(2_000, 1_100).unwrap().running);
    assert_eq!(db.snapshot(2_000, 1_100).unwrap().value_ms, 1_000);
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn switching_stops_one_balance_and_reset_and_delete_target_only_one() {
    let path = test_path();
    let mut db = CounterDatabase::open(&path, &CounterSession::default(), false).unwrap();
    db.apply("start_positive", 1_000, 100, true, None, None)
        .unwrap();
    let added = db.manage("add", None, None, false, 3_000, 2_100).unwrap();
    let second = added.selected_id;
    assert_ne!(second, DEFAULT_COUNTER_ID);
    assert_eq!(added.profiles[0].session.value_ms, 2_000);
    assert!(!added.profiles[0].session.running);
    assert_eq!(db.history(10).unwrap().len(), 0);
    db.manage(
        "rename",
        Some(&second),
        Some("Project B"),
        false,
        3_000,
        2_100,
    )
    .unwrap();
    db.apply("start_negative", 3_000, 2_100, true, None, None)
        .unwrap();
    let selected = db
        .manage(
            "select",
            Some(DEFAULT_COUNTER_ID),
            None,
            false,
            4_000,
            3_100,
        )
        .unwrap();
    assert_eq!(selected.profiles[1].session.value_ms, -1_000);
    assert_eq!(selected.profiles[1].name.as_deref(), Some("Project B"));
    assert_eq!(db.history(10).unwrap().len(), 1);
    db.manage("select", Some(&second), None, false, 4_000, 3_100)
        .unwrap();
    db.apply("reset", 4_000, 3_100, true, None, None).unwrap();
    assert!(db.history(10).unwrap().is_empty());
    let after_reset = db.collection(4_000, 3_100).unwrap();
    assert_eq!(after_reset.profiles[0].session.value_ms, 2_000);
    assert!(db
        .manage("delete", Some(DEFAULT_COUNTER_ID), None, true, 4_000, 3_100)
        .is_err());
    assert!(db
        .manage("delete", Some(&second), None, false, 4_000, 3_100)
        .is_err());
    let remaining = db
        .manage("delete", Some(&second), None, true, 4_000, 3_100)
        .unwrap();
    assert_eq!(remaining.selected_id, DEFAULT_COUNTER_ID);
    assert_eq!(remaining.profiles.len(), 1);
    assert_eq!(db.history(10).unwrap().len(), 1);
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn old_version_can_use_default_without_erasing_added_balances_or_name() {
    let path = test_path();
    let mut db = CounterDatabase::open(&path, &CounterSession::default(), false).unwrap();
    let added_id = db
        .manage("add", None, None, false, 1_000, 100)
        .unwrap()
        .selected_id;
    db.apply("start_positive", 1_000, 100, true, None, None)
        .unwrap();
    db.apply("stop", 3_000, 2_100, true, None, None).unwrap();
    assert_eq!(db.history(10).unwrap().len(), 1);
    db.manage(
        "rename",
        Some(DEFAULT_COUNTER_ID),
        Some("Deep Work"),
        false,
        3_000,
        2_100,
    )
    .unwrap();
    drop(db);

    // These are the v2 build's table and column names. It ignores the
    // extra profile tables and operates only on its id=1 Default row.
    let old = Connection::open(&path).unwrap();
    let version: i64 = old
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, 2);
    old.execute_batch(
        "INSERT INTO counter_run
            (direction, started_at_utc_ms, reset_epoch) VALUES (1, 4000, 0);
        UPDATE counter_state SET running = 1, direction = 1,
            active_run_id = last_insert_rowid(), revision = revision + 1 WHERE id = 1;
        INSERT INTO counter_event
            (event_id, sequence, action, captured_at_utc_ms,
             resulting_revision, run_id, resulting_balance_ms)
            VALUES ('old-start', 1, 'start_positive', 4000, 1, 1, 0);
        UPDATE counter_run SET ended_at_utc_ms = 5000,
            measured_duration_ms = 1000, close_reason = 'stop' WHERE id = 1;
        UPDATE counter_state SET value_ms = 1000, running = 0,
            active_run_id = NULL, revision = revision + 1 WHERE id = 1;
        INSERT INTO counter_event
            (event_id, sequence, action, captured_at_utc_ms,
             resulting_revision, run_id, resulting_balance_ms)
            VALUES ('old-stop', 2, 'stop', 5000, 2, 1, 1000);",
    )
    .unwrap();
    let old_balance: i64 = old
        .query_row(
            "SELECT value_ms FROM counter_state WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(old_balance, 1_000);
    drop(old);

    let mut reopened = CounterDatabase::open(&path, &CounterSession::default(), false).unwrap();
    assert_eq!(
        reopened.collection(6_000, 100).unwrap().profiles[0]
            .name
            .as_deref(),
        Some("Deep Work")
    );
    assert_eq!(
        reopened.collection(6_000, 100).unwrap().selected_id,
        added_id
    );
    assert_eq!(reopened.history(10).unwrap().len(), 1);
    reopened
        .manage("select", Some(DEFAULT_COUNTER_ID), None, false, 6_000, 100)
        .unwrap();
    assert_eq!(reopened.snapshot(6_000, 100).unwrap().value_ms, 1_000);
    assert_eq!(reopened.history(10).unwrap().len(), 1);
    drop(reopened);

    let old = Connection::open(&path).unwrap();
    old.execute_batch(
        "DELETE FROM counter_event;
        DELETE FROM counter_run;
        UPDATE counter_state SET value_ms = 0, running = 0, direction = 0,
            active_run_id = NULL, revision = revision + 1, reset_epoch = reset_epoch + 1,
            last_reset_action_id = 'old-reset' WHERE id = 1;",
    )
    .unwrap();
    drop(old);
    let mut reopened = CounterDatabase::open(&path, &CounterSession::default(), false).unwrap();
    assert_eq!(
        reopened.collection(6_000, 100).unwrap().profiles[0]
            .name
            .as_deref(),
        Some("Deep Work")
    );
    assert!(reopened.history(10).unwrap().is_empty());
    reopened
        .manage("select", Some(&added_id), None, false, 6_000, 100)
        .unwrap();
    assert_eq!(reopened.snapshot(6_000, 100).unwrap().value_ms, 2_000);
    assert_eq!(reopened.history(10).unwrap().len(), 1);
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn new_balance_number_uses_highest_remaining_ordinal() {
    let path = test_path();
    let mut db = CounterDatabase::open(&path, &CounterSession::default(), false).unwrap();
    let mut ids = Vec::new();
    for ordinal in 1..=4 {
        let added = db.manage("add", None, None, false, 1_000, 100).unwrap();
        assert_eq!(added.profiles.last().unwrap().ordinal, ordinal);
        ids.push(added.selected_id);
    }
    db.manage("delete", Some(&ids[1]), None, true, 1_000, 100)
        .unwrap();
    let added = db.manage("add", None, None, false, 1_000, 100).unwrap();
    assert_eq!(added.profiles.len(), 5); // Default plus four user-created balances.
    assert_eq!(added.profiles.last().unwrap().ordinal, 5);
    assert_eq!(added.selected_id, added.profiles.last().unwrap().id);
    let fifth = added.selected_id;

    db.manage("delete", Some(&fifth), None, true, 1_000, 100)
        .unwrap();
    let reused_highest = db.manage("add", None, None, false, 1_000, 100).unwrap();
    assert_eq!(reused_highest.profiles.last().unwrap().ordinal, 5);
    assert_eq!(reused_highest.profiles[1].id, ids[0]);
    assert_eq!(reused_highest.profiles[2].ordinal, 3);

    for id in [
        ids[0].as_str(),
        ids[2].as_str(),
        ids[3].as_str(),
        reused_highest.selected_id.as_str(),
    ] {
        db.manage("delete", Some(id), None, true, 1_000, 100)
            .unwrap();
    }
    assert_eq!(db.collection(1_000, 100).unwrap().profiles.len(), 1);
    // Databases written by older builds may still have a high cached number.
    db.connection
        .execute("UPDATE counter_meta SET next_ordinal = 99 WHERE id = 1", [])
        .unwrap();
    let restarted = db.manage("add", None, None, false, 1_000, 100).unwrap();
    assert_eq!(restarted.profiles.last().unwrap().ordinal, 1);
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn reopening_recovers_abandoned_runs_from_both_storage_groups() {
    let path = test_path();
    let mut db = CounterDatabase::open(&path, &CounterSession::default(), false).unwrap();
    let added_id = db
        .manage("add", None, None, false, 1_000, 100)
        .unwrap()
        .selected_id;
    db.apply("start_positive", 1_000, 100, true, None, None)
        .unwrap();
    drop(db); // Simulate a new-build crash with an added balance open.
    let old = Connection::open(&path).unwrap();
    old.execute_batch(
        "INSERT INTO counter_run
            (direction, started_at_utc_ms, reset_epoch) VALUES (1, 2000, 0);
        UPDATE counter_state SET running = 1, direction = 1,
            active_run_id = last_insert_rowid(), revision = revision + 1 WHERE id = 1;",
    )
    .unwrap(); // Older build started Default before another unclean exit.
    drop(old);
    let reopened = CounterDatabase::open(&path, &CounterSession::default(), false).unwrap();
    let collection = reopened.collection(10_000, 100).unwrap();
    assert_eq!(collection.selected_id, added_id);
    assert!(collection
        .profiles
        .iter()
        .all(|profile| !profile.session.running));
    assert_eq!(collection.profiles[0].session.value_ms, 0);
    assert_eq!(collection.profiles[1].session.value_ms, 0);
    assert_eq!(
        reopened.history(10).unwrap()[0].close_reason.as_deref(),
        Some("unclean_restart")
    );
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}
