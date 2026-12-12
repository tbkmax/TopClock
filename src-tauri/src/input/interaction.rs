use crate::{
    addons::runtime as timer,
    state::ClockState,
    windows::{addon_panel, topmost},
};
use std::{
    sync::Arc,
    thread,
    time::{Duration, Instant},
};
use tauri::{Emitter, Manager, WebviewWindow};
use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT},
    UI::{
        Input::KeyboardAndMouse::{
            GetAsyncKeyState, VK_CONTROL, VK_LBUTTON, VK_MBUTTON, VK_MENU, VK_RBUTTON, VK_SHIFT,
            VK_XBUTTON1, VK_XBUTTON2,
        },
        WindowsAndMessaging::{
            GetCursorPos, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect, SetWindowLongPtrW,
            SetWindowPos, GWL_EXSTYLE, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
            SWP_NOZORDER, WS_EX_LAYERED, WS_EX_TRANSPARENT,
        },
    },
};

#[derive(Default)]
struct MenuDismissal {
    buttons: u8,
    was_open: bool,
    foreground: isize,
}

impl MenuDismissal {
    fn update(
        &mut self,
        open: bool,
        buttons: u8,
        outside: bool,
        foreground: isize,
        clock: isize,
        menu: isize,
    ) -> bool {
        let pressed = buttons & !self.buttons != 0;
        let focus_left = self.was_open
            && foreground != 0
            && foreground != self.foreground
            && foreground != clock
            && foreground != menu;
        self.buttons = buttons;
        self.was_open = open;
        self.foreground = foreground;
        open && ((pressed && outside) || focus_left)
    }
}

fn mouse_buttons() -> u8 {
    [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON, VK_XBUTTON1, VK_XBUTTON2]
        .iter()
        .enumerate()
        .fold(0, |mask, (index, key)| {
            // Only the high bit is reliable; the low "pressed since" bit is shared
            // with other processes and must not be used as an event queue.
            mask | ((unsafe { GetAsyncKeyState(*key as i32) } < 0) as u8) << index
        })
}

fn outside_window(
    cursor: POINT,
    position: tauri::PhysicalPosition<i32>,
    size: tauri::PhysicalSize<u32>,
) -> bool {
    let x = i64::from(cursor.x) - i64::from(position.x);
    let y = i64::from(cursor.y) - i64::from(position.y);
    x < 0 || y < 0 || x >= i64::from(size.width) || y >= i64::from(size.height)
}

const INTERACTION_HOLD: Duration = Duration::from_millis(250);
const INTERACTION_RADIUS: i64 = 60;

#[derive(Default)]
struct InteractionActivation {
    key: Option<i32>,
    pressed_at: Option<Instant>,
    blocked_until_release: bool,
}

impl InteractionActivation {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn update(
        &mut self,
        key: i32,
        down: bool,
        mode: &str,
        near: bool,
        editing_topclock: bool,
        now: Instant,
    ) -> bool {
        if !down {
            self.reset();
            return false;
        }
        if self.key != Some(key) || self.pressed_at.is_none() {
            self.key = Some(key);
            self.pressed_at = Some(now);
            self.blocked_until_release = false;
        }
        // An editor with the pointer away from the clock keeps the current
        // press passive. Moving to the clock can still activate a near mode.
        if editing_topclock && !near {
            self.blocked_until_release = true;
        }
        if self.blocked_until_release && !near {
            return false;
        }
        let held = now.duration_since(self.pressed_at.unwrap()) >= INTERACTION_HOLD;
        match mode {
            "immediate" => true,
            "near" => near,
            _ => near || held,
        }
    }
}

fn near_window(
    cursor: POINT,
    position: tauri::PhysicalPosition<i32>,
    size: tauri::PhysicalSize<u32>,
) -> bool {
    let x = i64::from(cursor.x);
    let y = i64::from(cursor.y);
    let left = i64::from(position.x);
    let top = i64::from(position.y);
    let right = left + i64::from(size.width);
    let bottom = top + i64::from(size.height);
    let dx = (left - x).max(x - right).max(0);
    let dy = (top - y).max(y - bottom).max(0);
    dx * dx + dy * dy < INTERACTION_RADIUS * INTERACTION_RADIUS
}

fn window_geometry(hwnd: HWND) -> Option<(tauri::PhysicalPosition<i32>, tauri::PhysicalSize<u32>)> {
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    (unsafe { GetWindowRect(hwnd, &mut rect) } != 0).then(|| {
        (
            tauri::PhysicalPosition::new(rect.left, rect.top),
            tauri::PhysicalSize::new(
                rect.right.saturating_sub(rect.left) as u32,
                rect.bottom.saturating_sub(rect.top) as u32,
            ),
        )
    })
}

fn editing_topclock_window(window: &WebviewWindow, foreground: isize) -> bool {
    foreground != 0
        && ["settings", "todo-editor"].iter().any(|label| {
            window
                .app_handle()
                .get_webview_window(label)
                .and_then(|editor| editor.hwnd().ok())
                .is_some_and(|hwnd| hwnd.0 as isize == foreground)
        })
}

fn pointer_in_visible_panel(window: &WebviewWindow, cursor: POINT) -> bool {
    addon_panel::panel_labels(window.label()).any(|label| {
        window
            .app_handle()
            .get_webview_window(&label)
            .is_some_and(|panel| {
                panel.is_visible().unwrap_or(false)
                    && panel
                        .outer_position()
                        .ok()
                        .zip(panel.outer_size().ok())
                        .is_some_and(|(position, size)| !outside_window(cursor, position, size))
            })
    })
}

pub(crate) fn set_click_through(hwnd: HWND, ignore: bool) {
    unsafe {
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let new_style = if ignore {
            ex_style | (WS_EX_TRANSPARENT as isize) | (WS_EX_LAYERED as isize)
        } else {
            (ex_style & !(WS_EX_TRANSPARENT as isize)) | (WS_EX_LAYERED as isize)
        };
        if new_style != ex_style {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_style);
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                0,
                0,
                0,
                0,
                SWP_FRAMECHANGED | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
            );
        }
    }
}
pub(crate) fn start_monitor(window: WebviewWindow, state: Arc<ClockState>) {
    let hwnd_raw = match window.hwnd() {
        Ok(h) => h.0 as isize,
        Err(error) => {
            eprintln!("Unable to get window handle for monitor: {error}");
            return;
        }
    };
    thread::spawn(move || {
        let hwnd = hwnd_raw as HWND;
        let mut last_active = None;
        let mut last_near = None;
        let mut activation = InteractionActivation::default();
        let mut last_topmost_refresh: Option<Instant> = None;
        let mut menu_dismissal = MenuDismissal::default();

        loop {
            if window
                .app_handle()
                .get_webview_window(window.label())
                .is_none()
            {
                break;
            }
            let (modifier_vk, activation_mode) = {
                let config = state.config.lock().unwrap();
                let key = match config.settings.shortcuts.interaction_modifier.as_str() {
                    "Alt" => VK_MENU as i32,
                    "Shift" => VK_SHIFT as i32,
                    _ => VK_CONTROL as i32,
                };
                (
                    key,
                    config
                        .settings
                        .shortcuts
                        .interaction_activation_mode
                        .clone(),
                )
            };
            timer::normalize_finished_timer(&window, &state);
            timer::normalize_finished_progress_timers(&window, &state);
            if !window.is_visible().unwrap_or(false) {
                addon_panel::sync_for_clock(&window, &state, false);
                crate::notifications::sync_for_clock(&window, &state);
                activation.reset();
                last_active = None;
                menu_dismissal.update(false, mouse_buttons(), false, 0, hwnd_raw, 0);
                last_topmost_refresh = None;
                thread::sleep(Duration::from_millis(30));
                continue;
            }
            let menu_open = state.menu_open.lock().unwrap().contains(window.label());
            let menu_window = menu_open
                .then(|| window.app_handle().get_webview_window("menu"))
                .flatten();
            let menu_visible = menu_window
                .as_ref()
                .is_some_and(|menu| menu.is_visible().unwrap_or(false));
            let palette_visible = window
                .app_handle()
                .get_webview_window("palette")
                .is_some_and(|palette| palette.is_visible().unwrap_or(false));
            if !menu_visible
                && !palette_visible
                && last_topmost_refresh
                    .is_none_or(|last| last.elapsed() >= topmost::REFRESH_INTERVAL)
            {
                // Refresh even if WS_EX_TOPMOST is still set: another topmost
                // window can be above us within the same Z-order band.
                last_topmost_refresh = Some(Instant::now());
                if let Err(error) = topmost::schedule_refresh(&window) {
                    eprintln!("Unable to schedule clock topmost recovery: {error}");
                }
            }
            let buttons = mouse_buttons();
            let foreground = unsafe { GetForegroundWindow() } as isize;
            let mut cursor = POINT { x: 0, y: 0 };
            let cursor_valid = unsafe { GetCursorPos(&mut cursor) } != 0;
            let geometry = window_geometry(hwnd);
            let near_clock = cursor_valid
                && geometry.is_some_and(|(position, size)| near_window(cursor, position, size));
            let in_menu = cursor_valid
                && menu_visible
                && menu_window
                    .as_ref()
                    .and_then(|menu| menu.outer_position().ok().zip(menu.outer_size().ok()))
                    .is_some_and(|(position, size)| !outside_window(cursor, position, size));
            let near_interaction = near_clock
                || in_menu
                || (cursor_valid && pointer_in_visible_panel(&window, cursor))
                || (buttons != 0 && last_active == Some(true));
            let down = unsafe { GetAsyncKeyState(modifier_vk) as u16 & 0x8000 != 0 };
            let active = activation.update(
                modifier_vk,
                down,
                &activation_mode,
                near_interaction,
                editing_topclock_window(&window, foreground),
                Instant::now(),
            );
            addon_panel::sync_for_clock(&window, &state, active);
            crate::notifications::sync_for_clock(&window, &state);
            let menu_geometry = menu_window
                .as_ref()
                .and_then(|menu| menu.outer_position().ok().zip(menu.outer_size().ok()));
            let menu_hwnd = menu_window
                .as_ref()
                .and_then(|menu| menu.hwnd().ok())
                .map_or(0, |handle| handle.0 as isize);
            let outside = cursor_valid
                && menu_geometry
                    .is_some_and(|(position, size)| outside_window(cursor, position, size));
            if menu_dismissal.update(
                menu_visible,
                buttons,
                outside,
                foreground,
                hwnd_raw,
                menu_hwnd,
            ) {
                // The separate menu owns its own surface; outside input only requests close.
                let _ = window.emit_to("menu", "dismiss-menu", ());
            }
            let ignore = !active;

            // Reconcile the actual HWND style on every visible poll. Resizing or
            // showing a webview can change it without changing the modifier;
            // set_click_through only writes when the native bits differ.
            set_click_through(hwnd, ignore);

            if last_active != Some(active) {
                let _ = window.emit_to(window.label(), "ctrl-state", active);
                for label in addon_panel::panel_labels(window.label()) {
                    let _ = window.emit_to(&label, "ctrl-state", active);
                }
                last_active = Some(active);
            }

            if cursor_valid && geometry.is_some() && last_near != Some(near_clock) {
                let _ = window.emit_to(window.label(), "proximity", near_clock);
                last_near = Some(near_clock);
            }

            thread::sleep(Duration::from_millis(30));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WS_POPUP};

    #[test]
    fn activation_modes_work_for_each_modifier_and_allow_near_clock_from_settings() {
        let start = Instant::now();
        for key in [VK_CONTROL, VK_MENU, VK_SHIFT] {
            let key = key as i32;
            let mut activation = InteractionActivation::default();
            assert!(activation.update(key, true, "immediate", false, false, start));
            assert!(!activation.update(key, false, "immediate", false, false, start));

            assert!(!activation.update(key, true, "hold", false, false, start));
            assert!(!activation.update(
                key,
                true,
                "hold",
                false,
                false,
                start + Duration::from_millis(249)
            ));
            assert!(activation.update(
                key,
                true,
                "hold",
                true,
                false,
                start + Duration::from_millis(249)
            ));
            assert!(activation.update(key, true, "hold", false, false, start + INTERACTION_HOLD));
            assert!(!activation.update(key, false, "hold", false, false, start + INTERACTION_HOLD));

            assert!(!activation.update(key, true, "near", false, false, start));
            assert!(activation.update(key, true, "near", true, false, start));
            assert!(!activation.update(key, true, "near", false, false, start));
            assert!(!activation.update(key, false, "near", false, false, start));
        }

        let mut activation = InteractionActivation::default();
        let shift = VK_SHIFT as i32;
        assert!(!activation.update(shift, true, "immediate", false, true, start));
        assert!(!activation.update(
            shift,
            true,
            "immediate",
            false,
            false,
            start + INTERACTION_HOLD
        ));
        assert!(activation.update(shift, true, "near", true, true, start + INTERACTION_HOLD));
        assert!(!activation.update(shift, true, "hold", false, false, start + INTERACTION_HOLD));
        assert!(!activation.update(shift, false, "immediate", false, false, start));
        assert!(activation.update(shift, true, "immediate", false, false, start));
    }

    #[test]
    fn near_window_uses_physical_distance() {
        let position = tauri::PhysicalPosition::new(-500, 100);
        let size = tauri::PhysicalSize::new(100, 50);
        assert!(near_window(POINT { x: -450, y: 160 }, position, size));
        assert!(!near_window(POINT { x: -450, y: 210 }, position, size));
    }

    #[test]
    fn click_through_reconciles_native_style_without_a_modifier_change() {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED,
                class.as_ptr(),
                class.as_ptr(),
                WS_POPUP,
                -30000,
                -30000,
                10,
                10,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        };
        assert!(!hwnd.is_null());
        let (position, size) = window_geometry(hwnd).expect("Win32 window bounds");
        assert!(size.width > 0 && size.height > 0);
        assert!(near_window(
            POINT {
                x: position.x - 59,
                y: position.y
            },
            position,
            size
        ));
        assert!(!near_window(
            POINT {
                x: position.x - 60,
                y: position.y
            },
            position,
            size
        ));
        set_click_through(hwnd, true);
        let intended_style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
        assert_ne!(intended_style & WS_EX_TRANSPARENT as isize, 0);

        // Simulate another window operation clearing the bit while Ctrl stays up.
        unsafe {
            SetWindowLongPtrW(
                hwnd,
                GWL_EXSTYLE,
                intended_style & !(WS_EX_TRANSPARENT as isize),
            )
        };
        set_click_through(hwnd, true);
        assert_eq!(
            unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) },
            intended_style
        );
        set_click_through(hwnd, true);
        assert_eq!(
            unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) },
            intended_style
        );

        unsafe { DestroyWindow(hwnd) };
    }

    #[test]
    fn menu_dismissal_observes_new_outside_presses_without_replaying_held_buttons() {
        let mut monitor = MenuDismissal::default();
        assert!(!monitor.update(false, 2, false, 10, 10, 20)); // Opening right press.
        assert!(!monitor.update(true, 2, true, 10, 10, 20)); // Held while moving outside.
        assert!(!monitor.update(true, 0, true, 10, 10, 20)); // Release is not a click.
        assert!(monitor.update(true, 1, true, 10, 10, 20));
        assert!(!monitor.update(true, 1, true, 10, 10, 20)); // No repeated dismissal.
        assert!(monitor.update(true, 3, true, 10, 10, 20)); // Right while left held.
        assert!(!monitor.update(false, 0, true, 20, 10, 20));
        assert!(!monitor.update(true, 0, false, 10, 10, 20)); // Reopen.
        assert!(!monitor.update(true, 1, false, 10, 10, 20)); // Menu item press.
        for button in [2, 4, 8, 16] {
            monitor.update(true, 0, true, 10, 10, 20);
            assert!(monitor.update(true, button, true, 10, 10, 20));
        }
    }

    #[test]
    fn menu_dismissal_handles_focus_changes_without_requiring_initial_focus() {
        let mut monitor = MenuDismissal::default();
        assert!(!monitor.update(true, 0, false, 10, 10, 20));
        assert!(!monitor.update(true, 0, false, 20, 10, 20)); // Menu gains focus.
        assert!(monitor.update(true, 0, false, 30, 10, 20)); // Alt-tab or short click.
        assert!(!monitor.update(false, 0, false, 30, 10, 20));
        assert!(!monitor.update(true, 0, false, 30, 10, 20));
        assert!(!monitor.update(true, 0, false, 0, 10, 20)); // Transient null foreground.
    }

    #[test]
    fn outside_hit_test_uses_physical_bounds_on_negative_origin_displays() {
        let position = tauri::PhysicalPosition::new(-1920, -200);
        let size = tauri::PhysicalSize::new(300, 150);
        assert!(!outside_window(POINT { x: -1920, y: -200 }, position, size));
        assert!(!outside_window(POINT { x: -1621, y: -51 }, position, size));
        for cursor in [
            POINT { x: -1921, y: -100 },
            POINT { x: -1620, y: -100 },
            POINT { x: -1800, y: -201 },
            POINT { x: -1800, y: -50 },
        ] {
            assert!(outside_window(cursor, position, size));
        }
    }
}
