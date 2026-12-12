//! Shared notification storage and delivery. Add-ons publish typed messages here;
//! popup windows are presentation only and never own the authoritative state.
use crate::{
    config::{model::NotificationSettings, store::save_config},
    input::interaction::set_click_through,
    state::ClockState,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::{
    path::Path,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex,
    },
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{
    Emitter, Manager, PhysicalPosition, PhysicalRect, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use uuid::Uuid;
use windows_sys::Win32::Foundation::HWND;

struct PopupSpec {
    kind: &'static str,
    width: u32,
    height: u32,
}
const POPUP_SPECS: &[PopupSpec] = &[PopupSpec {
    kind: "timer",
    width: 460,
    height: 234,
}, PopupSpec { kind: "counter", width: 460, height: 300 }];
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

fn popup_position(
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
static LAST_TICK_SECOND: AtomicU64 = AtomicU64::new(0);
static SOUND_LOCK: Mutex<()> = Mutex::new(());

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

#[derive(Clone, Serialize)]
pub(crate) struct Notice {
    id: String,
    kind: String,
    message_key: String,
    created_at_ms: i64,
    due_at_ms: i64,
    delivered_at_ms: Option<i64>,
    read_at_ms: Option<i64>,
    acknowledged_at_ms: Option<i64>,
    requires_ack: bool,
    mode: String,
    sound: String,
    test: bool,
}

fn row_notice(row: &rusqlite::Row<'_>) -> rusqlite::Result<Notice> {
    Ok(Notice {
        id: row.get(0)?,
        kind: row.get(1)?,
        message_key: row.get(2)?,
        created_at_ms: row.get(3)?,
        due_at_ms: row.get(4)?,
        delivered_at_ms: row.get(5)?,
        read_at_ms: row.get(6)?,
        acknowledged_at_ms: row.get(7)?,
        requires_ack: row.get(8)?,
        mode: row.get(9)?,
        sound: row.get(10)?,
        test: row.get(11)?,
    })
}

const SELECT: &str = "SELECT id,kind,message_key,created_at_ms,due_at_ms,delivered_at_ms,read_at_ms,acknowledged_at_ms,requires_ack,mode,sound,test FROM notifications";

pub(crate) struct NotificationDb {
    connection: Connection,
}

impl NotificationDb {
    pub(crate) fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let connection = Connection::open(path).map_err(|e| e.to_string())?;
        connection.execute_batch("CREATE TABLE IF NOT EXISTS notifications (
            id TEXT PRIMARY KEY, kind TEXT NOT NULL, message_key TEXT NOT NULL,
            created_at_ms INTEGER NOT NULL, due_at_ms INTEGER NOT NULL,
            delivered_at_ms INTEGER, read_at_ms INTEGER, acknowledged_at_ms INTEGER,
            requires_ack INTEGER NOT NULL, mode TEXT NOT NULL, sound TEXT NOT NULL,
            test INTEGER NOT NULL DEFAULT 0
        ); CREATE INDEX IF NOT EXISTS notifications_due ON notifications(delivered_at_ms,due_at_ms);")
            .map_err(|e| e.to_string())?;
        // A prior process cannot still be waiting for an AFK response.
        connection.execute("UPDATE notifications SET message_key='notifications.counterAfkCanceled', acknowledged_at_ms=COALESCE(acknowledged_at_ms,created_at_ms), read_at_ms=COALESCE(read_at_ms,created_at_ms) WHERE kind='counter' AND message_key='notifications.counterAfkPrompt' AND acknowledged_at_ms IS NULL", [])
            .map_err(|e| e.to_string())?;
        Ok(Self { connection })
    }

    fn insert(&mut self, notice: &Notice) -> Result<(), String> {
        self.connection
            .execute(
            "INSERT OR IGNORE INTO notifications VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
                params![
                    notice.id,
                    notice.kind,
                    notice.message_key,
                    notice.created_at_ms,
                    notice.due_at_ms,
                    notice.delivered_at_ms,
                    notice.read_at_ms,
                    notice.acknowledged_at_ms,
                    notice.requires_ack,
                    notice.mode,
                    notice.sound,
                    notice.test
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    fn list(&self) -> Result<Vec<Notice>, String> {
        let mut statement = self.connection.prepare(&format!("{SELECT} WHERE due_at_ms<=?1 OR delivered_at_ms IS NOT NULL ORDER BY COALESCE(delivered_at_ms,created_at_ms) DESC, id DESC LIMIT 500"))
            .map_err(|e| e.to_string())?;
        let notices = statement
            .query_map([now_ms()], row_notice)
            .map_err(|e| e.to_string())?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|e| e.to_string())?;
        Ok(notices)
    }

    fn get(&self, id: &str) -> Result<Option<Notice>, String> {
        self.connection
            .query_row(&format!("{SELECT} WHERE id=?1"), [id], row_notice)
            .optional()
            .map_err(|e| e.to_string())
    }

    fn next_due(&self, now: i64) -> Result<Option<Notice>, String> {
        self.connection.query_row(&format!("{SELECT} WHERE delivered_at_ms IS NULL AND acknowledged_at_ms IS NULL AND due_at_ms<=?1 ORDER BY due_at_ms,id LIMIT 1"),
            [now], row_notice).optional().map_err(|e| e.to_string())
    }

    fn delivered(&mut self, id: &str, read: bool) -> Result<(), String> {
        let now = now_ms();
        self.connection.execute("UPDATE notifications SET delivered_at_ms=?2,read_at_ms=CASE WHEN ?3 THEN ?2 ELSE read_at_ms END WHERE id=?1 AND delivered_at_ms IS NULL",
            params![id, now, read]).map_err(|e| e.to_string())?;
        Ok(())
    }

    fn read(&mut self, id: &str) -> Result<(), String> {
        self.connection
            .execute(
                "UPDATE notifications SET read_at_ms=COALESCE(read_at_ms,?2) WHERE id=?1",
                params![id, now_ms()],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    fn delete(&mut self, id: &str) -> Result<(), String> {
        let tx = self.connection.transaction().map_err(|e| e.to_string())?;
        let kind: Option<String> = tx
            .query_row("SELECT kind FROM notifications WHERE id=?1", [id], |row| {
                row.get(0)
            })
            .optional()
            .map_err(|e| e.to_string())?;
        if kind.as_deref() == Some("timer") {
            // Timer's only deferred records today are snoozes. Delete every
            // unacknowledged snooze, whether queued or already showing.
            tx.execute(
                "DELETE FROM notifications WHERE id=?1 OR (kind='timer' AND acknowledged_at_ms IS NULL AND due_at_ms>created_at_ms)",
                [id],
            )
            .map_err(|e| e.to_string())?;
        } else {
            tx.execute("DELETE FROM notifications WHERE id=?1", [id])
                .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())
    }

    fn clear_all(&mut self) -> Result<(), String> {
        self.connection
            .execute("DELETE FROM notifications", [])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    fn acknowledge(&mut self, id: &str, snooze: Option<Notice>) -> Result<(), String> {
        let tx = self.connection.transaction().map_err(|e| e.to_string())?;
        let updated = tx.execute("UPDATE notifications SET acknowledged_at_ms=?2,read_at_ms=COALESCE(read_at_ms,?2) WHERE id=?1 AND acknowledged_at_ms IS NULL",
            params![id, now_ms()]).map_err(|e| e.to_string())?;
        if updated == 1 {
            if let Some(next) = snooze {
                tx.execute(
                    "INSERT INTO notifications VALUES (?1,?2,?3,?4,?5,NULL,NULL,NULL,?6,?7,?8,?9)",
                    params![
                        next.id,
                        next.kind,
                        next.message_key,
                        next.created_at_ms,
                        next.due_at_ms,
                        next.requires_ack,
                        next.mode,
                        next.sound,
                        next.test
                    ],
                )
                .map_err(|e| e.to_string())?;
            }
        }
        tx.commit().map_err(|e| e.to_string())
    }

    fn finish_notice(&mut self, id: &str, message_key: Option<&str>) -> Result<(), String> {
        self.connection.execute("UPDATE notifications SET message_key=COALESCE(?2,message_key), acknowledged_at_ms=COALESCE(acknowledged_at_ms,?3), read_at_ms=COALESCE(read_at_ms,?3) WHERE id=?1",
            params![id, message_key, now_ms()]).map_err(|e| e.to_string())?;
        Ok(())
    }

    fn prune(&mut self, retention: u64) -> Result<bool, String> {
        if retention == 0 {
            return Ok(false);
        }
        let cutoff = now_ms().saturating_sub((retention * 1000) as i64);
        let deleted = self.connection.execute("DELETE FROM notifications WHERE read_at_ms IS NOT NULL AND read_at_ms<=?1 AND (requires_ack=0 OR acknowledged_at_ms IS NOT NULL)", [cutoff])
            .map_err(|e| e.to_string())?;
        Ok(deleted > 0)
    }
}

fn preference(settings: &NotificationSettings, kind: &str) -> (String, String, bool) {
    let addon = settings.addons.get(kind).cloned().unwrap_or_default();
    (
        if settings.force_mode || addon.mode == "inherit" {
            settings.mode.clone()
        } else {
            addon.mode
        },
        if settings.force_sound || addon.sound == "inherit" {
            settings.sound.clone()
        } else {
            addon.sound
        },
        addon.always_read,
    )
}

fn new_notice(
    settings: &NotificationSettings,
    kind: &str,
    message_key: &str,
    due: i64,
    requires_ack: bool,
    test: bool,
) -> Notice {
    let (mode, sound, always_read) = preference(settings, kind);
    let now = now_ms();
    Notice {
        id: Uuid::new_v4().to_string(),
        kind: kind.into(),
        message_key: message_key.into(),
        created_at_ms: now,
        due_at_ms: due,
        delivered_at_ms: None,
        read_at_ms: always_read.then_some(now),
        acknowledged_at_ms: None,
        requires_ack,
        mode,
        sound,
        test,
    }
}

/// The kind and message key are registered by native add-on code, never supplied by a webview.
pub(crate) fn publish(
    app: &tauri::AppHandle,
    state: &Arc<ClockState>,
    kind: &str,
    message_key: &str,
    requires_ack: bool,
    test: bool,
) -> Result<(), String> {
    publish_record(
        app,
        state,
        Uuid::new_v4().to_string(),
        kind,
        message_key,
        requires_ack,
        test,
        false,
    )
}

pub(crate) fn publish_with_id(
    app: &tauri::AppHandle,
    state: &Arc<ClockState>,
    id: String,
    kind: &str,
    message_key: &str,
    requires_ack: bool,
    test: bool,
) -> Result<(), String> {
    publish_record(app, state, id, kind, message_key, requires_ack, test, true)
}

/// Show a time-sensitive add-on question through the shared popup and inbox.
/// A visible notice is restored after this priority notice is dismissed.
pub(crate) fn publish_priority(
    app: &tauri::AppHandle,
    state: &Arc<ClockState>,
    kind: &str,
    message_key: &str,
) -> Result<String, String> {
    let mut active = state.active_notification.lock().unwrap();
    let settings = state.config.lock().unwrap().settings.notifications.clone();
    let mut notice = new_notice(&settings, kind, message_key, now_ms(), true, false);
    if notice.mode == "sound" { notice.mode = "sound_message".into(); }
    state.notification_db.lock().unwrap().insert(&notice)?;
    if let Some(previous) = active.take() {
        *state.interrupted_notification.lock().unwrap() = Some(previous);
        hide_popups(app);
    }
    let id = notice.id.clone();
    drop(active);
    changed(app);
    if let Err(error) = deliver_next_preferred(app, state, Some(&id)) {
        let _ = finish_priority(app, state, &id, Some("notifications.counterAfkCanceled"));
        return Err(error);
    }
    Ok(id)
}

pub(crate) fn finish_priority(
    app: &tauri::AppHandle,
    state: &Arc<ClockState>,
    id: &str,
    outcome_key: Option<&str>,
) -> Result<(), String> {
    let mut active = state.active_notification.lock().unwrap();
    let mut db = state.notification_db.lock().unwrap();
    if db.get(id)?.is_some() { db.finish_notice(id, outcome_key)?; }
    let was_active = active.as_deref() == Some(id);
    if was_active {
        *active = None;
        hide_popups(app);
    }
    let previous = state.interrupted_notification.lock().unwrap().take();
    let restore = previous.as_deref().map(|id| db.get(id)).transpose()?.flatten()
        .filter(|notice| notice.acknowledged_at_ms.is_none());
    drop(db);
    if active.is_none() {
        if let Some(notice) = restore {
            *active = Some(notice.id.clone());
            if show_on_clock_displays(app, &notice).is_err() { *active = None; }
        }
    }
    drop(active);
    changed(app);
    deliver_next(app, state)
}

/// Persist a return result before briefly showing it in visible popup copies.
/// The caller finishes the priority notice after the presentation interval.
pub(crate) fn announce_priority_resolution(
    app: &tauri::AppHandle,
    state: &Arc<ClockState>,
    id: &str,
    outcome_key: &str,
) -> Result<bool, String> {
    let active = state.active_notification.lock().unwrap();
    if active.as_deref() != Some(id) {
        return Ok(false);
    }
    let mut db = state.notification_db.lock().unwrap();
    if db.get(id)?.is_none() {
        return Ok(false);
    }
    db.finish_notice(id, Some(outcome_key))?;
    drop(db);
    drop(active);
    changed(app);
    let payload = serde_json::json!({ "id": id, "message_key": outcome_key });
    let mut animated = false;
    for (label, popup) in app.webview_windows() {
        if label.starts_with("notification-") && popup.is_visible().unwrap_or(false) {
            animated |= app.emit_to(&label, "notification-resolved", &payload).is_ok();
        }
    }
    Ok(animated)
}

fn publish_record(
    app: &tauri::AppHandle,
    state: &Arc<ClockState>,
    id: String,
    kind: &str,
    message_key: &str,
    requires_ack: bool,
    test: bool,
    pending_timer: bool,
) -> Result<(), String> {
    Uuid::parse_str(&id).map_err(|_| "Invalid notification ID".to_string())?;
    // Clear all holds this same gate while removing pending Timer IDs and rows.
    // A monitor that already copied an ID must not recreate it afterward.
    let active = state.active_notification.lock().unwrap();
    let config = state.config.lock().unwrap();
    if pending_timer && !config.pending_timer_notification_ids.contains(&id) {
        return Ok(());
    }
    let settings = config.settings.notifications.clone();
    drop(config);
    let mut notice = new_notice(&settings, kind, message_key, now_ms(), requires_ack, test);
    notice.id = id;
    state.notification_db.lock().unwrap().insert(&notice)?;
    drop(active);
    changed(app);
    deliver_next(app, state)
}

pub(crate) fn tick(app: &tauri::AppHandle, state: &Arc<ClockState>) {
    let second = now_ms() as u64 / 1000;
    if LAST_TICK_SECOND.swap(second, Ordering::Relaxed) == second {
        return;
    }
    let retention = state
        .config
        .lock()
        .unwrap()
        .settings
        .notifications
        .retention_seconds;
    match state.notification_db.lock().unwrap().prune(retention) {
        Ok(true) => changed(app),
        Ok(false) => {}
        Err(error) => eprintln!("Notification cleanup failed: {error}"),
    }
    if let Err(error) = deliver_next(app, state) {
        eprintln!("Notification delivery failed: {error}");
    }
}

fn changed(app: &tauri::AppHandle) {
    let _ = app.emit("notifications-changed", ());
}

fn deliver_next(app: &tauri::AppHandle, state: &Arc<ClockState>) -> Result<(), String> {
    deliver_next_preferred(app, state, None)
}

fn deliver_next_preferred(app: &tauri::AppHandle, state: &Arc<ClockState>, preferred_id: Option<&str>) -> Result<(), String> {
    let mut active = state.active_notification.lock().unwrap();
    if active.is_some() {
        return Ok(());
    }
    let db = state.notification_db.lock().unwrap();
    let preferred = preferred_id.map(|id| db.get(id)).transpose()?.flatten()
        .filter(|notice| notice.delivered_at_ms.is_none() && notice.acknowledged_at_ms.is_none());
    let Some(notice) = preferred.or(db.next_due(now_ms())?) else {
        return Ok(());
    };
    drop(db);
    let show_message = notice.mode != "sound";
    // Publish the active ID before creating a WebView so its first read cannot miss it.
    if show_message {
        *active = Some(notice.id.clone());
    }
    let shown = if show_message {
        match show_on_clock_displays(app, &notice) {
            Ok(shown) => shown,
            Err(error) => {
                *active = None;
                hide_popups(app);
                return Err(error);
            }
        }
    } else {
        false
    };
    if show_message && !shown {
        *active = None;
    }
    state
        .notification_db
        .lock()
        .unwrap()
        .delivered(&notice.id, shown)?;
    if notice.mode != "message" {
        play_sound(&notice.sound);
    }
    if shown {
        *active = Some(notice.id);
    }
    changed(app);
    Ok(())
}

fn show_on_clock_displays(app: &tauri::AppHandle, notice: &Notice) -> Result<bool, String> {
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
        let active_id = state.active_notification.lock().unwrap().clone();
        let notice = active_id.as_deref()
            .and_then(|id| state.notification_db.lock().unwrap().get(id).ok().flatten());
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

fn hide_popups(app: &tauri::AppHandle) {
    for (label, popup) in app.webview_windows() {
        if label.starts_with("notification-") {
            let _ = popup.hide();
        }
    }
}

#[tauri::command(async)]
pub(crate) fn list_notifications(
    state: tauri::State<'_, Arc<ClockState>>,
) -> Result<Vec<Notice>, String> {
    state.notification_db.lock().unwrap().list()
}

#[tauri::command(async)]
pub(crate) fn set_notification_read(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
) -> Result<(), String> {
    state.notification_db.lock().unwrap().read(&id)?;
    changed(&app);
    Ok(())
}

#[tauri::command(async)]
pub(crate) fn acknowledge_notification(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
) -> Result<(), String> {
    let mut active = state.active_notification.lock().unwrap();
    let mut db = state.notification_db.lock().unwrap();
    let Some(notice) = db.get(&id)? else {
        return Ok(());
    };
    if notice.kind == "counter" && notice.message_key == "notifications.counterAfkPrompt" {
        drop(db);
        drop(active);
        return finish_priority(&app, state.inner(), &id, None);
    }
    if notice.acknowledged_at_ms.is_some() {
        return Ok(());
    }
    db.acknowledge(&id, None)?;
    drop(db);
    if active.as_deref() == Some(&id) {
        *active = None;
        hide_popups(&app);
    }
    drop(active);
    changed(&app);
    deliver_next(&app, state.inner())
}

#[tauri::command(async)]
pub(crate) fn delete_notification(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
) -> Result<(), String> {
    let mut active = state.active_notification.lock().unwrap();
    let mut db = state.notification_db.lock().unwrap();
    if db.get(&id)?.is_some_and(|notice| notice.kind == "counter" && notice.message_key == "notifications.counterAfkPrompt") {
        drop(db);
        drop(active);
        finish_priority(&app, state.inner(), &id, None)?;
        state.notification_db.lock().unwrap().delete(&id)?;
        changed(&app);
        return Ok(());
    }
    db.delete(&id)?;
    let active_removed = if let Some(active_id) = active.as_deref() {
        db.get(active_id)?.is_none()
    } else {
        false
    };
    drop(db);
    if active_removed {
        *active = None;
        hide_popups(&app);
    }
    drop(active);
    changed(&app);
    deliver_next(&app, state.inner())
}

#[tauri::command(async)]
pub(crate) fn clear_all_notifications(
    window: WebviewWindow,
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
) -> Result<(), String> {
    if window.label() != "settings" {
        return Err("Settings only".into());
    }
    let mut active = state.active_notification.lock().unwrap();
    let mut config = state.config.lock().unwrap();
    let pending = std::mem::take(&mut config.pending_timer_notification_ids);
    if !pending.is_empty() {
        if let Err(error) = save_config(&state.settings_path, &config) {
            config.pending_timer_notification_ids = pending;
            return Err(error);
        }
    }
    let clear_result = state.notification_db.lock().unwrap().clear_all();
    if let Err(error) = clear_result {
        config.pending_timer_notification_ids = pending;
        if !config.pending_timer_notification_ids.is_empty() {
            save_config(&state.settings_path, &config)?;
        }
        return Err(error);
    }
    drop(config);
    *active = None;
    *state.interrupted_notification.lock().unwrap() = None;
    hide_popups(&app);
    drop(active);
    changed(&app);
    Ok(())
}

#[tauri::command(async)]
pub(crate) fn get_active_notification(
    window: WebviewWindow,
    state: tauri::State<'_, Arc<ClockState>>,
) -> Result<Option<Notice>, String> {
    if !window.label().starts_with("notification-") {
        return Err("Popup only".into());
    }
    let active = state.active_notification.lock().unwrap();
    active
        .as_deref()
        .map(|id| state.notification_db.lock().unwrap().get(id))
        .transpose()
        .map(Option::flatten)
}

#[tauri::command(async)]
pub(crate) fn notification_action(
    window: WebviewWindow,
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
    id: String,
    action: String,
) -> Result<(), String> {
    if !window.label().starts_with("notification-") {
        return Err("Popup only".into());
    }
    if !matches!(action.as_str(), "acknowledge" | "snooze" | "stop") {
        return Err("Unknown notification action".into());
    }
    let mut active = state.active_notification.lock().unwrap();
    // The active ID is the compare-and-set gate shared by every display copy.
    if active.as_deref() != Some(&id) {
        return Ok(());
    }
    let notice = state
        .notification_db
        .lock()
        .unwrap()
        .get(&id)?
        .ok_or("Notification missing")?;
    if notice.kind == "counter" && notice.message_key == "notifications.counterAfkPrompt" {
        if action != "acknowledge" { return Err("Unsupported notification action".into()); }
        drop(active);
        return finish_priority(&app, state.inner(), &id, None);
    }
    if notice.kind != "timer" && action != "acknowledge" {
        return Err("Unsupported notification action".into());
    }
    // The countdown is already stopped when it finishes. Stop dismisses the alarm
    // without changing the user's finished Timer session or a second storage file.
    let snooze = if action == "snooze" {
        let settings = state.config.lock().unwrap().settings.notifications.clone();
        let due = now_ms() + i64::from(settings.timer_snooze_minutes) * 60_000;
        Some(new_notice(
            &settings,
            "timer",
            &notice.message_key,
            due,
            true,
            notice.test,
        ))
    } else {
        None
    };
    state
        .notification_db
        .lock()
        .unwrap()
        .acknowledge(&id, snooze)?;
    *active = None;
    hide_popups(&app);
    drop(active);
    changed(&app);
    deliver_next(&app, state.inner())
}

// Delivery can create WebView2 windows. Tauri's synchronous commands run on the
// UI thread, where WebviewWindowBuilder can deadlock on Windows.
#[tauri::command(async)]
pub(crate) fn test_notification(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<ClockState>>,
) -> Result<(), String> {
    publish(
        &app,
        state.inner(),
        "timer",
        "notifications.testMessage",
        true,
        true,
    )
}

fn play_sound(kind: &str) {
    let kind = kind.to_owned();
    std::thread::spawn(move || {
        let _guard = SOUND_LOCK.lock().unwrap();
        let (frequencies, duration) = match kind.as_str() {
            "pulse" => (&[550.0, 550.0, 550.0][..], 95),
            "bell" => (&[880.0, 660.0][..], 190),
            _ => (&[660.0, 880.0][..], 150),
        };
        let samples_per_tone = 16_000usize * duration / 1000;
        let mut data = Vec::with_capacity(44 + samples_per_tone * frequencies.len() * 2);
        let byte_count = (samples_per_tone * frequencies.len() * 2) as u32;
        data.extend_from_slice(b"RIFF");
        data.extend_from_slice(&(36 + byte_count).to_le_bytes());
        data.extend_from_slice(b"WAVEfmt ");
        data.extend_from_slice(&16u32.to_le_bytes());
        data.extend_from_slice(&1u16.to_le_bytes());
        data.extend_from_slice(&1u16.to_le_bytes());
        data.extend_from_slice(&16_000u32.to_le_bytes());
        data.extend_from_slice(&32_000u32.to_le_bytes());
        data.extend_from_slice(&2u16.to_le_bytes());
        data.extend_from_slice(&16u16.to_le_bytes());
        data.extend_from_slice(b"data");
        data.extend_from_slice(&byte_count.to_le_bytes());
        for frequency in frequencies {
            for i in 0..samples_per_tone {
                let envelope = (i.min(samples_per_tone - i - 1) as f64 / 320.0).min(1.0);
                let phase = 2.0 * std::f64::consts::PI * frequency * i as f64 / 16_000.0;
                let sample = (phase.sin() * envelope * 6000.0) as i16;
                data.extend_from_slice(&sample.to_le_bytes());
            }
        }
        #[cfg(windows)]
        unsafe {
            let _ = PlaySoundW(
                data.as_ptr() as *const u16,
                std::ptr::null_mut(),
                0x0004 | 0x0002,
            );
        }
    });
}

#[cfg(windows)]
#[link(name = "winmm")]
extern "system" {
    fn PlaySoundW(sound: *const u16, module: *mut std::ffi::c_void, flags: u32) -> i32;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn database() -> (NotificationDb, std::path::PathBuf) {
        let path =
            std::env::temp_dir().join(format!("topclock-notification-{}.db", Uuid::new_v4()));
        (NotificationDb::open(&path).unwrap(), path)
    }

    #[test]
    fn expired_counter_question_is_history_only_after_restart() {
        let (mut db, path) = database();
        let notice = new_notice(&NotificationSettings::default(), "counter",
            "notifications.counterAfkPrompt", now_ms(), true, false);
        db.insert(&notice).unwrap();
        drop(db);
        let db = NotificationDb::open(&path).unwrap();
        assert!(db.get(&notice.id).unwrap().unwrap().acknowledged_at_ms.is_some());
        assert_eq!(db.get(&notice.id).unwrap().unwrap().message_key, "notifications.counterAfkCanceled");
        assert!(db.next_due(now_ms()).unwrap().is_none());
        drop(db);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn popup_sits_inset_from_each_display_bottom_right() {
        let work = PhysicalRect {
            position: PhysicalPosition::new(-1200, 0),
            size: PhysicalSize::new(1200, 800),
        };
        let popup_size = PhysicalSize::new(460, 234);
        assert_eq!(
            popup_position(popup_size, &work),
            PhysicalPosition::new(-484, 518)
        );
        let small_work = PhysicalRect {
            position: PhysicalPosition::new(0, 0),
            size: PhysicalSize::new(400, 300),
        };
        assert_eq!(
            popup_position(PhysicalSize::new(384, 284), &small_work),
            PhysicalPosition::new(8, 8)
        );
    }

    #[test]
    fn inbox_acknowledge_marks_read_and_delete_removes_record() {
        let (mut db, path) = database();
        let notice = new_notice(
            &NotificationSettings::default(),
            "timer",
            "notifications.timerFinished",
            now_ms(),
            true,
            false,
        );
        db.insert(&notice).unwrap();
        db.acknowledge(&notice.id, None).unwrap();
        let acknowledged = db.get(&notice.id).unwrap().unwrap();
        assert!(acknowledged.read_at_ms.is_some());
        assert!(acknowledged.acknowledged_at_ms.is_some());
        db.delete(&notice.id).unwrap();
        drop(db);
        let reopened = NotificationDb::open(&path).unwrap();
        assert!(reopened.get(&notice.id).unwrap().is_none());
        drop(reopened);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn clear_all_removes_history_and_hidden_snoozes_after_reopen() {
        let (mut db, path) = database();
        let settings = NotificationSettings::default();
        let history = new_notice(
            &settings,
            "timer",
            "notifications.timerFinished",
            now_ms(),
            true,
            false,
        );
        let snooze = new_notice(
            &settings,
            "timer",
            "notifications.timerFinished",
            now_ms() + 300_000,
            true,
            false,
        );
        db.insert(&history).unwrap();
        db.insert(&snooze).unwrap();
        assert_eq!(db.list().unwrap().len(), 1);
        db.clear_all().unwrap();
        drop(db);
        let reopened = NotificationDb::open(&path).unwrap();
        assert!(reopened.list().unwrap().is_empty());
        assert!(reopened.get(&history.id).unwrap().is_none());
        assert!(reopened.get(&snooze.id).unwrap().is_none());
        drop(reopened);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn deleting_a_timer_card_cancels_all_unacknowledged_timer_snoozes() {
        let (mut db, path) = database();
        let settings = NotificationSettings::default();
        let original = new_notice(
            &settings,
            "timer",
            "notifications.timerFinished",
            now_ms(),
            true,
            false,
        );
        db.insert(&original).unwrap();
        db.delivered(&original.id, true).unwrap();
        let future = new_notice(
            &settings,
            "timer",
            "notifications.timerFinished",
            now_ms() + 300_000,
            true,
            false,
        );
        db.acknowledge(&original.id, Some(future.clone())).unwrap();

        let mut overdue = new_notice(
            &settings,
            "timer",
            "notifications.timerFinished",
            now_ms() - 60_000,
            true,
            false,
        );
        overdue.created_at_ms = overdue.due_at_ms - 60_000;
        db.insert(&overdue).unwrap();
        let mut showing = new_notice(
            &settings,
            "timer",
            "notifications.timerFinished",
            now_ms() - 60_000,
            true,
            false,
        );
        showing.created_at_ms = showing.due_at_ms - 60_000;
        db.insert(&showing).unwrap();
        db.delivered(&showing.id, true).unwrap();
        let unrelated_timer = new_notice(
            &settings,
            "timer",
            "notifications.timerFinished",
            now_ms(),
            true,
            false,
        );
        db.insert(&unrelated_timer).unwrap();
        let other_kind = new_notice(
            &settings,
            "other",
            "notifications.testMessage",
            now_ms(),
            true,
            false,
        );
        db.insert(&other_kind).unwrap();

        db.delete(&other_kind.id).unwrap();
        assert!(db.get(&future.id).unwrap().is_some());
        db.delete(&original.id).unwrap();
        drop(db);
        let reopened = NotificationDb::open(&path).unwrap();
        for id in [&original.id, &future.id, &overdue.id, &showing.id] {
            assert!(
                reopened.get(id).unwrap().is_none(),
                "{id} was not cancelled"
            );
        }
        assert!(reopened.get(&unrelated_timer.id).unwrap().is_some());
        drop(reopened);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn preferences_resolve_addon_values_and_global_forces() {
        let mut settings = NotificationSettings::default();
        settings.addons.insert(
            "timer".into(),
            crate::config::model::AddonNotificationSettings {
                mode: "sound".into(),
                sound: "bell".into(),
                always_read: true,
            },
        );
        assert_eq!(
            preference(&settings, "timer"),
            ("sound".into(), "bell".into(), true)
        );
        settings.force_mode = true;
        settings.force_sound = true;
        assert_eq!(
            preference(&settings, "timer"),
            ("sound_message".into(), "chime".into(), true)
        );
        settings.force_mode = false;
        settings.force_sound = false;
        settings.addons.remove("timer");
        settings.mode = "message".into();
        assert_eq!(
            preference(&settings, "timer"),
            ("message".into(), "chime".into(), false)
        );
        let mut app_settings = crate::config::model::ClockSettings::default();
        app_settings.notifications.timer_snooze_minutes = 0;
        assert!(!crate::config::validation::valid_settings(&app_settings));
        app_settings.notifications.timer_snooze_minutes = 5;
        assert!(crate::config::validation::valid_settings(&app_settings));
    }

    #[test]
    fn delivery_read_snooze_and_duplicate_ack_are_durable() {
        let (mut db, path) = database();
        let settings = NotificationSettings::default();
        let first = new_notice(
            &settings,
            "timer",
            "notifications.timerFinished",
            now_ms(),
            true,
            false,
        );
        db.insert(&first).unwrap();
        db.insert(&first).unwrap(); // Replayed completion after a crash keeps one record.
        assert_eq!(db.list().unwrap().len(), 1);
        assert!(db.next_due(now_ms()).unwrap().is_some());
        db.delivered(&first.id, true).unwrap();
        assert!(db.next_due(now_ms()).unwrap().is_none());
        assert!(db.get(&first.id).unwrap().unwrap().read_at_ms.is_some());
        let future = new_notice(
            &settings,
            "timer",
            "notifications.timerFinished",
            now_ms() + 300_000,
            true,
            false,
        );
        db.acknowledge(&first.id, Some(future.clone())).unwrap();
        assert_eq!(db.list().unwrap().len(), 1); // The snoozed item is hidden until due.
        db.acknowledge(
            &first.id,
            Some(new_notice(
                &settings,
                "timer",
                "notifications.timerFinished",
                now_ms(),
                true,
                false,
            )),
        )
        .unwrap();
        assert_eq!(db.list().unwrap().len(), 1); // A second display cannot schedule another snooze.
        assert!(db.get(&future.id).unwrap().is_some());
        drop(db);
        let reopened = NotificationDb::open(&path).unwrap();
        assert!(reopened.get(&future.id).unwrap().is_some());
        drop(reopened);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn pending_completion_id_survives_settings_round_trip() {
        let mut config = crate::config::model::PersistedConfig::default();
        assert!(!serde_json::to_string(&config)
            .unwrap()
            .contains("pending_timer_notification_ids"));
        config
            .pending_timer_notification_ids
            .push(Uuid::new_v4().to_string());
        let restored: crate::config::model::PersistedConfig =
            serde_json::from_str(&serde_json::to_string(&config).unwrap()).unwrap();
        assert_eq!(
            restored.pending_timer_notification_ids,
            config.pending_timer_notification_ids
        );
    }

    #[test]
    fn retention_keeps_an_unacknowledged_read_alarm() {
        let (mut db, path) = database();
        let settings = NotificationSettings::default();
        let notice = new_notice(
            &settings,
            "timer",
            "notifications.timerFinished",
            now_ms(),
            true,
            false,
        );
        db.insert(&notice).unwrap();
        db.delivered(&notice.id, true).unwrap();
        db.connection
            .execute(
                "UPDATE notifications SET read_at_ms=1 WHERE id=?1",
                [&notice.id],
            )
            .unwrap();
        db.prune(3600).unwrap();
        assert!(db.get(&notice.id).unwrap().is_some());
        db.acknowledge(&notice.id, None).unwrap();
        db.prune(3600).unwrap();
        assert!(db.get(&notice.id).unwrap().is_none());
        drop(db);
        std::fs::remove_file(path).unwrap();
    }
}
