# Native notification changelog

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
