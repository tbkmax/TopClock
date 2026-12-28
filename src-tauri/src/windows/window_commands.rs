use super::aspect_sizing::fit_to_work_area;
use crate::addons::todo::TodoEditorRequest;
use crate::{platform::startup, state::ClockState};
use std::{fs, sync::Arc};
use tauri::{Emitter, Manager};

pub(crate) fn show_settings(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("settings") {
        let shown = window.show().is_ok();
        let _ = window.unminimize();
        if let Some(monitor) = window.current_monitor().ok().flatten()
            .or_else(|| window.primary_monitor().ok().flatten())
        {
            if let (Ok(position), Ok(size)) = (window.outer_position(), window.outer_size()) {
                let (fitted_position, fitted_size) = fit_to_work_area(position, size, monitor.work_area());
                if fitted_size != size {
                    // set_size accepts client size; the fit calculation uses outer bounds.
                    if let Ok(inner) = window.inner_size() {
                        let frame_width = size.width.saturating_sub(inner.width);
                        let frame_height = size.height.saturating_sub(inner.height);
                        let _ = window.set_size(tauri::PhysicalSize::new(
                            fitted_size.width.saturating_sub(frame_width),
                            fitted_size.height.saturating_sub(frame_height),
                        ));
                    }
                }
                if fitted_position != position { let _ = window.set_position(fitted_position); }
            }
        }
        let focused = window.set_focus().is_ok();
        if shown && focused {
            crate::tutorial::report_native_action(app, "open-settings");
        }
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
    project_id: Option<String>,
    edit_future: Option<bool>,
) -> Result<(), String> {
    let task = id
        .as_deref()
        .map(|id| state.todo_db.lock().unwrap().active(id))
        .transpose()?;
    let request = TodoEditorRequest { task, project_id, edit_future: edit_future.unwrap_or(false) };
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
    app.exit(0);
    Ok(())
}
