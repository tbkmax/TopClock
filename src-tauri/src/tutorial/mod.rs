//! First-run and replay lifecycle. Step content and progress live in the
//! dedicated tutorial WebView; other windows only publish completed actions.
use crate::{
    config::{commands::save_settings_change, model::ClockSettings, store::save_config},
    state::ClockState,
};
use std::sync::Arc;
use tauri::{Emitter, Manager};

fn show(app: &tauri::AppHandle) -> Result<(), String> {
    let window = app
        .get_webview_window("tutorial")
        .ok_or("Tutorial window is unavailable")?;
    window.show().map_err(|error| error.to_string())?;
    window.unminimize().map_err(|error| error.to_string())?;
    window.set_focus().map_err(|error| error.to_string())
}

pub(crate) fn show_on_first_run(app: &tauri::AppHandle, state: &Arc<ClockState>) {
    if !state.config.lock().unwrap().tutorial_seen {
        if let Err(error) = show(app) {
            eprintln!("Unable to show first-run tutorial: {error}");
        }
    }
}

#[tauri::command]
pub(crate) fn open_tutorial(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> Result<(), String> {
    if window.label() != "settings" {
        return Err("Only Settings can replay the tutorial".into());
    }
    show(&app)?;
    app.emit_to("tutorial", "tutorial-restart", ())
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn set_tutorial_language(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Arc<ClockState>>,
    language: String,
) -> Result<ClockSettings, String> {
    if window.label() != "tutorial" {
        return Err("Only the tutorial can set its welcome language".into());
    }
    save_settings_change(&app, &state, |current| {
        let mut next = current.clone();
        next.language = language;
        Ok(next)
    })
}

#[tauri::command]
pub(crate) fn finish_tutorial(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Arc<ClockState>>,
) -> Result<(), String> {
    if window.label() != "tutorial" {
        return Err("Only the tutorial can finish itself".into());
    }
    {
        let mut config = state.config.lock().unwrap();
        if !config.tutorial_seen {
            config.tutorial_seen = true;
            if let Err(error) = save_config(&state.settings_path, &config) {
                config.tutorial_seen = false;
                return Err(error);
            }
        }
    }
    window.hide().map_err(|error| error.to_string())
}

pub(crate) fn report_native_action(app: &tauri::AppHandle, action: &str) {
    let _ = app.emit_to("tutorial", "tutorial-action", action);
}

#[cfg(test)]
mod tests {
    use crate::config::model::PersistedConfig;

    #[test]
    fn fresh_install_offers_tutorial_but_old_settings_do_not() {
        let fresh = PersistedConfig::default();
        assert!(!fresh.tutorial_seen);
        let mut old = serde_json::to_value(&fresh).unwrap();
        old.as_object_mut().unwrap().remove("tutorial_seen");
        let restored: PersistedConfig = serde_json::from_value(old).unwrap();
        assert!(restored.tutorial_seen);
    }
}
