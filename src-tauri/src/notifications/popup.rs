use super::Notice;
use crate::{input::interaction::set_click_through, state::ClockState};
use tauri::{
    Emitter, Manager, PhysicalPosition, PhysicalRect, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use windows_sys::Win32::Foundation::HWND;

struct PopupSpec {
    kind: &'static str,
    width: u32,
    height: u32,
}
const POPUP_SPECS: &[PopupSpec] = &[
    PopupSpec {
        kind: "timer",
        width: 460,
        height: 234,
    },
    PopupSpec {
        kind: "counter",
        width: 460,
        height: 300,
    },
    PopupSpec {
        kind: "todo_batch",
        width: 460,
        height: 280,
    },
];
fn popup_size(kind: &str) -> (u32, u32) {
    POPUP_SPECS
        .iter()
        .find(|spec| spec.kind == kind)
        .map(|spec| (spec.width, spec.height))
        .unwrap_or((460, 210))
}
const POPUP_EDGE_INSET: i32 = 8;
const POPUP_RIGHT_INSET: i32 = 24;
const POPUP_BOTTOM_INSET: i32 = 48;

pub(crate) fn popup_label(clock_label: &str) -> String {
    format!("notification-{clock_label}")
}

pub(super) fn popup_position(
    popup_size: PhysicalSize<u32>,
    work: &PhysicalRect<i32, u32>,
) -> PhysicalPosition<i32> {
    let left = work.position.x + POPUP_EDGE_INSET;
    let top = work.position.y + POPUP_EDGE_INSET;
    let right = work.position.x + work.size.width as i32 - popup_size.width as i32;
    let bottom = work.position.y + work.size.height as i32 - popup_size.height as i32;
    PhysicalPosition::new(
        (right - POPUP_RIGHT_INSET).clamp(left, right.max(left)),
        (bottom - POPUP_BOTTOM_INSET).clamp(top, bottom.max(top)),
    )
}
pub(super) fn show_on_clock_displays(
    app: &tauri::AppHandle,
    notice: &Notice,
) -> Result<bool, String> {
    let mut shown = false;
    let (width, height) = popup_size(&notice.kind);
    for (label, clock) in app.webview_windows() {
        if label != "main" && !label.starts_with("clock-") {
            continue;
        }
        if !clock.is_visible().unwrap_or(false) {
            continue;
        }
        let Some(monitor) = clock.current_monitor().map_err(|e| e.to_string())? else {
            continue;
        };
        let popup_label = popup_label(&label);
        let popup = if let Some(existing) = app.get_webview_window(&popup_label) {
            existing
        } else {
            WebviewWindowBuilder::new(
                app,
                &popup_label,
                WebviewUrl::App("windows/notification.html".into()),
            )
            .title("TopClock Notification")
            .inner_size(width as f64, height as f64)
            .resizable(false)
            .maximizable(false)
            .decorations(false)
            .transparent(true)
            .always_on_top(true)
            .skip_taskbar(true)
            .focused(false)
            .visible(false)
            .shadow(false)
            .build()
            .map_err(|e| e.to_string())?
        };
        if let Ok(hwnd) = popup.hwnd() {
            set_click_through(hwnd.0 as HWND, false);
        }
        // Move to the clock monitor before sizing so Windows applies that monitor's DPI.
        popup
            .set_position(clock.outer_position().map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        let scale = popup.scale_factor().map_err(|e| e.to_string())?;
        let work = monitor.work_area();
        let max_width = ((work.size.width as i32 - 2 * POPUP_EDGE_INSET).max(1) as f64 / scale)
            .floor()
            .max(1.0);
        let max_height = ((work.size.height as i32 - 2 * POPUP_EDGE_INSET).max(1) as f64 / scale)
            .floor()
            .max(1.0);
        popup
            .set_size(tauri::LogicalSize::new(
                (width as f64).min(max_width),
                (height as f64).min(max_height),
            ))
            .map_err(|e| e.to_string())?;
        let size = popup.outer_size().map_err(|e| e.to_string())?;
        let position = popup_position(size, monitor.work_area());
        popup.set_position(position).map_err(|e| e.to_string())?;
        popup.show().map_err(|e| e.to_string())?;
        // Showing WebView2 can reset HWND styles; keep ordinary click input enabled.
        if let Ok(hwnd) = popup.hwnd() {
            set_click_through(hwnd.0 as HWND, false);
        }
        let _ = app.emit_to(&popup_label, "notification-show", notice);
        shown = true;
    }
    Ok(shown)
}

pub(crate) fn sync_for_clock(clock: &WebviewWindow, state: &ClockState) {
    let app = clock.app_handle();
    let Some(popup) = app.get_webview_window(&popup_label(clock.label())) else {
        return;
    };
    if !clock.is_visible().unwrap_or(false) {
        let _ = popup.hide();
        return;
    }
    let (Ok(Some(monitor)), Ok(popup_size)) = (clock.current_monitor(), popup.outer_size()) else {
        return;
    };
    let position = popup_position(popup_size, monitor.work_area());
    if popup.outer_position().ok() != Some(position) {
        let _ = popup.set_position(position);
    }
    if let Ok(hwnd) = popup.hwnd() {
        set_click_through(hwnd.0 as HWND, false);
    }
    if !popup.is_visible().unwrap_or(false) {
        let notice = state
            .notifications
            .lock()
            .unwrap()
            .active_notice()
            .ok()
            .flatten();
        if let Some(notice) = notice {
            if popup.show().is_ok() {
                if let Ok(hwnd) = popup.hwnd() {
                    set_click_through(hwnd.0 as HWND, false);
                }
                let _ = app.emit_to(popup.label(), "notification-show", notice);
            }
        }
    }
}

pub(crate) fn remove_for_clock(app: &tauri::AppHandle, clock_label: &str) {
    if let Some(popup) = app.get_webview_window(&popup_label(clock_label)) {
        let _ = popup.destroy();
    }
}

pub(super) fn hide_popups(app: &tauri::AppHandle) {
    for (label, popup) in app.webview_windows() {
        if label.starts_with("notification-") {
            let _ = popup.hide();
        }
    }
}
