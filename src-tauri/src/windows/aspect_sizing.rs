//! Settings window geometry. All calculations use physical outer-window pixels.
use std::io;
use tauri::{PhysicalPosition, PhysicalRect, PhysicalSize, WebviewWindow};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
    Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST},
    UI::{
        HiDpi::GetDpiForWindow,
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
        WindowsAndMessaging::{
            MINMAXINFO, WMSZ_BOTTOM, WMSZ_BOTTOMLEFT, WMSZ_BOTTOMRIGHT, WMSZ_LEFT, WMSZ_RIGHT,
            WMSZ_TOP, WMSZ_TOPLEFT, WMSZ_TOPRIGHT, WM_GETMINMAXINFO, WM_NCDESTROY, WM_SIZING,
        },
    },
};

const RATIO_WIDTH: i64 = 64;
const RATIO_HEIGHT: i64 = 35;
const MIN_LOGICAL_WIDTH: i64 = 768;
const SUBCLASS_ID: usize = 1;

fn height_for_width(width: i64) -> i64 {
    (width * RATIO_HEIGHT + RATIO_WIDTH / 2) / RATIO_WIDTH
}

fn width_for_height(height: i64) -> i64 {
    (height * RATIO_WIDTH + RATIO_HEIGHT / 2) / RATIO_HEIGHT
}

fn width_for_corner(width: i64, height: i64) -> i64 {
    // Project the dragged corner onto the ratio line. The result changes
    // continuously as either pointer axis moves, without switching drivers.
    let denominator = RATIO_WIDTH * RATIO_WIDTH + RATIO_HEIGHT * RATIO_HEIGHT;
    ((width * RATIO_WIDTH + height * RATIO_HEIGHT) * RATIO_WIDTH + denominator / 2) / denominator
}

fn fitted_size(size: PhysicalSize<u32>, bounds: PhysicalSize<u32>) -> PhysicalSize<u32> {
    let width = i64::from(size.width)
        .min(i64::from(bounds.width))
        .min(i64::from(size.height) * RATIO_WIDTH / RATIO_HEIGHT)
        .min(i64::from(bounds.height) * RATIO_WIDTH / RATIO_HEIGHT)
        .max(1);
    PhysicalSize::new(width as u32, height_for_width(width).max(1) as u32)
}

pub(crate) fn fit_to_work_area(
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    work: &PhysicalRect<i32, u32>,
) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let size = fitted_size(size, work.size);
    let max_x = i64::from(work.position.x) + i64::from(work.size.width - size.width);
    let max_y = i64::from(work.position.y) + i64::from(work.size.height - size.height);
    let position = PhysicalPosition::new(
        i64::from(position.x).clamp(i64::from(work.position.x), max_x) as i32,
        i64::from(position.y).clamp(i64::from(work.position.y), max_y) as i32,
    );
    (position, size)
}

// Tauri's undecorated window still supplies the standard Windows sizing border.
// Install the subclass on that window's owning UI thread, as required by Win32.
pub(crate) fn install(window: &WebviewWindow) -> tauri::Result<()> {
    let settings = window.clone();
    window.run_on_main_thread(move || {
        let result = settings
            .hwnd()
            .map_err(io::Error::other)
            .and_then(|handle| {
                let hwnd = handle.0 as HWND;
                if unsafe { SetWindowSubclass(hwnd, Some(settings_proc), SUBCLASS_ID, 0) } == 0 {
                    Err(io::Error::last_os_error())
                } else {
                    Ok(())
                }
            });
        if let Err(error) = result {
            eprintln!("Unable to constrain Settings resizing: {error}");
        }
    })
}

fn minimum_width(hwnd: HWND) -> i64 {
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
    let preferred = (MIN_LOGICAL_WIDTH * i64::from(dpi) + 95) / 96;
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    if monitor.is_null() {
        return preferred;
    }
    let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
        return preferred;
    }
    let work_width = i64::from(info.rcWork.right - info.rcWork.left);
    let work_height = i64::from(info.rcWork.bottom - info.rcWork.top);
    preferred
        .min(work_width)
        .min(work_height * RATIO_WIDTH / RATIO_HEIGHT)
        .max(1)
}

fn constrain_drag(rect: &mut RECT, edge: u32, min_width: i64) {
    let proposed_width = i64::from(rect.right) - i64::from(rect.left);
    let proposed_height = i64::from(rect.bottom) - i64::from(rect.top);
    let from_left = matches!(edge, WMSZ_LEFT | WMSZ_TOPLEFT | WMSZ_BOTTOMLEFT);
    let from_top = matches!(edge, WMSZ_TOP | WMSZ_TOPLEFT | WMSZ_TOPRIGHT);
    let horizontal = matches!(edge, WMSZ_LEFT | WMSZ_RIGHT);
    let corner = matches!(
        edge,
        WMSZ_TOPLEFT | WMSZ_TOPRIGHT | WMSZ_BOTTOMLEFT | WMSZ_BOTTOMRIGHT
    );
    let vertical = matches!(edge, WMSZ_TOP | WMSZ_BOTTOM);
    let width = if horizontal {
        proposed_width
    } else if vertical {
        width_for_height(proposed_height)
    } else if corner {
        width_for_corner(proposed_width, proposed_height)
    } else {
        return;
    }
    .max(min_width);
    let height = height_for_width(width);
    if from_left {
        rect.left = (i64::from(rect.right) - width) as i32;
    } else {
        rect.right = (i64::from(rect.left) + width) as i32;
    }
    if from_top {
        rect.top = (i64::from(rect.bottom) - height) as i32;
    } else {
        rect.bottom = (i64::from(rect.top) + height) as i32;
    }
}

unsafe extern "system" fn settings_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _subclass_id: usize,
    _ref_data: usize,
) -> LRESULT {
    match message {
        WM_GETMINMAXINFO if lparam != 0 => {
            let result = unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
            let info = unsafe { &mut *(lparam as *mut MINMAXINFO) };
            let width = minimum_width(hwnd);
            info.ptMinTrackSize.x = width as i32;
            info.ptMinTrackSize.y = height_for_width(width) as i32;
            result
        }
        WM_SIZING if lparam != 0 => {
            let rect = unsafe { &mut *(lparam as *mut RECT) };
            constrain_drag(rect, wparam as u32, minimum_width(hwnd));
            1
        }
        WM_NCDESTROY => {
            let result = unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
            unsafe { RemoveWindowSubclass(hwnd, Some(settings_proc), SUBCLASS_ID) };
            result
        }
        _ => unsafe { DefSubclassProc(hwnd, message, wparam, lparam) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, SendMessageW, WS_POPUP,
    };

    #[test]
    fn work_area_fit_preserves_ratio_and_position() {
        let work = PhysicalRect {
            position: PhysicalPosition::new(-1024, 0),
            size: PhysicalSize::new(1024, 720),
        };
        assert_eq!(
            fit_to_work_area(
                PhysicalPosition::new(-900, 60),
                PhysicalSize::new(1280, 700),
                &work
            ),
            (
                PhysicalPosition::new(-1024, 60),
                PhysicalSize::new(1024, 560)
            )
        );
        assert_eq!(
            fit_to_work_area(
                PhysicalPosition::new(-800, 50),
                PhysicalSize::new(768, 420),
                &work
            ),
            (PhysicalPosition::new(-800, 50), PhysicalSize::new(768, 420))
        );
        let short = PhysicalRect {
            position: PhysicalPosition::new(0, 0),
            size: PhysicalSize::new(1024, 500),
        };
        assert_eq!(
            fit_to_work_area(
                PhysicalPosition::new(100, 50),
                PhysicalSize::new(1280, 700),
                &short
            )
            .1,
            PhysicalSize::new(914, 500)
        );
    }

    #[test]
    fn each_drag_direction_keeps_the_anchored_edges() {
        for edge in [
            WMSZ_LEFT,
            WMSZ_RIGHT,
            WMSZ_TOP,
            WMSZ_BOTTOM,
            WMSZ_TOPLEFT,
            WMSZ_TOPRIGHT,
            WMSZ_BOTTOMLEFT,
            WMSZ_BOTTOMRIGHT,
        ] {
            let mut next = RECT {
                left: 80,
                top: 80,
                right: 1400,
                bottom: 820,
            };
            constrain_drag(&mut next, edge, 768);
            let width = next.right - next.left;
            let height = next.bottom - next.top;
            assert!(
                (i64::from(width) * RATIO_HEIGHT - i64::from(height) * RATIO_WIDTH).abs() <= 32
            );
            if matches!(edge, WMSZ_LEFT | WMSZ_TOPLEFT | WMSZ_BOTTOMLEFT) {
                assert_eq!(next.right, 1400);
            }
            if matches!(edge, WMSZ_RIGHT | WMSZ_TOPRIGHT | WMSZ_BOTTOMRIGHT) {
                assert_eq!(next.left, 80);
            }
            if matches!(edge, WMSZ_TOP | WMSZ_TOPLEFT | WMSZ_TOPRIGHT) {
                assert_eq!(next.bottom, 820);
            }
            if matches!(edge, WMSZ_BOTTOM | WMSZ_BOTTOMLEFT | WMSZ_BOTTOMRIGHT) {
                assert_eq!(next.top, 80);
            }
        }
    }

    #[test]
    fn corner_resize_changes_smoothly_with_both_pointer_axes() {
        let mut last_width = 0;
        for step in 0..20 {
            let mut rect = RECT {
                left: 100,
                top: 100,
                right: 1500 + step,
                bottom: 820 + step,
            };
            constrain_drag(&mut rect, WMSZ_BOTTOMRIGHT, 768);
            let width = rect.right - rect.left;
            if step > 0 {
                assert!(width >= last_width && width - last_width <= 2);
            }
            last_width = width;
        }
        let mut vertical_only = RECT {
            left: 100,
            top: 100,
            right: 1500,
            bottom: 850,
        };
        constrain_drag(&mut vertical_only, WMSZ_BOTTOMRIGHT, 768);
        assert!(vertical_only.right - vertical_only.left > 1372);
    }

    #[test]
    fn win32_subclass_adjusts_a_live_sizing_message() {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let hwnd = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                class.as_ptr(),
                WS_POPUP,
                100,
                100,
                1280,
                700,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        };
        assert!(!hwnd.is_null(), "{}", io::Error::last_os_error());
        assert_ne!(
            unsafe { SetWindowSubclass(hwnd, Some(settings_proc), SUBCLASS_ID, 0) },
            0
        );
        let mut proposed = RECT {
            left: 100,
            top: 100,
            right: 1500,
            bottom: 800,
        };
        let handled = unsafe {
            SendMessageW(
                hwnd,
                WM_SIZING,
                WMSZ_RIGHT as usize,
                &mut proposed as *mut RECT as isize,
            )
        };
        assert_eq!(handled, 1);
        assert_eq!(proposed.left, 100);
        assert_eq!(proposed.top, 100);
        assert_eq!(proposed.right, 1500);
        assert_eq!(proposed.bottom, 866);
        let mut previous_width = 0;
        for step in 0..8 {
            let mut corner = RECT {
                left: 100,
                top: 100,
                right: 1500 + step,
                bottom: 820 + step,
            };
            let handled = unsafe {
                SendMessageW(
                    hwnd,
                    WM_SIZING,
                    WMSZ_BOTTOMRIGHT as usize,
                    &mut corner as *mut RECT as isize,
                )
            };
            assert_eq!(handled, 1);
            let width = corner.right - corner.left;
            if step > 0 {
                assert!(width >= previous_width && width - previous_width <= 2);
            }
            previous_width = width;
        }
        assert_ne!(unsafe { DestroyWindow(hwnd) }, 0);
    }
}
