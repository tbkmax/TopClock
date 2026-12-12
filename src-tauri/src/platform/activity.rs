//! Local Windows presence signals. No keys, pointer positions, or app names are read.
use std::{
    sync::mpsc::{self, Receiver, Sender},
    thread,
};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    System::{
        LibraryLoader::GetModuleHandleW,
        Power::{RegisterPowerSettingNotification, POWERBROADCAST_SETTING},
        RemoteDesktop::{WTSRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION},
        SystemServices::GUID_SESSION_DISPLAY_STATUS,
    },
    UI::{
        Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
        WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, GetWindowLongPtrW,
            RegisterClassW, SetWindowLongPtrW, SystemParametersInfoW, TranslateMessage,
            DEVICE_NOTIFY_WINDOW_HANDLE, GWLP_USERDATA, MSG, PBT_APMSUSPEND,
            PBT_POWERSETTINGCHANGE, SPI_GETSCREENSAVERRUNNING, WM_POWERBROADCAST,
            WM_WTSSESSION_CHANGE, WNDCLASSW, WS_POPUP, WTS_SESSION_LOCK,
        },
    },
};

#[derive(Clone, Copy)]
pub(crate) struct AwayEvent {
    pub(crate) tick_ms: u64,
    pub(crate) epoch_ms: u64,
    pub(crate) reason: &'static str,
}

fn tick_ms() -> u64 {
    unsafe extern "system" {
        fn GetTickCount64() -> u64;
    }
    unsafe { GetTickCount64() }
}

fn epoch_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// Expand LASTINPUTINFO's 32-bit tick relative to the current 64-bit tick.
/// Reject implausible readings instead of accidentally correcting a balance.
pub(crate) fn last_input_tick(now_tick_ms: u64) -> Option<u64> {
    let mut info = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    if unsafe { GetLastInputInfo(&mut info) } == 0 {
        return None;
    }
    expand_last_input_tick(now_tick_ms, info.dwTime)
}

fn expand_last_input_tick(now_tick_ms: u64, last_input_tick32: u32) -> Option<u64> {
    let idle = (now_tick_ms as u32).wrapping_sub(last_input_tick32) as u64;
    (idle <= 7 * 24 * 60 * 60 * 1000).then_some(now_tick_ms.saturating_sub(idle))
}

pub(crate) fn screen_saver_running() -> Option<bool> {
    let mut running: i32 = 0;
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETSCREENSAVERRUNNING,
            0,
            &mut running as *mut _ as *mut _,
            0,
        )
    };
    (ok != 0).then_some(running != 0)
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let sender = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Sender<AwayEvent>;
    let reason = match message {
        WM_WTSSESSION_CHANGE if wparam as u32 == WTS_SESSION_LOCK => Some("lock"),
        WM_POWERBROADCAST if wparam as u32 == PBT_APMSUSPEND => Some("sleep"),
        WM_POWERBROADCAST if wparam as u32 == PBT_POWERSETTINGCHANGE && lparam != 0 => {
            let setting = &*(lparam as *const POWERBROADCAST_SETTING);
            (setting.PowerSetting.data1 == GUID_SESSION_DISPLAY_STATUS.data1
                && setting.PowerSetting.data2 == GUID_SESSION_DISPLAY_STATUS.data2
                && setting.PowerSetting.data3 == GUID_SESSION_DISPLAY_STATUS.data3
                && setting.PowerSetting.data4 == GUID_SESSION_DISPLAY_STATUS.data4
                && setting.DataLength >= 1
                && setting.Data[0] == 0)
                .then_some("display_off")
        }
        _ => None,
    };
    if let (Some(reason), false) = (reason, sender.is_null()) {
        let _ = (*sender).send(AwayEvent {
            tick_ms: tick_ms(),
            epoch_ms: epoch_ms(),
            reason,
        });
    }
    DefWindowProcW(hwnd, message, wparam, lparam)
}

/// A hidden top-level window receives Windows lifecycle messages. Its only
/// output is a timestamp and reason sent to the Counter policy worker.
pub(crate) fn start_away_events() -> Receiver<AwayEvent> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || unsafe {
        let class: Vec<u16> = "TopClockActivity\0".encode_utf16().collect();
        let instance = GetModuleHandleW(std::ptr::null());
        let mut descriptor = WNDCLASSW::default();
        descriptor.lpfnWndProc = Some(window_proc);
        descriptor.hInstance = instance;
        descriptor.lpszClassName = class.as_ptr();
        if RegisterClassW(&descriptor) == 0 {
            return;
        }
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            class.as_ptr(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            instance,
            std::ptr::null(),
        );
        if hwnd.is_null() {
            return;
        }
        let sender = Box::new(sender);
        SetWindowLongPtrW(
            hwnd,
            GWLP_USERDATA,
            (&*sender as *const Sender<AwayEvent>) as isize,
        );
        let _ = WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION);
        let _ = RegisterPowerSettingNotification(
            hwnd as _,
            &GUID_SESSION_DISPLAY_STATUS,
            DEVICE_NOTIFY_WINDOW_HANDLE,
        );
        let mut message = MSG::default();
        while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    });
    receiver
}

#[cfg(test)]
mod tests {
    use super::expand_last_input_tick;

    #[test]
    fn last_input_wrap_and_implausible_timestamp() {
        assert_eq!(
            expand_last_input_tick(0x1_0000_0010, 0xffff_fff0),
            Some(0xffff_fff0)
        );
        assert_eq!(expand_last_input_tick(100_000, 99_000), Some(99_000));
        assert_eq!(expand_last_input_tick(100_000, 100_001), None);
    }
}
