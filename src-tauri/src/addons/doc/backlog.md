# Native add-on backlog

- [ ] After the completion-poll allocation change, verify live Timer finish/pending notice publication and several independent Progress countdowns, including pause, restart, failed save, and a second display. Compare host CPU with the same build and workload before claiming a measured performance gain; Rust tests cover the shared due predicate and existing completion state.

## Todo retention live acceptance (2026-12-28)

- [ ] In a disposable profile, confirm Recurring Pause/Resume is reversible and Delete hides an active or previously stopped rule after confirmation, converts active and archived occurrences to independent one-time tasks, keeps due dates, completion state, and occurrence links, and prevents further generation after reopening. Upgrade a disposable schema 7 database with an already removed rule and confirm its tasks are repaired.

- [ ] With disposable `todo.db` data, verify Never and each finite period across restart, a local calendar month/year boundary, and a clock correction. Complete, reopen, connect, and delete linked tasks; confirm cleanup waits for the whole group, removes only eligible occurrences, and leaves series definitions and active tasks. Check immediate-deletion confirmation, paused/resumed generation and the existing >20 missed-task review. A database backup is needed before testing a real profile because cleanup cannot be undone. Run native tests and inspect Settings and the clock after each transition.


## Timer finish visibility live review (2026-12-28)

- [ ] Test finish-time persistence, matching versus stale notice IDs, Snooze/Stop holds, Reset, failed JSON or SQLite saves, and restart with a disposable native profile. Confirm Progress sessions and Timer actions remain independent.

## Progress live review (2026-12-27)

- [ ] Read back named and unnamed Progress ranges after restart and failed saves in a disposable native profile; confirm legacy `show_range_name` does not invalidate the profile.

- [ ] Check both Timer visibility option fields with legacy and new instances, a switch edit during a run, and failed-save readback in a disposable native profile. Confirm neither edit resets the session and other add-on options remain valid; the finish visibility checklist above covers restart and notification actions.

- [ ] Check optional Todo background option persistence with an older instance, a new instance, invalid values, and failed-save readback in a disposable Windows profile. Confirm task data, panel placement, and click-through remain unchanged; Rust validation does not establish WebView rendering.

Live-check Timer Start/Pause/Reset and preset starts after restart with a disposable profile. Confirm a paused countdown keeps its live face and locked duration until Reset, including a very short run, and that mode reset confirmation and warning dismissal stay aligned with the menu and Settings.

- [ ] **Live Counter AFK acceptance:** In a disposable profile, test default 60/5 minutes and shorter saved idle/grace values; timely return under both choices with visible feedback; input at or after expiry; a grace or return-choice edit during the question; sleep/resume, lock, screen saver, display off, manual Stop and selection races, failed database writes, and restart. Check signed balances, chart timestamps, Settings, tray, Ctrl interaction, and position restore. Priority: high because a wrong cutoff changes saved time.

Live-check chart query results in a disposable profile after long histories, sleep/resume, a system-clock correction, an unclean restart, Reset, and an older v2 build round trip. The new unit test covers more than 1,000 runs and window-opening reconstruction; the existing downgrade test checks unchanged tables, but a real older executable remains a separate acceptance check.

- [ ] When the owner approves the compatibility exit after an adoption review, implement the [final Counter schema migration and runtime cleanup](../../../../doc/feature/COUNTER_COMPATIBILITY_ROLLOUT.md#final-migration-to-one-schema-future-work-not-implemented). Support both pure v1/v2 and staged databases, preserve all balances and history, remap overlapping run/event IDs, then remove the temporary two-path storage code and organize schema, transitions, persistence, and queries by responsibility. Keep the `CounterDatabase` caller contract and action/event behavior. No fixed number of releases triggers this work.

- [ ] Live-check v2-compatible table extension with a disposable Windows profile, then create, rename, switch, reset, and delete balances. Confirm that deleting every added balance makes the next one Counting 1 and that deleting a lower number leaves higher names unchanged. Rename Default, open the immediately preceding v2 build between new-build sessions, count and reset Default, then confirm its custom name reappears and other balances and the selected ID survive. Confirm startup recovery after an unclean quit with a selected nondefault balance. The SQL-level compatibility test now covers name preservation; a real older binary remains unverified.

- [ ] **Design forward-compatible add-on options:** Current validators reject unknown option fields, and [config loading](../../config/store.rs) clears the configured add-on list when any instance fails validation. Define which unknown optional fields an older build can preserve, keep malformed known fields invalid, and recover one incompatible instance without removing unrelated add-ons or sessions. Test upgrade and downgrade settings files for Counter, Timer, and Progress. Already released builds cannot gain this behavior retroactively, so a saved Counter days format remains a downgrade risk for those builds. This is a separate compatibility design, not part of the current format setting.

## Todo live acceptance

- Live-check task transactions during restart, an archived undo after a later occurrence has been edited, this-and-future deletion, archived ancestor deletion, calendar rollover, simultaneous clock/Settings views, and a controlled Todo database write failure. Unit tests cover v1 migration, recurrence, undo, deletion, and durable rows.

- [ ] **Live Counter database acceptance:** With a disposable config directory, verify Count up/down, Stop, direction switch, Reset, removal/re-add, explicit disable, and each Quit path. Compare the clock, Settings preview, and a second display; inspect the resulting runs and recovery reasons. Force a JSON save failure and a database commit failure to check rollback and startup reconciliation. The Rust unit tests cover schema import, duplicate IDs, signed intervals, one-open-run enforcement, Reset deletion, schema upgrade, and rollback, while actual Windows/WebView timing and crash windows remain unverified. This is release priority because it protects existing balances.

- [ ] **Guard future queued actions across Reset:** Reset intentionally deletes old event IDs along with history. Before any web sync or queued retry feature is added, require an expected reset epoch or state version so a delayed pre-Reset action cannot create a new run. The current local UI sends commands immediately and does not queue retries; this is a future protocol safeguard.

Save the shared 0%, 50%, and 100% Direction glow setting and confirm it survives restart; an older settings file without the field should default to 50%, and new and older empty Counter options should remain valid while `dhm` saves and invalid values are rejected. Include Counter combined with each eligible kind and confirm its balance remains independent when its member switch and the Combined group control are toggled. The [frontend Counter checklist](../../../../src/doc/backlog.md#counter-live-windows-acceptance) tracks WebView and multi-display behavior. The immediately preceding v2 build can read and edit Default during this compatibility stage.


Exercise Timer mode and preset transactions through the live WebView with a running session, confirmation dismissal, and a controlled write failure. Unit tests cover validation and session reset; the [frontend Timer checklist](../../../../src/doc/backlog.md#timer-menu-live-windows-acceptance) tracks physical input and cross-window state.

Live upgrade and downgrade acceptance for pair links is tracked in the [frontend combined add-on checklist](../../../../src/doc/backlog.md#combined-add-on-live-acceptance). Native tests cover validation, while a real older binary must confirm that saving removes only the pairing.

Verify a Progress preset restart with two running countdowns in live Windows WebViews, including save failure and a stale unconfirmed request. The shared [frontend preset checklist](../../../../src/doc/backlog.md#progress-preset-menu-live-acceptance) covers menu and cross-window behavior.

## Failed action write verification

- **Title:** Exercise native action rollback on a controlled write failure.
- **Problem or opportunity:** The action service retains its rollback code and Rust tests cover validation and cleanup, but a live Tauri command failure has not been induced against a disposable config.
- **Desired outcome:** Failed Timer or Progress Start/Pause/Reset leaves the prior durable and in-memory session intact, emits no successful state event, and shows a recoverable UI error.
- **Scope:** [actions.rs](../actions.rs), [config store](../../config/store.rs), and the frontend [state adapter](../../../../src/addons/state.js).
- **Acceptance criteria:** Test both action kinds with an unwritable disposable settings path, then restore writes and confirm the next action succeeds. Do not alter the user's normal settings.
- **Dependencies and risks:** Requires an interactive Windows test profile and a controlled file lock or permissions setup.
- **Verification:** Run `npm run tauri:dev` with disposable data and observe command result, events, and restart state.
- **Priority:** High for persistence confidence before release; unit tests cannot create a full AppHandle action failure path here.
Live-check Timer notification publication after a real countdown, including pause/resume, restart, failed settings-file save, Snooze, and Stop. Confirm only Timer produces a notification and a completed Timer does not restart when its alarm is acknowledged.

- [ ] **Todo List live acceptance:** Live-check old-schema migration, monthly rollover, large missed-batch decisions, and task/project deletion across recurrence. The frontend build and automated tests cover static contracts, but cannot prove native WebView behavior.

- [ ] Live-check saving project and sort choices, reopening Settings, and restarting the app with an older Todo configuration.
