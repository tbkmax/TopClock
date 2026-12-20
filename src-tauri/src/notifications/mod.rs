//! Shared notification storage and delivery. Add-ons publish typed messages here;
//! popup windows are presentation only and never own the authoritative state.
pub(crate) mod commands;
mod db;
mod popup;
mod service;
mod sound;

use crate::{config::model::NotificationSettings, state::ClockState};
#[cfg(test)]
use db::NotificationDb;
#[cfg(test)]
use popup::popup_position;
use popup::{hide_popups, show_on_clock_displays};
pub(crate) use popup::{remove_for_clock, sync_for_clock};
use serde::Serialize;
pub(crate) use service::NotificationService;
use sound::play_sound;
use std::{
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{Emitter, Manager};
#[cfg(test)]
use tauri::{PhysicalPosition, PhysicalRect, PhysicalSize};
use uuid::Uuid;

static LAST_TICK_SECOND: AtomicU64 = AtomicU64::new(0);

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

#[derive(Clone, Serialize)]
pub(crate) struct Notice {
    id: String,
    kind: String,
    message_key: String,
    subject: Option<String>,
    created_at_ms: i64,
    due_at_ms: i64,
    delivered_at_ms: Option<i64>,
    read_at_ms: Option<i64>,
    acknowledged_at_ms: Option<i64>,
    requires_ack: bool,
    mode: String,
    sound: String,
    test: bool,
}

fn preference(settings: &NotificationSettings, kind: &str) -> (String, String, bool) {
    let addon = settings.addons.get(kind).cloned().unwrap_or_default();
    (
        if settings.force_mode || addon.mode == "inherit" {
            settings.mode.clone()
        } else {
            addon.mode
        },
        if settings.force_sound || addon.sound == "inherit" {
            settings.sound.clone()
        } else {
            addon.sound
        },
        addon.always_read,
    )
}

fn new_notice(
    settings: &NotificationSettings,
    kind: &str,
    message_key: &str,
    due: i64,
    requires_ack: bool,
    test: bool,
) -> Notice {
    let (mode, sound, always_read) = preference(settings, kind);
    let now = now_ms();
    Notice {
        id: Uuid::new_v4().to_string(),
        kind: kind.into(),
        message_key: message_key.into(),
        subject: None,
        created_at_ms: now,
        due_at_ms: due,
        delivered_at_ms: None,
        read_at_ms: always_read.then_some(now),
        acknowledged_at_ms: None,
        requires_ack,
        mode,
        sound,
        test,
    }
}

/// The kind and message key are registered by native add-on code, never supplied by a webview.
pub(crate) fn publish(
    app: &tauri::AppHandle,
    state: &Arc<ClockState>,
    kind: &str,
    message_key: &str,
    requires_ack: bool,
    test: bool,
) -> Result<(), String> {
    publish_record(
        app,
        state,
        Uuid::new_v4().to_string(),
        kind,
        message_key,
        requires_ack,
        test,
        false,
    )
}

pub(crate) fn publish_with_id(
    app: &tauri::AppHandle,
    state: &Arc<ClockState>,
    id: String,
    kind: &str,
    message_key: &str,
    requires_ack: bool,
    test: bool,
) -> Result<(), String> {
    publish_record(app, state, id, kind, message_key, requires_ack, test, true)
}

/// Show a time-sensitive add-on question through the shared popup and inbox.
/// A visible notice is restored after this priority notice is dismissed.
pub(crate) fn publish_priority(
    app: &tauri::AppHandle,
    state: &Arc<ClockState>,
    kind: &str,
    message_key: &str,
) -> Result<String, String> {
    let mut service = state.notifications.lock().unwrap();
    let settings = state.config.lock().unwrap().settings.notifications.clone();
    let mut notice = new_notice(&settings, kind, message_key, now_ms(), true, false);
    if notice.mode == "sound" {
        notice.mode = "sound_message".into();
    }
    if service.preempt_with(&notice)? {
        hide_popups(app);
    }
    let id = notice.id.clone();
    drop(service);
    changed(app);
    if let Err(error) = deliver_next_preferred(app, state, Some(&id)) {
        let _ = finish_priority(app, state, &id, Some("notifications.counterAfkCanceled"));
        return Err(error);
    }
    Ok(id)
}

pub(crate) fn finish_priority(
    app: &tauri::AppHandle,
    state: &Arc<ClockState>,
    id: &str,
    outcome_key: Option<&str>,
) -> Result<(), String> {
    let mut service = state.notifications.lock().unwrap();
    let (was_active, restore) = service.finish_priority(id, outcome_key)?;
    if was_active {
        hide_popups(app);
    }
    if service.active_id().is_none() {
        if let Some(notice) = restore {
            service.reserve_active(notice.id.clone());
            if show_on_clock_displays(app, &notice).is_err() {
                service.clear_active();
            }
        }
    }
    drop(service);
    changed(app);
    deliver_next(app, state)
}

/// Persist a return result before briefly showing it in visible popup copies.
/// The caller finishes the priority notice after the presentation interval.
pub(crate) fn announce_priority_resolution(
    app: &tauri::AppHandle,
    state: &Arc<ClockState>,
    id: &str,
    outcome_key: &str,
) -> Result<bool, String> {
    let mut service = state.notifications.lock().unwrap();
    if !service.resolve_priority(id, outcome_key)? {
        return Ok(false);
    }
    drop(service);
    changed(app);
    let payload = serde_json::json!({ "id": id, "message_key": outcome_key });
    let mut animated = false;
    for (label, popup) in app.webview_windows() {
        if label.starts_with("notification-") && popup.is_visible().unwrap_or(false) {
            animated |= app
                .emit_to(&label, "notification-resolved", &payload)
                .is_ok();
        }
    }
    Ok(animated)
}

fn publish_record(
    app: &tauri::AppHandle,
    state: &Arc<ClockState>,
    id: String,
    kind: &str,
    message_key: &str,
    requires_ack: bool,
    test: bool,
    pending_timer: bool,
) -> Result<(), String> {
    Uuid::parse_str(&id).map_err(|_| "Invalid notification ID".to_string())?;
    // Clear all holds this same gate while removing pending Timer IDs and rows.
    // A monitor that already copied an ID must not recreate it afterward.
    let mut service = state.notifications.lock().unwrap();
    let config = state.config.lock().unwrap();
    if pending_timer && !config.pending_timer_notification_ids.contains(&id) {
        return Ok(());
    }
    let settings = config.settings.notifications.clone();
    drop(config);
    let mut notice = new_notice(&settings, kind, message_key, now_ms(), requires_ack, test);
    if kind == "todo_batch" && notice.mode == "sound" { notice.mode = "sound_message".into(); }
    notice.id = id;
    service.insert(&notice)?;
    drop(service);
    changed(app);
    deliver_next(app, state)
}

pub(crate) fn publish_todo_batch(app: &tauri::AppHandle, state: &Arc<ClockState>, id: &str) -> Result<(),String> {
    Uuid::parse_str(id).map_err(|_| "Invalid Todo batch ID".to_string())?;
    if state.notifications.lock().unwrap().get(id)?.is_some() { return Ok(()); }
    publish_record(app,state,id.into(),"todo_batch","notifications.todoBatchPrompt",true,false,false)
}

pub(crate) fn publish_todo_overdue(app: &tauri::AppHandle, state: &Arc<ClockState>, id: &str, subject: &str) -> Result<(),String> {
    Uuid::parse_str(id).map_err(|_| "Invalid Todo ID".to_string())?;
    let mut service = state.notifications.lock().unwrap();
    if service.get(id)?.is_some() { return Ok(()); }
    let settings = state.config.lock().unwrap().settings.notifications.clone();
    let mut notice = new_notice(&settings,"todo","notifications.todoOverdue",now_ms(),false,false);
    notice.id = id.into();
    notice.subject = Some(subject.into());
    service.insert(&notice)?;
    drop(service);
    changed(app);
    deliver_next(app,state)
}

pub(crate) fn cancel_todo_overdue(app: &tauri::AppHandle, state: &Arc<ClockState>, id: &str, pending_only: bool) -> Result<(),String> {
    let mut service = state.notifications.lock().unwrap();
    if service.get(id)?.is_none_or(|notice| notice.kind!="todo" || (pending_only && notice.delivered_at_ms.is_some())) { return Ok(()); }
    let was_active = service.delete(id)?;
    if was_active { hide_popups(app); }
    drop(service);
    changed(app);
    deliver_next(app,state)
}

pub(crate) fn reopen_todo_batch(app: &tauri::AppHandle, state: &Arc<ClockState>, id: &str) -> Result<(),String> {
    let mut service = state.notifications.lock().unwrap();
    let notice = service.get(id)?.ok_or("Todo batch notification not found")?;
    if notice.kind != "todo_batch" || notice.acknowledged_at_ms.is_some() { return Err("Todo batch is no longer pending".into()); }
    service.redeliver(id)?;
    drop(service);
    changed(app);
    deliver_next_preferred(app,state,Some(id))
}

pub(crate) fn tick(app: &tauri::AppHandle, state: &Arc<ClockState>) {
    let second = now_ms() as u64 / 1000;
    if LAST_TICK_SECOND.swap(second, Ordering::Relaxed) == second {
        return;
    }
    let retention = state
        .config
        .lock()
        .unwrap()
        .settings
        .notifications
        .retention_seconds;
    match state.notifications.lock().unwrap().prune(retention) {
        Ok(true) => changed(app),
        Ok(false) => {}
        Err(error) => eprintln!("Notification cleanup failed: {error}"),
    }
    if let Err(error) = deliver_next(app, state) {
        eprintln!("Notification delivery failed: {error}");
    }
}

pub(crate) fn clear_active_for_no_clocks(state: &Arc<ClockState>) {
    state.notifications.lock().unwrap().clear_active();
}

fn changed(app: &tauri::AppHandle) {
    let _ = app.emit("notifications-changed", ());
}

fn deliver_next(app: &tauri::AppHandle, state: &Arc<ClockState>) -> Result<(), String> {
    deliver_next_preferred(app, state, None)
}

fn deliver_next_preferred(
    app: &tauri::AppHandle,
    state: &Arc<ClockState>,
    preferred_id: Option<&str>,
) -> Result<(), String> {
    let mut service = state.notifications.lock().unwrap();
    let Some(notice) = service.begin_delivery(preferred_id)? else {
        return Ok(());
    };
    let show_message = notice.mode != "sound";
    let shown = if show_message {
        match show_on_clock_displays(app, &notice) {
            Ok(shown) => shown,
            Err(error) => {
                service.clear_active();
                hide_popups(app);
                return Err(error);
            }
        }
    } else {
        false
    };
    service.complete_delivery(&notice, shown)?;
    if notice.mode != "message" {
        play_sound(&notice.sound);
    }
    changed(app);
    drop(service);
    Ok(())
}

#[cfg(test)]
mod tests;
