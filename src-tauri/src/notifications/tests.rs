use super::*;

fn database() -> (NotificationDb, std::path::PathBuf) {
    let path = std::env::temp_dir().join(format!("topclock-notification-{}.db", Uuid::new_v4()));
    (NotificationDb::open(&path).unwrap(), path)
}

#[test]
fn existing_notification_database_adds_subject_without_losing_history() {
    let path=std::env::temp_dir().join(format!("topclock-notification-migration-{}.db",Uuid::new_v4()));
    let old=rusqlite::Connection::open(&path).unwrap();
    old.execute_batch("CREATE TABLE notifications (id TEXT PRIMARY KEY,kind TEXT NOT NULL,message_key TEXT NOT NULL,
        created_at_ms INTEGER NOT NULL,due_at_ms INTEGER NOT NULL,delivered_at_ms INTEGER,read_at_ms INTEGER,
        acknowledged_at_ms INTEGER,requires_ack INTEGER NOT NULL,mode TEXT NOT NULL,sound TEXT NOT NULL,
        test INTEGER NOT NULL DEFAULT 0);
        INSERT INTO notifications VALUES ('old','timer','notifications.timerFinished',1,1,NULL,NULL,NULL,1,'message','chime',0);").unwrap();
    drop(old);
    let mut db=NotificationDb::open(&path).unwrap();
    assert_eq!(db.get("old").unwrap().unwrap().subject,None);
    let mut notice=new_notice(&NotificationSettings::default(),"todo","notifications.todoOverdue",now_ms(),false,false);
    notice.subject=Some("Weekly report".into());
    db.insert(&notice).unwrap();
    drop(db);
    let reopened=NotificationDb::open(&path).unwrap();
    assert_eq!(reopened.get(&notice.id).unwrap().unwrap().subject.as_deref(),Some("Weekly report"));
    drop(reopened); std::fs::remove_file(path).unwrap();
}

#[test]
fn expired_counter_question_is_history_only_after_restart() {
    let (mut db, path) = database();
    let notice = new_notice(
        &NotificationSettings::default(),
        "counter",
        "notifications.counterAfkPrompt",
        now_ms(),
        true,
        false,
    );
    db.insert(&notice).unwrap();
    drop(db);
    let db = NotificationDb::open(&path).unwrap();
    assert!(db
        .get(&notice.id)
        .unwrap()
        .unwrap()
        .acknowledged_at_ms
        .is_some());
    assert_eq!(
        db.get(&notice.id).unwrap().unwrap().message_key,
        "notifications.counterAfkCanceled"
    );
    assert!(db.next_due(now_ms()).unwrap().is_none());
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn popup_sits_inset_from_each_display_bottom_right() {
    let work = PhysicalRect {
        position: PhysicalPosition::new(-1200, 0),
        size: PhysicalSize::new(1200, 800),
    };
    let popup_size = PhysicalSize::new(460, 234);
    assert_eq!(
        popup_position(popup_size, &work),
        PhysicalPosition::new(-484, 518)
    );
    let small_work = PhysicalRect {
        position: PhysicalPosition::new(0, 0),
        size: PhysicalSize::new(400, 300),
    };
    assert_eq!(
        popup_position(PhysicalSize::new(384, 284), &small_work),
        PhysicalPosition::new(8, 8)
    );
}

#[test]
fn inbox_acknowledge_marks_read_and_delete_removes_record() {
    let (mut db, path) = database();
    let notice = new_notice(
        &NotificationSettings::default(),
        "timer",
        "notifications.timerFinished",
        now_ms(),
        true,
        false,
    );
    db.insert(&notice).unwrap();
    db.acknowledge(&notice.id, None).unwrap();
    let acknowledged = db.get(&notice.id).unwrap().unwrap();
    assert!(acknowledged.read_at_ms.is_some());
    assert!(acknowledged.acknowledged_at_ms.is_some());
    db.delete(&notice.id).unwrap();
    drop(db);
    let reopened = NotificationDb::open(&path).unwrap();
    assert!(reopened.get(&notice.id).unwrap().is_none());
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn clear_all_removes_history_and_hidden_snoozes_after_reopen() {
    let (mut db, path) = database();
    let settings = NotificationSettings::default();
    let history = new_notice(
        &settings,
        "timer",
        "notifications.timerFinished",
        now_ms(),
        true,
        false,
    );
    let snooze = new_notice(
        &settings,
        "timer",
        "notifications.timerFinished",
        now_ms() + 300_000,
        true,
        false,
    );
    db.insert(&history).unwrap();
    db.insert(&snooze).unwrap();
    assert_eq!(db.list().unwrap().len(), 1);
    db.clear_all().unwrap();
    drop(db);
    let reopened = NotificationDb::open(&path).unwrap();
    assert!(reopened.list().unwrap().is_empty());
    assert!(reopened.get(&history.id).unwrap().is_none());
    assert!(reopened.get(&snooze.id).unwrap().is_none());
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn deleting_a_timer_card_cancels_all_unacknowledged_timer_snoozes() {
    let (mut db, path) = database();
    let settings = NotificationSettings::default();
    let original = new_notice(
        &settings,
        "timer",
        "notifications.timerFinished",
        now_ms(),
        true,
        false,
    );
    db.insert(&original).unwrap();
    db.delivered(&original.id, true).unwrap();
    let future = new_notice(
        &settings,
        "timer",
        "notifications.timerFinished",
        now_ms() + 300_000,
        true,
        false,
    );
    db.acknowledge(&original.id, Some(future.clone())).unwrap();

    let mut overdue = new_notice(
        &settings,
        "timer",
        "notifications.timerFinished",
        now_ms() - 60_000,
        true,
        false,
    );
    overdue.created_at_ms = overdue.due_at_ms - 60_000;
    db.insert(&overdue).unwrap();
    let mut showing = new_notice(
        &settings,
        "timer",
        "notifications.timerFinished",
        now_ms() - 60_000,
        true,
        false,
    );
    showing.created_at_ms = showing.due_at_ms - 60_000;
    db.insert(&showing).unwrap();
    db.delivered(&showing.id, true).unwrap();
    let unrelated_timer = new_notice(
        &settings,
        "timer",
        "notifications.timerFinished",
        now_ms(),
        true,
        false,
    );
    db.insert(&unrelated_timer).unwrap();
    let other_kind = new_notice(
        &settings,
        "other",
        "notifications.testMessage",
        now_ms(),
        true,
        false,
    );
    db.insert(&other_kind).unwrap();

    db.delete(&other_kind.id).unwrap();
    assert!(db.get(&future.id).unwrap().is_some());
    db.delete(&original.id).unwrap();
    drop(db);
    let reopened = NotificationDb::open(&path).unwrap();
    for id in [&original.id, &future.id, &overdue.id, &showing.id] {
        assert!(
            reopened.get(id).unwrap().is_none(),
            "{id} was not cancelled"
        );
    }
    assert!(reopened.get(&unrelated_timer.id).unwrap().is_some());
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn preferences_resolve_addon_values_and_global_forces() {
    let mut settings = NotificationSettings::default();
    settings.addons.insert(
        "timer".into(),
        crate::config::model::AddonNotificationSettings {
            mode: "sound".into(),
            sound: "bell".into(),
            always_read: true,
        },
    );
    assert_eq!(
        preference(&settings, "timer"),
        ("sound".into(), "bell".into(), true)
    );
    settings.force_mode = true;
    settings.force_sound = true;
    assert_eq!(
        preference(&settings, "timer"),
        ("sound_message".into(), "chime".into(), true)
    );
    settings.force_mode = false;
    settings.force_sound = false;
    settings.addons.remove("timer");
    settings.mode = "message".into();
    assert_eq!(
        preference(&settings, "timer"),
        ("message".into(), "chime".into(), false)
    );
    let mut app_settings = crate::config::model::ClockSettings::default();
    app_settings.notifications.timer_snooze_minutes = 0;
    assert!(!crate::config::validation::valid_settings(&app_settings));
    app_settings.notifications.timer_snooze_minutes = 5;
    assert!(crate::config::validation::valid_settings(&app_settings));
}

#[test]
fn delivery_read_snooze_and_duplicate_ack_are_durable() {
    let (mut db, path) = database();
    let settings = NotificationSettings::default();
    let first = new_notice(
        &settings,
        "timer",
        "notifications.timerFinished",
        now_ms(),
        true,
        false,
    );
    db.insert(&first).unwrap();
    db.insert(&first).unwrap(); // Replayed completion after a crash keeps one record.
    assert_eq!(db.list().unwrap().len(), 1);
    assert!(db.next_due(now_ms()).unwrap().is_some());
    db.delivered(&first.id, true).unwrap();
    assert!(db.next_due(now_ms()).unwrap().is_none());
    assert!(db.get(&first.id).unwrap().unwrap().read_at_ms.is_some());
    let future = new_notice(
        &settings,
        "timer",
        "notifications.timerFinished",
        now_ms() + 300_000,
        true,
        false,
    );
    db.acknowledge(&first.id, Some(future.clone())).unwrap();
    assert_eq!(db.list().unwrap().len(), 1); // The snoozed item is hidden until due.
    db.acknowledge(
        &first.id,
        Some(new_notice(
            &settings,
            "timer",
            "notifications.timerFinished",
            now_ms(),
            true,
            false,
        )),
    )
    .unwrap();
    assert_eq!(db.list().unwrap().len(), 1); // A second display cannot schedule another snooze.
    assert!(db.get(&future.id).unwrap().is_some());
    drop(db);
    let reopened = NotificationDb::open(&path).unwrap();
    assert!(reopened.get(&future.id).unwrap().is_some());
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn pending_completion_id_survives_settings_round_trip() {
    let mut config = crate::config::model::PersistedConfig::default();
    assert!(!serde_json::to_string(&config)
        .unwrap()
        .contains("pending_timer_notification_ids"));
    config
        .pending_timer_notification_ids
        .push(Uuid::new_v4().to_string());
    let restored: crate::config::model::PersistedConfig =
        serde_json::from_str(&serde_json::to_string(&config).unwrap()).unwrap();
    assert_eq!(
        restored.pending_timer_notification_ids,
        config.pending_timer_notification_ids
    );
}

#[test]
fn retention_keeps_an_unacknowledged_read_alarm() {
    let (mut db, path) = database();
    let settings = NotificationSettings::default();
    let notice = new_notice(
        &settings,
        "timer",
        "notifications.timerFinished",
        now_ms(),
        true,
        false,
    );
    db.insert(&notice).unwrap();
    db.delivered(&notice.id, true).unwrap();
    db.connection
        .execute(
            "UPDATE notifications SET read_at_ms=1 WHERE id=?1",
            [&notice.id],
        )
        .unwrap();
    db.prune(3600).unwrap();
    assert!(db.get(&notice.id).unwrap().is_some());
    db.acknowledge(&notice.id, None).unwrap();
    db.prune(3600).unwrap();
    assert!(db.get(&notice.id).unwrap().is_none());
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn service_reserves_delivery_and_recovers_interrupted_notice() {
    let path = std::env::temp_dir().join(format!("topclock-notification-{}.db", Uuid::new_v4()));
    let mut service = NotificationService::open(&path).unwrap();
    let settings = NotificationSettings::default();
    let timer = new_notice(
        &settings,
        "timer",
        "notifications.timerFinished",
        now_ms(),
        true,
        false,
    );
    service.insert(&timer).unwrap();

    let selected = service.begin_delivery(None).unwrap().unwrap();
    assert_eq!(selected.id, timer.id);
    assert_eq!(service.active_id(), Some(timer.id.as_str()));
    service.complete_delivery(&selected, true).unwrap();
    assert!(service
        .get(&timer.id)
        .unwrap()
        .unwrap()
        .delivered_at_ms
        .is_some());
    assert!(service.begin_delivery(None).unwrap().is_none());

    let counter = new_notice(
        &settings,
        "counter",
        "notifications.counterAfkPrompt",
        now_ms(),
        true,
        false,
    );
    assert!(service.preempt_with(&counter).unwrap());
    assert!(service.active_id().is_none());
    assert_eq!(
        service
            .begin_delivery(Some(&counter.id))
            .unwrap()
            .unwrap()
            .id,
        counter.id
    );
    let (was_active, restored) = service
        .finish_priority(&counter.id, Some("notifications.counterAfkCanceled"))
        .unwrap();
    assert!(was_active);
    assert_eq!(restored.unwrap().id, timer.id);
    assert!(service.active_id().is_none());
    assert_eq!(
        service.get(&counter.id).unwrap().unwrap().message_key,
        "notifications.counterAfkCanceled"
    );

    drop(service);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn service_delivers_sound_only_without_claiming_popup_slot() {
    let path = std::env::temp_dir().join(format!("topclock-notification-{}.db", Uuid::new_v4()));
    let mut service = NotificationService::open(&path).unwrap();
    let mut settings = NotificationSettings::default();
    settings.mode = "sound".into();
    let notice = new_notice(
        &settings,
        "timer",
        "notifications.timerFinished",
        now_ms(),
        true,
        false,
    );
    service.insert(&notice).unwrap();
    let selected = service.begin_delivery(None).unwrap().unwrap();
    assert!(service.active_id().is_none());
    service.complete_delivery(&selected, false).unwrap();
    let delivered = service.get(&notice.id).unwrap().unwrap();
    assert!(delivered.delivered_at_ms.is_some());
    assert!(delivered.read_at_ms.is_none());
    assert!(service.active_id().is_none());
    drop(service);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn service_actions_clear_active_slot_after_durable_changes() {
    let path = std::env::temp_dir().join(format!("topclock-notification-{}.db", Uuid::new_v4()));
    let mut service = NotificationService::open(&path).unwrap();
    let settings = NotificationSettings::default();
    let first = new_notice(
        &settings,
        "timer",
        "notifications.timerFinished",
        now_ms(),
        true,
        false,
    );
    service.insert(&first).unwrap();
    let selected = service.begin_delivery(None).unwrap().unwrap();
    service.complete_delivery(&selected, true).unwrap();
    assert!(service.acknowledge(&first.id, None).unwrap());
    assert!(service.active_id().is_none());
    assert!(service
        .get(&first.id)
        .unwrap()
        .unwrap()
        .acknowledged_at_ms
        .is_some());

    let second = new_notice(
        &settings,
        "timer",
        "notifications.timerFinished",
        now_ms(),
        true,
        false,
    );
    service.insert(&second).unwrap();
    let selected = service.begin_delivery(None).unwrap().unwrap();
    service.complete_delivery(&selected, true).unwrap();
    assert!(service.delete(&second.id).unwrap());
    assert!(service.active_id().is_none());
    assert!(service.get(&second.id).unwrap().is_none());

    let third = new_notice(
        &settings,
        "counter",
        "notifications.counterAfkPrompt",
        now_ms(),
        true,
        false,
    );
    service.insert(&third).unwrap();
    service.begin_delivery(Some(&third.id)).unwrap();
    service.clear_all().unwrap();
    assert!(service.active_id().is_none());
    assert!(service.get(&third.id).unwrap().is_none());
    assert!(service.list().unwrap().is_empty());
    drop(service);
    std::fs::remove_file(path).unwrap();
}
