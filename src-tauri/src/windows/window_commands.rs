use crate::addons::todo::TodoEditorRequest;
use crate::{platform::startup, state::ClockState};
use std::{fs, sync::Arc};
use tauri::{Emitter, Manager, PhysicalPosition, PhysicalRect, PhysicalSize};

fn fit_to_work_area(
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    work: &PhysicalRect<i32, u32>,
) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let size = PhysicalSize::new(size.width.min(work.size.width), size.height.min(work.size.height));
    let max_x = work.position.x + (work.size.width - size.width) as i32;
    let max_y = work.position.y + (work.size.height - size.height) as i32;
    let position = PhysicalPosition::new(
        position.x.clamp(work.position.x, max_x),
        position.y.clamp(work.position.y, max_y),
    );
    (position, size)
}

pub(crate) fn show_settings(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("settings") {
        let shown = window.show().is_ok();
        let _ = window.unminimize();
        if let Some(monitor) = window.current_monitor().ok().flatten()
            .or_else(|| window.primary_monitor().ok().flatten())
        {
            if let (Ok(position), Ok(size)) = (window.outer_position(), window.outer_size()) {
                let (fitted_position, fitted_size) = fit_to_work_area(position, size, monitor.work_area());
                if fitted_size != size { let _ = window.set_size(fitted_size); }
                if fitted_position != position { let _ = window.set_position(fitted_position); }
            }
        }
        let focused = window.set_focus().is_ok();
        if shown && focused {
            crate::tutorial::report_native_action(app, "open-settings");
        }
    }
}

#[cfg(test)]
mod settings_window_tests {
    use super::*;

    #[test]
    fn settings_fits_small_and_negative_origin_work_areas() {
        let work = PhysicalRect { position: PhysicalPosition::new(-1024, 0), size: PhysicalSize::new(1024, 720) };
        assert_eq!(fit_to_work_area(PhysicalPosition::new(-900, 60), PhysicalSize::new(1280, 700), &work),
            (PhysicalPosition::new(-1024, 20), PhysicalSize::new(1024, 700)));
        assert_eq!(fit_to_work_area(PhysicalPosition::new(-800, 50), PhysicalSize::new(760, 600), &work),
            (PhysicalPosition::new(-800, 50), PhysicalSize::new(760, 600)));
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
) -> Result<(), String> {
    let task = id
        .as_deref()
        .map(|id| state.todo_db.lock().unwrap().active(id))
        .transpose()?;
    let request = TodoEditorRequest { task, project_id };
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
