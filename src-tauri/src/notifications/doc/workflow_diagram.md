# Notification workflows

On popup creation, [mod.rs](../mod.rs) loads `windows/notification.html` before sending the existing notice events. Delivery, acknowledgment, and dismissal continue through the same native service.

A Counter question is inserted in `notifications.db`, takes the active popup, and shows a countdown using the saved grace duration. Changing that duration during a question updates the countdown and native deadline. On timely return, the result is written to SQLite before `notification-resolved` changes the visible question into a confirmation. After up to 1.3 seconds, the popup closes and an interrupted Timer alert is restored if still unacknowledged. A return under Continue records Continued; a return under Stop records Returned stopped; expiry closes immediately with Stopped. Startup marks orphaned AFK questions Canceled so stale instructions do not remain in the inbox.

The [service](../mod.rs) owns records and actions. Settings and popup WebViews are clients of native commands; neither stores its own durable copy.

```mermaid
classDiagram
    class ClockState {
      notification_db
      active_notification
    }
    class NotificationDb {
      insert()
      list()
      acknowledge()
      prune()
    }
    class Notice {
      id
      kind
      due_at_ms
      read_at_ms
      acknowledged_at_ms
    }
    ClockState --> NotificationDb : mutex-protected
    NotificationDb --> Notice : persists
```

`ClockState` owns one database connection and one transient active ID. The diagram omits the existing Settings and Timer fields described in the [parent workflow](../../doc/workflow_diagram.md).

```mermaid
sequenceDiagram
    participant Timer as addons/runtime.rs
    participant Service as notifications/mod.rs
    participant DB as notifications.db
    participant Popups as notification-* WebViews
    Timer->>Service: publish after Timer save
    Service->>DB: insert notice
    Service->>Popups: show same ID on visible clock displays
    Popups->>Service: Stop or Snooze(ID)
    alt ID is still active
        Service->>DB: acknowledge; optionally insert due snooze
        Service->>Popups: hide all copies
    else stale second click
        Service-->>Popups: no-op
    end
```

The popup's Stop acknowledges the completed Timer alarm; the popup has no close button. Settings can acknowledge or permanently delete its record. A DB write failure returns an error without advancing the active ID. Generated sound plays once per delivered notice, independent of how many display copies show it. A later `tick` delivers a due snooze. Shutdown persists no transient popup state.

Deleting a Timer card first checks its kind, then atomically removes that card and all unacknowledged Timer snoozes, including an overdue queued snooze or one already displayed. If the active popup's row was removed, all display copies hide before the next queued notice is delivered. Acknowledgment alone does not cancel another snooze. Deleting a non-Timer card removes only that row.

Clear all from Settings acquires the active notification gate, saves an empty pending Timer publication list, then removes every notification row with one SQLite statement. It clears the active ID, hides popup copies, and emits one change event. If the SQLite deletion fails, it restores the pending IDs and returns an error. A Timer monitor that copied an ID before Clear all checks the current pending list under the same gate before inserting, so it cannot resurrect a cleared notice. New Timer completions after Clear all still publish normally.

Each clock's monitor keeps its popup inset from the bottom-right of the containing monitor's work area, independent of the clock's position, and keeps ordinary click input enabled. Display removal destroys that clock's popup; if no active clocks remain, display reconciliation clears the transient active ID while the stored notice remains in the inbox.

All notification IPC commands are dispatched off Tauri's UI thread. This includes Test, which may create the first popup, and Stop, Snooze, acknowledge, or delete, which may open the next queued popup. The monitor's periodic `tick` already runs on its own thread. Window creation can therefore wait for WebView2's UI thread work without blocking that same thread.
