use crate::addons::todo::TodoEditorRequest;
use crate::{displays::save_current_position, platform::startup, state::ClockState};
use std::{fs, sync::Arc};
use tauri::{Emitter, Manager};

pub(crate) fn show_settings(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

#[tauri::command]
pub(crate) fn open_settings(app: tauri::AppHandle) {
    show_settings(&app);
}

#[tauri::command]
pub(crate) fn open_todo_editor(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: Option<String>,
) -> Result<(), String> {
    let task = id
        .as_deref()
        .map(|id| state.todo_db.lock().unwrap().active(id))
        .transpose()?;
    let request = TodoEditorRequest { task };
    let window = app
        .get_webview_window("todo-editor")
        .ok_or("Todo editor is unavailable")?;
    window.show().map_err(|error| error.to_string())?;
    window.unminimize().map_err(|error| error.to_string())?;
    window.set_focus().map_err(|error| error.to_string())?;
    *state.todo_editor_request.lock().unwrap() = Some(request.clone());
    app.emit_to("todo-editor", "todo-editor-open", request)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn get_todo_editor_request(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Arc<ClockState>>,
) -> Result<Option<TodoEditorRequest>, String> {
    if window.label() != "todo-editor" {
        return Err("Only the Todo editor can read its request".into());
    }
    Ok(state.todo_editor_request.lock().unwrap().clone())
}

#[tauri::command]
pub(crate) fn hide_todo_editor(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Arc<ClockState>>,
) -> Result<(), String> {
    if window.label() != "todo-editor" {
        return Err("Only the Todo editor can hide itself".into());
    }
    window.hide().map_err(|error| error.to_string())?;
    *state.todo_editor_request.lock().unwrap() = None;
    Ok(())
}

#[tauri::command]
pub(crate) fn open_settings_folder(state: tauri::State<'_, Arc<ClockState>>) -> Result<(), String> {
    let folder = state
        .settings_path
        .parent()
        .ok_or("Settings folder is unavailable")?;
    fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    std::process::Command::new("explorer.exe")
        .arg(folder)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn hide_settings(app: tauri::AppHandle) -> Result<(), String> {
    app.get_webview_window("settings")
        .ok_or("Settings window is unavailable")?
        .hide()
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn minimize_settings(app: tauri::AppHandle) -> Result<(), String> {
    app.get_webview_window("settings")
        .ok_or("Settings window is unavailable")?
        .minimize()
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn open_release_page(url: Option<String>) {
    if startup::is_packaged() != Ok(false) {
        return;
    }
    let target = url.unwrap_or_else(|| "https://github.com/tbkmax/TopClock/releases/latest".into());
    if target.starts_with("https://github.com/tbkmax/TopClock") {
        #[cfg(windows)]
        {
            let _ = std::process::Command::new("cmd")
                .args(["/c", "start", "", &target])
                .spawn();
        }
    }
}
#[tauri::command]
pub(crate) fn quit(app: tauri::AppHandle) -> Result<(), String> {
    quit_app(&app)
}

pub(crate) fn quit_app(app: &tauri::AppHandle) -> Result<(), String> {
    crate::addons::stop_on_quit(app)?;
    save_current_position(app);
    app.exit(0);
    Ok(())
}
