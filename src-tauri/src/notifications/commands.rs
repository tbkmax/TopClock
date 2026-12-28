use super::*;
use crate::config::store::save_config;
use tauri::WebviewWindow;

#[tauri::command(async)]
pub(crate) fn list_notifications(
    state: tauri::State<'_, Arc<ClockState>>,
) -> Result<Vec<Notice>, String> {
    state.notifications.lock().unwrap().list()
}

#[tauri::command(async)]
pub(crate) fn set_notification_read(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
) -> Result<(), String> {
    state.notifications.lock().unwrap().read(&id)?;
    changed(&app);
    Ok(())
}

#[tauri::command(async)]
pub(crate) fn acknowledge_notification(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
) -> Result<(), String> {
    let mut service = state.notifications.lock().unwrap();
    let Some(notice) = service.get(&id)? else {
        return Ok(());
    };
    if notice.kind == "todo_batch" { return Err("Review the missed Todo batch to keep or skip it".into()); }
    if notice.kind == "counter" && notice.message_key == "notifications.counterAfkPrompt" {
        drop(service);
        return finish_priority(&app, state.inner(), &id, None);
    }
    if notice.acknowledged_at_ms.is_some() {
        return Ok(());
    }
    if service.acknowledge(&id, None)? {
        hide_popups(&app);
    }
    drop(service);
    changed(&app);
    deliver_next(&app, state.inner())
}

#[tauri::command(async)]
pub(crate) fn delete_notification(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
) -> Result<(), String> {
    let mut service = state.notifications.lock().unwrap();
    if service.get(&id)?.is_some_and(|notice| {
        notice.kind == "counter" && notice.message_key == "notifications.counterAfkPrompt"
    }) {
        drop(service);
        finish_priority(&app, state.inner(), &id, None)?;
        state.notifications.lock().unwrap().delete(&id)?;
        changed(&app);
        return Ok(());
    }
    if service.delete(&id)? {
        hide_popups(&app);
    }
    drop(service);
    changed(&app);
    deliver_next(&app, state.inner())
}

#[tauri::command(async)]
pub(crate) fn clear_all_notifications(
    window: WebviewWindow,
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
) -> Result<(), String> {
    if window.label() != "settings" {
        return Err("Settings only".into());
    }
    let mut service = state.notifications.lock().unwrap();
    let mut config = state.config.lock().unwrap();
    let pending = std::mem::take(&mut config.pending_timer_notification_ids);
    if !pending.is_empty() {
        if let Err(error) = save_config(&state.settings_path, &config) {
            config.pending_timer_notification_ids = pending;
            return Err(error);
        }
    }
    let clear_result = service.clear_all();
    if let Err(error) = clear_result {
        config.pending_timer_notification_ids = pending;
        if !config.pending_timer_notification_ids.is_empty() {
            save_config(&state.settings_path, &config)?;
        }
        return Err(error);
    }
    drop(config);
    hide_popups(&app);
    drop(service);
    changed(&app);
    Ok(())
}

#[tauri::command(async)]
pub(crate) fn get_active_notification(
    window: WebviewWindow,
    state: tauri::State<'_, Arc<ClockState>>,
) -> Result<Option<Notice>, String> {
    if !window.label().starts_with("notification-") {
        return Err("Popup only".into());
    }
    state.notifications.lock().unwrap().active_notice()
}

#[tauri::command(async)]
pub(crate) fn notification_action(
    window: WebviewWindow,
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
    action: String,
) -> Result<(), String> {
    if !window.label().starts_with("notification-") {
        return Err("Popup only".into());
    }
    if !matches!(action.as_str(), "acknowledge" | "snooze" | "stop" | "keep" | "skip") {
        return Err("Unknown notification action".into());
    }
    let mut service = state.notifications.lock().unwrap();
    // The active ID is the compare-and-set gate shared by every display copy.
    if service.active_id() != Some(&id) {
        return Ok(());
    }
    let notice = service.get(&id)?.ok_or("Notification missing")?;
    if notice.kind == "todo_batch" {
        if !matches!(action.as_str(),"keep" | "skip") { return Err("Choose Keep or Skip for missed tasks".into()); }
        state.todo_db.lock().unwrap().resolve_generation(&id,action=="keep")?;
        service.acknowledge(&id,None)?;
        hide_popups(&app);
        drop(service);
        changed(&app);
        return deliver_next(&app,state.inner());
    }
    if notice.kind == "counter" && notice.message_key == "notifications.counterAfkPrompt" {
        if action != "acknowledge" {
            return Err("Unsupported notification action".into());
        }
        drop(service);
        return finish_priority(&app, state.inner(), &id, None);
    }
    if notice.kind != "timer" && action != "acknowledge" {
        return Err("Unsupported notification action".into());
    }
    // The countdown is already stopped when it finishes. Stop dismisses the alarm
    // without changing the user's finished Timer session or a second storage file.
    let snooze = if action == "snooze" {
        let settings = state.config.lock().unwrap().settings.notifications.clone();
        let due = now_ms() + i64::from(settings.timer_snooze_minutes) * 60_000;
        Some(new_notice(
            &settings,
            "timer",
            &notice.message_key,
            due,
            true,
            notice.test,
        ))
    } else {
        None
    };
    if notice.kind == "timer" && matches!(action.as_str(), "snooze" | "stop") {
        let mut config = state.config.lock().unwrap();
        let prior_session = config.timer_session.clone();
        if config.timer_session.hold_finished_for_notification(&id) {
            if let Err(error) = save_config(&state.settings_path, &config) {
                config.timer_session = prior_session;
                return Err(error);
            }
            if let Err(error) = service.acknowledge(&id, snooze) {
                config.timer_session = prior_session;
                save_config(&state.settings_path, &config)?;
                return Err(error);
            }
            let session = config.timer_session.clone();
            drop(config);
            let _ = app.emit("timer-state-changed", session);
        } else {
            drop(config);
            service.acknowledge(&id, snooze)?;
        }
    } else {
        service.acknowledge(&id, snooze)?;
    }
    hide_popups(&app);
    drop(service);
    changed(&app);
    deliver_next(&app, state.inner())
}

#[tauri::command(async)]
pub(crate) fn review_todo_batch(
    window: WebviewWindow,
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
) -> Result<(),String> {
    if window.label()!="settings" { return Err("Settings only".into()); }
    if state.todo_db.lock().unwrap().pending_generation()?.as_ref().map(|pending| pending.0.as_str())!=Some(id.as_str()) {
        return Err("Todo batch is no longer pending".into());
    }
    reopen_todo_batch(&app,state.inner(),&id)
}

// Delivery can create WebView2 windows. Tauri's synchronous commands run on the
// UI thread, where WebviewWindowBuilder can deadlock on Windows.
#[tauri::command(async)]
pub(crate) fn test_notification(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
) -> Result<(), String> {
    publish(
        &app,
        state.inner(),
        "timer",
        "notifications.testMessage",
        true,
        true,
    )
}
