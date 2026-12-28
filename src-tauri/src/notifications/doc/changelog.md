# Native notification changelog

### 2026-12-28 - Hold finished Timer after an action

- A matching Timer Snooze or Stop now holds the finished on-clock value visible until Reset when auto-hide is selected. The action saves and broadcasts the Timer session without changing the notification's existing acknowledgment or snooze rules.

### 2026-12-13 - Improve Todo List

- The shared notification database stores an optional subject for Todo overdue messages. Todo publishes one task-ID keyed overdue notice and one actionable missed-batch notice. The existing service queue and popup gate remain authoritative; the inbox Review command redelivers only a pending batch.

### 2026-12-12 - Give notification state one service owner

- Grouped the SQLite connection and transient popup IDs behind one service gate, with private storage, command, popup, and sound modules. Added transition tests for delivery and Counter preemption. Saved notification data, commands, events, and popup behavior are unchanged; no user action is required.

### 2026-12-12 - Separate notification unit tests

- Moved existing unit tests into a sibling Rust file. Notification delivery, storage, and popup behavior are unchanged; no user action is required.

### 2026-12-12 - Load popup from the window directory

- Notification popups use their moved bundled page. Inbox records and popup actions are unchanged; no user action is required.

### 2026-12-12 - Announce a detected return before hiding

- Saved the return result before notifying popup copies, then held the priority slot briefly for a result animation. Expiry still closes immediately.

### 2026-12-12 - Give Counter prompt more room

- Increased the Counter popup height to fit its translated copy and countdown without an internal scrollbar. Continued responses retain a distinct inbox result, and startup labels orphaned questions Canceled.

### 2026-12-12 - Follow Counter grace preference

- Counter questions keep their existing inbox and priority behavior while the popup displays the configured response duration.

### 2026-12-12 - Add priority Counter prompt

- The local popup asks whether the user is present, records the prompt in the inbox, and restores interrupted Timer alerts. Old prompts do not replay after restart. No operator action is required.

### Added

#### 2026-12-11 - Clear all notification history and snoozes

- Added a Settings-only Clear all command that removes every SQLite notification, clears pending Timer publication IDs, and closes active popup copies. Pending Timer retries check the saved IDs under the active-notification gate; a database test covers hidden snoozes and reopen.

#### 2026-12-11 - Cancel pending Timer snoozes on Delete

- Timer notification Delete now removes its card and all unacknowledged Timer snoozes in one SQLite transaction, including overdue queued and displayed snoozes. This intentionally broad behavior can cancel an unrelated Timer snooze; immediate unsnoozed Timer notices and other add-on notices remain. Added a regression test for deletion and restart persistence.

#### 2026-12-11 - Place popups above the display corner

- Moved each popup from its clock to the inset bottom-right of that clock's monitor, with ordinary clickable actions. Kept one popup per visible clock display and rechecked work-area placement on the monitor loop. The previous attached geometry test now covers corner insets on negative-origin and small displays.

#### 2026-12-11 - Attach alert popups to clocks

- Positioned each popup beside its clock with a display-edge flip and monitor-following updates. Added Todo-style click-through tied to the configured interaction key, and removed the popup close command. The inbox now lists records chronologically; Acknowledge marks read and Delete removes the row. Added a geometry test for a negative-origin display and bottom-edge flip.

#### 2026-12-11 - Keep notification commands off the UI thread

- Dispatch notification IPC commands on Tauri's async runtime. Creating a WebView2 popup from the synchronous Test command could deadlock the Windows UI thread, leaving Settings and clocks unresponsive. The same dispatch applies to actions that can deliver the next queued popup and to state reads that may wait for delivery locks.

#### 2026-12-11 - Create notification code folder and service

- Added this folder's documentation, separate SQLite notification history, durable snooze, synchronized popup actions, read and acknowledgment state, retention, and three generated sounds. Timer completion uses a persisted pending UUID so an interrupted two-file publication can retry without duplication. No user action is required for older settings files; history starts empty. A prior TopClock build may drop the new notification preferences when it saves settings.
