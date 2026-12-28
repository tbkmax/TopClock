use super::progress::progress_countdown_entries;
use crate::{
    addons::{
        apply_action, apply_progress_preset, apply_timer_menu_change, timer_options, ActionTarget,
        TimerMenuChange, TimerSession,
    },
    config::store::save_config,
    state::ClockState,
};
use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{Emitter, Manager, WebviewWindow};
use uuid::Uuid;

static LAST_PENDING_NOTIFICATION_SECOND: AtomicU64 = AtomicU64::new(0);

pub(crate) fn epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
#[tauri::command]
pub(crate) fn get_timer_state(state: tauri::State<'_, Arc<ClockState>>) -> TimerSession {
    state.config.lock().unwrap().timer_session.clone()
}

#[tauri::command]
pub(crate) fn get_progress_timer_states(
    state: tauri::State<'_, Arc<ClockState>>,
) -> HashMap<String, TimerSession> {
    state.config.lock().unwrap().progress_timer_sessions.clone()
}

#[tauri::command]
pub(crate) fn progress_timer_action(
    app: tauri::AppHandle,
    id: String,
    action: String,
) -> Result<TimerSession, String> {
    apply_action(&app, ActionTarget::Progress(&id), &action)
}

#[tauri::command]
pub(crate) fn progress_timer_set_preset(
    app: tauri::AppHandle,
    id: String,
    minutes: u16,
    confirmed_reset: bool,
    dont_show_again: bool,
) -> Result<TimerSession, String> {
    apply_progress_preset(&app, &id, minutes, confirmed_reset, dont_show_again)
}

pub(crate) fn apply_timer_action(
    app: &tauri::AppHandle,
    action: &str,
) -> Result<TimerSession, String> {
    apply_action(app, ActionTarget::Timer, action)
}

#[tauri::command]
pub(crate) fn timer_action(app: tauri::AppHandle, action: String) -> Result<TimerSession, String> {
    apply_timer_action(&app, &action)
}

#[tauri::command]
pub(crate) fn timer_set_mode(
    app: tauri::AppHandle,
    mode: String,
    confirmed_reset: bool,
    dont_show_again: bool,
) -> Result<TimerSession, String> {
    apply_timer_menu_change(
        &app,
        TimerMenuChange::Mode(&mode),
        confirmed_reset,
        dont_show_again,
    )
}

#[tauri::command]
pub(crate) fn timer_set_preset(
    app: tauri::AppHandle,
    minutes: u16,
    confirmed_reset: bool,
    dont_show_again: bool,
) -> Result<TimerSession, String> {
    apply_timer_menu_change(
        &app,
        TimerMenuChange::Preset(minutes),
        confirmed_reset,
        dont_show_again,
    )
}
pub(crate) fn normalize_finished_timer(window: &WebviewWindow, state: &Arc<ClockState>) {
    if window.label() != "main" {
        return;
    }
    let mut config = state.config.lock().unwrap();
    if let Some((mode, duration)) = timer_options(&config.settings.addons) {
        let now_ms = epoch_ms();
        if config.timer_session.countdown_due(now_ms, mode, duration) {
            let mode = mode.to_owned();
            let prior_session = config.timer_session.clone();
            let prior_pending = config.pending_timer_notification_ids.clone();
            if config.timer_session.normalize(now_ms, &mode, duration) {
                let notification_id = Uuid::new_v4().to_string();
                config.timer_session.completion_notification_id = Some(notification_id.clone());
                config.pending_timer_notification_ids.push(notification_id);
                match save_config(&state.settings_path, &config) {
                    Ok(()) => {}
                    Err(error) => {
                        config.timer_session = prior_session;
                        config.pending_timer_notification_ids = prior_pending;
                        eprintln!("Unable to save completed timer: {error}");
                    }
                }
                let _ = window
                    .app_handle()
                    .emit("timer-state-changed", &config.timer_session);
            }
        }
    }
    let pending = config.pending_timer_notification_ids.clone();
    drop(config);
    if !pending.is_empty() {
        let second = epoch_ms() / 1000;
        if LAST_PENDING_NOTIFICATION_SECOND.swap(second, Ordering::Relaxed) != second {
            for id in pending {
                match crate::notifications::publish_with_id(
                    &window.app_handle(),
                    state,
                    id.clone(),
                    "timer",
                    "notifications.timerFinished",
                    true,
                    false,
                ) {
                    Ok(()) => {
                        let mut config = state.config.lock().unwrap();
                        if let Some(index) = config
                            .pending_timer_notification_ids
                            .iter()
                            .position(|pending| pending == &id)
                        {
                            config.pending_timer_notification_ids.remove(index);
                            if let Err(error) = save_config(&state.settings_path, &config) {
                                config.pending_timer_notification_ids.insert(index, id);
                                eprintln!("Unable to clear pending Timer notification: {error}");
                            }
                        }
                    }
                    Err(error) => eprintln!("Unable to publish completed timer: {error}"),
                }
            }
        }
    }
    crate::notifications::tick(&window.app_handle(), state);
}

pub(crate) fn normalize_finished_progress_timers(window: &WebviewWindow, state: &Arc<ClockState>) {
    if window.label() != "main" {
        return;
    }
    let mut config = state.config.lock().unwrap();
    let now_ms = epoch_ms();
    let mut changed = false;
    let config = &mut *config;
    for (id, duration) in progress_countdown_entries(&config.settings.addons) {
        if let Some(session) = config.progress_timer_sessions.get_mut(id) {
            changed |= session.normalize(now_ms, "countdown", duration);
        }
    }
    if changed {
        if let Err(error) = save_config(&state.settings_path, &config) {
            eprintln!("Unable to save completed Progress countdown: {error}");
        }
        let _ = window.app_handle().emit(
            "progress-timer-states-changed",
            &config.progress_timer_sessions,
        );
    }
}
