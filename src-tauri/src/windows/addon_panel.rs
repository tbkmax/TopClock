//! Reusable add-on panels follow their clock; only the clock owns saved position.
use crate::{displays::MonitorBounds, input::interaction::set_click_through, state::ClockState};
use std::sync::Arc;
use tauri::{
    Emitter, LogicalSize, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use windows_sys::Win32::Foundation::HWND;

struct PanelSpec {
    kind: &'static str,
    page: &'static str,
}
const PANELS: &[PanelSpec] = &[PanelSpec {
    kind: "todo",
    page: "windows/addon-panel.html",
}];
const SCREEN_INSET: i32 = 8;
const SIDE_GAP: i32 = 8;

#[derive(Clone, Copy, Default)]
pub(crate) struct PanelLayout {
    pub(crate) anchor_x: Option<f64>,
    pub(crate) anchor_y: Option<f64>,
    pub(crate) upper_y: Option<f64>,
    pub(crate) lower_y: Option<f64>,
    pub(crate) above: bool,
    pub(crate) size_ready: bool,
}

pub(crate) fn panel_label(kind: &str, clock_label: &str) -> String {
    format!("addon-panel-{kind}-{clock_label}")
}

pub(crate) fn panel_labels(clock_label: &str) -> impl Iterator<Item = String> + '_ {
    PANELS
        .iter()
        .map(move |spec| panel_label(spec.kind, clock_label))
}

pub(crate) fn reconcile_for_clock(
    app: &tauri::AppHandle,
    state: &ClockState,
    clock_label: &str,
) -> Result<(), String> {
    for spec in PANELS {
        reconcile_panel(app, state, clock_label, spec)?;
    }
    Ok(())
}

fn reconcile_panel(
    app: &tauri::AppHandle,
    state: &ClockState,
    clock_label: &str,
    spec: &PanelSpec,
) -> Result<(), String> {
    let label = panel_label(spec.kind, clock_label);
    let enabled = state
        .config
        .lock()
        .unwrap()
        .settings
        .addons
        .iter()
        .any(|addon| addon.kind == spec.kind && addon.enabled);
    if !enabled {
        if let Some(panel) = app.get_webview_window(&label) {
            panel.destroy().map_err(|error| error.to_string())?;
        }
        state.panel_layouts.lock().unwrap().remove(&label);
        return Ok(());
    }
    if app.get_webview_window(&label).is_none() {
        state
            .panel_layouts
            .lock()
            .unwrap()
            .entry(label.clone())
            .or_default()
            .size_ready = false;
        let panel = WebviewWindowBuilder::new(app, &label, WebviewUrl::App(spec.page.into()))
            .title("TopClock Add-on Panel")
            .inner_size(1.0, 1.0)
            .resizable(false)
            .maximizable(false)
            .decorations(false)
            .transparent(true)
            .always_on_top(true)
            .skip_taskbar(true)
            .focused(false)
            .focusable(false)
            .visible(false)
            .shadow(false)
            .build()
            .map_err(|error| error.to_string())?;
        if let Ok(hwnd) = panel.hwnd() {
            set_click_through(hwnd.0 as HWND, true);
        }
        if let Some(clock) = app.get_webview_window(clock_label) {
            if let Ok(position) = clock.outer_position() {
                panel
                    .set_position(position)
                    .map_err(|error| error.to_string())?;
            }
            let _ = app.emit_to(clock_label, "addon-panel-needs-anchor", spec.kind);
        }
    }
    Ok(())
}

pub(crate) fn remove_for_clock(app: &tauri::AppHandle, state: &ClockState, clock_label: &str) {
    for label in panel_labels(clock_label) {
        if let Some(panel) = app.get_webview_window(&label) {
            let _ = panel.destroy();
        }
        state.panel_layouts.lock().unwrap().remove(&label);
    }
}

fn fitted_position(
    clock: PhysicalPosition<i32>,
    clock_size: PhysicalSize<u32>,
    panel_size: PhysicalSize<u32>,
    bounds: MonitorBounds,
    layout: PanelLayout,
    scale: f64,
) -> PhysicalPosition<i32> {
    let left = bounds.x + SCREEN_INSET;
    let top = bounds.y + SCREEN_INSET;
    let right = bounds.x + bounds.width as i32 - SCREEN_INSET - panel_size.width as i32;
    let bottom = bounds.y + bounds.height as i32 - SCREEN_INSET - panel_size.height as i32;
    let slot_y = clock.y + (layout.anchor_y.unwrap_or(0.0) * scale).round() as i32;
    let desired_y = if layout.above {
        slot_y - panel_size.height as i32
    } else {
        slot_y
    };
    let upper = layout
        .upper_y
        .map_or(top, |y| clock.y + (y * scale).round() as i32);
    let lower = layout
        .lower_y
        .map_or(bounds.y + bounds.height as i32 - SCREEN_INSET, |y| {
            clock.y + (y * scale).round() as i32
        });
    if desired_y >= top
        && desired_y <= bottom
        && desired_y >= upper
        && desired_y + panel_size.height as i32 <= lower
    {
        let center_x = clock.x + (layout.anchor_x.unwrap_or(0.0) * scale).round() as i32;
        let inline_x = center_x - panel_size.width as i32 / 2;
        return PhysicalPosition::new(inline_x.clamp(left, right.max(left)), desired_y);
    }
    let preferred_right = clock.x + clock_size.width as i32 + SIDE_GAP;
    let preferred_left = clock.x - panel_size.width as i32 - SIDE_GAP;
    let x = if preferred_right <= right {
        preferred_right
    } else if preferred_left >= left {
        preferred_left
    } else {
        preferred_right.clamp(left, right.max(left))
    };
    PhysicalPosition::new(
        x.clamp(left, right.max(left)),
        desired_y.clamp(top, bottom.max(top)),
    )
}

pub(crate) fn sync_for_clock(clock: &WebviewWindow, state: &ClockState, modifier_down: bool) {
    for spec in PANELS {
        sync_panel(clock, state, modifier_down, spec);
    }
}

fn sync_panel(clock: &WebviewWindow, state: &ClockState, modifier_down: bool, spec: &PanelSpec) {
    let app = clock.app_handle();
    let label = panel_label(spec.kind, clock.label());
    let Some(panel) = app.get_webview_window(&label) else {
        return;
    };
    let modifier_only = state
        .config
        .lock()
        .unwrap()
        .settings
        .addons
        .iter()
        .find(|addon| addon.kind == spec.kind && addon.enabled)
        .map(|addon| addon.modifier_only);
    let layout = state.panel_layouts.lock().unwrap().get(&label).copied();
    let desired = modifier_only.is_some_and(|value| !value || modifier_down)
        && layout.is_some_and(|layout| {
            layout.size_ready && layout.anchor_x.is_some() && layout.anchor_y.is_some()
        });
    let visible = panel.is_visible().unwrap_or(false);
    if !desired {
        if visible {
            let _ = app.emit_to(&label, "addon-panel-hidden", ());
            let _ = panel.hide();
        }
        return;
    }
    let Some(bounds) = state
        .active_displays
        .lock()
        .unwrap()
        .values()
        .find(|display| display.label == clock.label())
        .map(|display| display.bounds)
    else {
        return;
    };
    let Some(layout) = layout else { return };
    let (Ok(position), Ok(clock_size), Ok(panel_size), Ok(scale)) = (
        clock.outer_position(),
        clock.outer_size(),
        panel.outer_size(),
        clock.scale_factor(),
    ) else {
        return;
    };
    let target = fitted_position(position, clock_size, panel_size, bounds, layout, scale);
    if panel.outer_position().ok() != Some(target) && panel.set_position(target).is_err() {
        return;
    }
    if let Ok(hwnd) = panel.hwnd() {
        set_click_through(hwnd.0 as HWND, !modifier_down);
    }
    if !visible && panel.show().is_ok() {
        if let Ok(hwnd) = panel.hwnd() {
            set_click_through(hwnd.0 as HWND, !modifier_down);
        }
        let _ = app.emit_to(&label, "ctrl-state", modifier_down);
        let _ = app.emit_to(&label, "addon-panel-shown", ());
    }
}

#[tauri::command]
pub(crate) fn set_addon_panel_anchor(
    window: WebviewWindow,
    state: tauri::State<'_, Arc<ClockState>>,
    kind: String,
    anchor_x: f64,
    anchor_y: f64,
    upper_y: Option<f64>,
    lower_y: Option<f64>,
    placement: String,
) -> Result<(), String> {
    if (window.label() != "main" && !window.label().starts_with("clock-"))
        || !PANELS.iter().any(|spec| spec.kind == kind)
        || !anchor_x.is_finite()
        || anchor_x.abs() > 100_000.0
        || !anchor_y.is_finite()
        || anchor_y.abs() > 100_000.0
        || upper_y.is_some_and(|value| !value.is_finite() || value.abs() > 100_000.0)
        || lower_y.is_some_and(|value| !value.is_finite() || value.abs() > 100_000.0)
        || !matches!(placement.as_str(), "above" | "below")
    {
        return Err("Invalid add-on panel anchor".into());
    }
    let mut layouts = state.panel_layouts.lock().unwrap();
    let layout = layouts
        .entry(panel_label(&kind, window.label()))
        .or_default();
    layout.anchor_x = Some(anchor_x);
    layout.anchor_y = Some(anchor_y);
    layout.upper_y = upper_y;
    layout.lower_y = lower_y;
    layout.above = placement == "above";
    Ok(())
}

#[tauri::command]
pub(crate) fn set_addon_panel_size(
    window: WebviewWindow,
    state: tauri::State<'_, Arc<ClockState>>,
    width: u32,
    height: u32,
) -> Result<(), String> {
    let clock_label = PANELS
        .iter()
        .find_map(|spec| {
            window
                .label()
                .strip_prefix(&format!("addon-panel-{}-", spec.kind))
        })
        .ok_or("Not a registered add-on panel")?;
    if width == 0 || height == 0 || width > 5000 || height > 5000 {
        return Err("Invalid add-on panel size".into());
    }
    let bounds = state
        .active_displays
        .lock()
        .unwrap()
        .values()
        .find(|display| display.label == clock_label)
        .map(|display| display.bounds)
        .ok_or("Clock display is unavailable")?;
    let scale = window.scale_factor().map_err(|error| error.to_string())?;
    let max_width = ((bounds.width as f64 - 2.0 * SCREEN_INSET as f64) / scale)
        .floor()
        .max(1.0) as u32;
    let max_height = ((bounds.height as f64 - 2.0 * SCREEN_INSET as f64) / scale)
        .floor()
        .max(1.0) as u32;
    window
        .set_size(LogicalSize::new(
            width.min(max_width),
            height.min(max_height),
        ))
        .map_err(|error| error.to_string())?;
    state
        .panel_layouts
        .lock()
        .unwrap()
        .entry(window.label().to_owned())
        .or_default()
        .size_ready = true;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_flips_and_clamps_without_moving_its_clock() {
        let bounds = MonitorBounds {
            x: 0,
            y: 0,
            width: 1000,
            height: 700,
        };
        let clock_size = PhysicalSize::new(150, 80);
        let panel_size = PhysicalSize::new(280, 200);
        let right_clock = PhysicalPosition::new(820, 30);
        let above = PanelLayout {
            anchor_x: Some(75.0),
            anchor_y: Some(0.0),
            above: true,
            size_ready: true,
            ..Default::default()
        };
        assert_eq!(
            fitted_position(right_clock, clock_size, panel_size, bounds, above, 1.0),
            PhysicalPosition::new(532, 8)
        );
        let left_clock = PhysicalPosition::new(15, 650);
        let below = PanelLayout {
            anchor_x: Some(75.0),
            anchor_y: Some(80.0),
            above: false,
            size_ready: true,
            ..Default::default()
        };
        assert_eq!(
            fitted_position(left_clock, clock_size, panel_size, bounds, below, 1.0),
            PhysicalPosition::new(173, 492)
        );
    }

    #[test]
    fn panel_uses_the_inline_slot_until_an_addon_blocks_it() {
        let bounds = MonitorBounds {
            x: 0,
            y: 0,
            width: 1000,
            height: 700,
        };
        let clock = PhysicalPosition::new(300, 200);
        let clock_size = PhysicalSize::new(150, 80);
        let panel_size = PhysicalSize::new(280, 100);
        let clear = PanelLayout {
            anchor_x: Some(75.0),
            anchor_y: Some(80.0),
            above: false,
            size_ready: true,
            ..Default::default()
        };
        assert_eq!(
            fitted_position(clock, clock_size, panel_size, bounds, clear, 1.0),
            PhysicalPosition::new(235, 280)
        );
        let blocked = PanelLayout {
            lower_y: Some(120.0),
            ..clear
        };
        assert_eq!(
            fitted_position(clock, clock_size, panel_size, bounds, blocked, 1.0),
            PhysicalPosition::new(458, 280)
        );
    }
}
