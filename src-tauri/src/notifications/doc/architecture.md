# Native notification service

This folder owns notification history, delivery, and popup actions in [mod.rs](../mod.rs). The [parent Rust architecture](../../doc/architecture.md) owns app startup and shared `ClockState`; [configuration](../../config/doc/architecture.md) owns saved preferences. Timer is the only current producer. A future producer calls the native `publish` function with its registered kind, message key, and acknowledgment rule.

## Components and data

| Component | Owner |
| --- | --- |
| `notifications.db` | `NotificationDb` opens it beside `settings.json`; one table holds notice IDs, kind, message key, created/due/delivered/read/acknowledged times, delivery mode, sound, and test flag. |
| Active popup ID | `ClockState.active_notification` guards one message popup at a time. It is transient and resets on launch. |
| Popup WebViews | Rust creates one transparent `notification-*` window for each visible clock display, sized from the kind's popup specification and inset from that monitor's bottom-right work-area corner. Each popup accepts ordinary clicks. |
| Sound | Native code generates three short PCM waveforms in memory and plays one per notice. No external audio path is accepted. |

`NotificationDb` commits each change before `notifications-changed` is emitted. Snooze acknowledges the current notice and inserts a due record in one SQLite transaction. The active ID gates actions across popup copies; a stale click is a successful no-op. The popup has no close action; Acknowledge in Settings or Stop in the popup closes it. Sound-only notices are delivered unread. Message notices become read after a popup window is shown; an add-on may request an initial read state. Read records are pruned after the selected retention period only when acknowledgment is complete or unnecessary. Settings history lists at most 500 records in time order without read-state groups. Acknowledge marks read. Delete removes the selected row; deleting a Timer row also removes every unacknowledged Timer snooze in one transaction, including overdue queued and currently showing snoozes. A snooze is identified by its due time being later than its creation time; current Timer producers only schedule future records for Snooze. Unrelated immediate Timer notifications and other add-on records remain. This broad Timer cancellation is the chosen behavior and can cancel another Timer's snooze. Settings-only Clear all removes every database row, including hidden future snoozes and history older than the 500-row view, clears saved pending Timer publication IDs, and closes popup copies. Pending Timer publication and Clear all use the active-ID lock as a gate so a monitor with a previously copied ID cannot recreate a cleared notice.

Popup-only commands check the calling WebView label. Native producers choose kinds and message keys; the frontend cannot supply arbitrary commands or executable paths. The [notification page](../../../../notification.html) only renders bundled content and invokes typed actions. The separate [capability](../../../capabilities/notification.json) has no filesystem or shell permission.

Notification commands run on Tauri's async runtime, including commands that only read state. Delivery can create a WebView2 window, which must not happen inside a synchronous command on the Windows UI thread. Keeping related commands off that thread also prevents a state-lock wait during popup creation from freezing the clock and Settings windows.

## Operations and limits

`tick` runs at most once each second from the main clock monitor to deliver due snoozes and prune history. If no clock display is visible when a message is due, the record is delivered unread in the inbox; its sound still plays when the mode includes sound. Timer completion saves a pending notification UUID with its finished session in `settings.json`, then inserts that ID in SQLite. A restarted monitor retries a pending ID, and SQLite ignores duplicate inserts. After publication succeeds, the pending ID is cleared in `settings.json`; a failure to clear it retries harmlessly. Live crash-boundary verification remains in [backlog.md](backlog.md). No network or external notification service is involved.
