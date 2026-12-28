# Rust application backlog

- [ ] Run the Todo retention and recurring-series flow in a disposable native profile alongside clock, Settings, tray, Ctrl interaction, settings persistence, and position restore. Confirm series Delete refreshes task and archive views with Repeat set to None, and removal/re-addition of the Todo display instance leaves `todo.db` records and its retention choice intact; automated tests do not cover those Windows surfaces.


## Timer finish visibility (2026-12-28)

- [ ] Live-check Timer completion, 30-second hide, Snooze or Stop hold, restart, popup copy races, tray, Ctrl interactions, settings persistence, and position restore with a disposable Windows profile.

## Progress live review (2026-12-27)

- [ ] Confirm Progress name readback, restart, and failed-save behavior in a disposable Windows profile; check that a saved legacy `show_range_name` field does not reject the file.

Live-check first-run sign-in initialization with disposable Store and direct-build profiles, including a prior disabled setting, an existing legacy settings file, and a failed initial settings save. The [platform backlog](../platform/doc/backlog.md#installed-package-acceptance) owns the installed Windows task and upgrade checks; unit tests cover current and legacy path classification.

Live-check the moved `windows/*.html` pages in a running Windows build, especially secondary clocks, following Todo panels, and notification popups. Verify click-through, modifier input, tray routes, persistence, and position restore with a disposable profile.

The [Counter backlog](../addons/doc/backlog.md) tracks both return choices, sleep, lock, timing, and persistence checks; the [notification backlog](../notifications/doc/backlog.md) tracks popup preemption, detected-return feedback, the adjustable countdown, and live acceptance of the new service gate.

Live-check bottom-right notification popup placement, ordinary click actions, broad Timer snooze cancellation after Delete, and Clear all during delivery and after restart alongside the existing clock, Settings, tray, and position-restore checks. The [notification backlog](../notifications/doc/backlog.md) tracks the multi-display and queue cases that Rust unit tests cannot prove.

Live-check `get_counter_chart` after Counter actions, Reset, named-balance selection, startup recovery, and an older-build round trip in a disposable Windows profile. Rust unit tests cover the read-only history query and existing v2 downgrade compatibility; native UI event timing remains to verify.

The [native tutorial backlog](../tutorial/doc/backlog.md#first-run-and-replay-verification) tracks first-run, replay, focus, and persistence checks in a live Windows session.

Live-check all interaction modes for Ctrl, Alt, and Shift, including clock/panel click-through, Todo editor and Settings typing, tray actions, and position restore after restart. Native policy and config unit tests cannot prove foreground focus and pointer transitions in a running WebView; see the [input acceptance](../input/doc/backlog.md#interaction-activation-live-acceptance).

Verify `counter_manage` events reach all open WebViews during a live Windows run, including after a Settings save and a restart with a nondefault selection. See the [native add-on backlog](../addons/doc/backlog.md) for database acceptance.

Verify the Counter's default empty options and saved `dhm` option in a disposable Windows profile, including an older instance with empty options and rejection of invalid saved values. The [frontend Counter checklist](../../../src/doc/backlog.md#counter-live-windows-acceptance) covers visible format and window growth; Rust validation tests cover accepted values.

The wider Settings window's monitor and focus checks are tracked in the [window backlog](../windows/doc/backlog.md#settings-monitor-fit-acceptance). The pure geometry test does not replace live mixed-DPI verification.

## Following panel live acceptance

Verify per-display Todo panel reveal, screen fitting, click-through, settings order with an adjacent add-on, and clock position restore in a packaged Windows build. Simulate a long modifier hold and display reconnection on mixed-DPI monitors. The isolated two-clock development profile verified inline placement, detail expansion, and complete/undo.

## FIX8 native crash reproduction

- **Title:** Reproduce the Alt palette crash with a newly built executable.
- **Problem or opportunity:** Available Windows Error Reporting records point to a release executable built before the Todo commit and contain no stack trace.
- **Desired outcome:** Identify the failing build and operation before changing native palette or WebView behavior.
- **Scope:** [palette input](../input/palette.rs), [local diagnostics](../diagnostics.rs), and Windows Application events.
- **Acceptance criteria:** Record the executable build time or hash, trigger Alt open and release repeatedly in a disposable profile, collect any Windows crash event and Rust panic report, and distinguish host exit from WebView exit. Keep task contents out of shared reports.
- **Dependencies and risks:** Requires an interactive Windows desktop and a newly built candidate; `topclock-crash.log` is written only for Rust panics, so native access violations need Windows crash evidence.
- **Verification:** Run `npm run tauri:dev`, exercise palette opening and cancellation, confirm no activity log is created, and compare any failure with Windows events and the existing [long-run diagnostic script](../../../scripts/doc/architecture.md#runtime-diagnostics).
- **Priority:** High because a native crash interrupts the app and the historical report does not establish its current cause.

An isolated debug build on 2026-11-28 survived nine synthetic Alt open/release cycles with an empty add-on list and eight more with Todo enabled and one task named “TopClock Fix8.” The former diagnostic log recorded each open and release, and no new Windows Application crash event appeared during that run. This short synthetic-input check does not cover physical input, a packaged release build, longer use, or mixed-DPI displays.

## Todo live acceptance

- Run live Windows checks for task persistence and undo after restart, single-occurrence deletion, editor focus, modifier click-through, tray Settings/Quit, and clock position restore on one and multiple displays.

The [frontend Clock visibility acceptance](../../../src/doc/backlog.md#clock-visibility-live-acceptance) covers modifier reveal, click-through recovery, menu and palette actions, multi-display behavior, tray controls, and position restore in a running Windows app.

- [ ] **Verify destructive Reset live:** In a disposable profile, count up and down, confirm Reset in Settings, and inspect `topclock.db` to ensure both history tables are empty and Counter shows zero and stopped across all webviews. Cancel Reset and force a database failure to confirm history remains. Rust tests cover transaction behavior and the v1-to-v2 schema upgrade; live WebView and file-failure behavior remain unverified.

- [ ] **Verify database migration in live Windows builds:** Use disposable direct and packaged profiles to test old stopped/running Counter JSON, restart while counting, normal Quit, failed saves, and readback across clock and Settings windows. Confirm `topclock.db` is created in each actual app config directory and state is shared across monitors. Automated migration and transaction tests pass; packaged path and physical shutdown timing remain unverified.

The [combined add-on live acceptance](../../../src/doc/backlog.md#combined-add-on-live-acceptance) now includes mixed pair persistence, independent native switches, session reconciliation, and downgrade behavior with a disposable profile. Unit tests cover pair validation and targeted command behavior; the live Windows flow remains open.

The [Counter live Windows check](../../../src/doc/backlog.md#counter-live-windows-acceptance) includes saving the app-wide 0–100% Direction glow preference, reopening Settings, and restarting with both new and older settings files. Check that an older Counter-aware build retains Counter instances when it encounters this unknown shared field; saving there may reset only the preference to its default. Unit validation and `cargo test` pass; the native WebView persistence flow still needs a disposable live profile.

## Click-through recovery acceptance

- **Title:** Verify click-through recovery against the intermittent desktop trigger.
- **Problem or opportunity:** The previous monitor cached the desired modifier state and could not detect a later change to the HWND input style. A native test proves the new polling path restores a cleared style bit, but the original intermittent cause has not been captured in a live session.
- **Desired outcome:** With the interaction modifier released, clicks pass through every visible clock without requiring Ctrl-click, including after window resize, display changes, and long ordinary use.
- **Scope:** [interaction.rs](../input/interaction.rs), [clock resize](../../../src/clock/main.js), and the per-display window lifecycle in [display module](../displays/mod.rs).
- **Acceptance criteria:** Leave the clock running through ordinary desktop use and repeated content-driven resizes; confirm proximity fade and click-through together. Check Ctrl-drag, Ctrl-click, menu open/dismissal, palette, tray actions, settings persistence, and position restore before and after display hide/show or reconnection. If the symptom recurs, record whether the native `WS_EX_TRANSPARENT` bit is set on the affected clock HWND and whether its monitor is still polling.
- **Dependencies and risks:** Requires an interactive Windows desktop and preferably the environment that showed the intermittent failure. Keep the user's settings safe when testing persistence. A changing third-party window style could make the monitor reapply the bit repeatedly; the setter is idempotent while styles match.
- **Verification:** Run `npm run tauri:dev` and the checks above, including enough idle time to exercise the original intermittent case. The Rust native style-drift test and full `cargo test` suite pass, but cannot demonstrate the real trigger.
- **Priority:** High because loss of pass-through blocks ordinary desktop clicks.

## Mouse palette native input acceptance

- **Title:** Verify palette key polling and overlay pass-through in Windows.
- **Problem or opportunity:** Rust tests validate settings and compile the Win32 code but cannot prove WebView show/focus, physical key release, or multi-display coordinates.
- **Desired outcome:** The configured key opens the palette only when enabled; the full-monitor overlay never captures mouse clicks or changes clock input behavior.
- **Scope:** [native palette monitor](../input/palette.rs), [interaction monitor](../input/interaction.rs), [settings validation](../config/model.rs), and the palette capability/window config.
- **Acceptance criteria:** Confirm that a single Alt release hides the overlay and runs a selected action, and that center release, mouse click, Escape, or Alt-Tab closes it without a second key press. Select Settings twice to verify open and save-close, and restore it from minimized state. Exercise Ctrl, Shift, None/off, Interaction Modifier conflicts, the normal clock menu, rapid press/release, monitor edges, mixed DPI and reconnect, tray, Ctrl drag, position restore, and quitting while visible. A failed palette action must preserve native transaction rollback.
- **Dependencies and risks:** Requires an interactive Windows desktop, disposable config, and a second display for full coverage. Modifier keys retain their foreground-application behavior.
- **Verification:** Run `npm run tauri:dev`, observe focus and pass-through, and follow the [frontend checklist](../../../src/doc/backlog.md#mouse-palette-live-windows-acceptance).
- **Priority:** High before release because native input behavior is central to the feature.

Verify `set_addon_enabled` through a live menu with a disposable settings profile, including a pair, a running Timer, a running Counter, a Progress countdown, an unknown or removed ID, and a controlled write failure. The [frontend Add-on menu checklist](../../../src/doc/backlog.md#add-on-menu-live-verification) tracks physical input and cross-window updates. Unit tests cover pair targeting; native WebView and disk failure behavior remain to be checked.

Check Counter database stop behavior for menu, tray, and shortcut Quit in a disposable live Windows profile, including a controlled database write failure and restart. Remove and re-add a running Counter, and restart once while it is absent to confirm the saved balance. Also verify a paired Counter's member switch and Combined control leave its balance unchanged; see the [frontend Counter acceptance](../../../src/doc/backlog.md#counter-live-windows-acceptance). Native unit tests cover signed runs, import/recovery, and pair validation, but not actual OS exit timing or WebView synchronization.


Verify the new Timer mode and preset commands with a disposable native settings profile, including restart, save failure rollback, and settings plus session events across windows. The [frontend Timer checklist](../../../src/doc/backlog.md#timer-menu-live-windows-acceptance) includes Ctrl menu, tray, shortcut, click-through, and position restore checks.

Verify pair persistence and downgrade behavior with a disposable native settings profile as part of the [frontend combined add-on acceptance](../../../src/doc/backlog.md#combined-add-on-live-acceptance). Unit tests cover native pair validation and malformed metadata; a running WebView and an older binary are still needed for the full check.

Physical outside presses, focus changes, mixed-DPI anchors, monitor reconnects and clock position restore still need interactive Windows acceptance. The isolated WebView smoke verified one right-edge case and Rust tests cover fitting arithmetic.


Live acceptance of `progress_timer_set_preset` remains in the [frontend preset checklist](../../../src/doc/backlog.md#progress-preset-menu-live-acceptance): confirm per-ID restart, native menu click-through, synchronized Settings and second-display state, persistence after restart, and rollback/error display when storage fails. The new command's list defaults and validation pass unit tests.

An isolated Windows WebView smoke check verified a per-ID restart and Settings synchronization through the native command. Physical input, a second display, restart persistence, and controlled write-failure behavior remain open.

The add-on extraction passes unit tests, while a controlled native action write failure remains in the [native add-on backlog](../addons/doc/backlog.md). Existing live smoke verification below also covers the refactor.

## Identify production memory failure signatures

- **Problem and outcome** — Partner Center lists uncategorized failures, so the faulting process/module and exception remain unknown. Obtain a matching Windows error event or dump before attributing the production incidents to a specific cause.
- **Scope and acceptance** — Test a Store-installed candidate using the [diagnostic scripts](../../../scripts/doc/architecture.md#runtime-diagnostics), including prolonged use, display reconnects, startup, tray/settings interaction, and exit. Correlate failures with process memory and the exact binary version.
- **Dependencies and verification** — Requires a reproduction or diagnostics from an affected device. Verify settings/position restore across an upgrade and temporarily unwritable storage.
- **Priority** — High before asserting that the Store incidents are fixed.

## Context menu input acceptance

The native dismissal observer and tests are implemented. Live verification of outside presses, focus changes, transparent padding, click-through restoration, tray actions and position persistence is tracked in the [frontend context-menu checklist](../../../src/doc/backlog.md#context-menu-live-windows-acceptance). This is high-priority release acceptance: a 30 ms poll can miss short nonactivating clicks, and mixed-DPI conversion/native focus timing require an interactive Windows desktop. See [solutions and residual risks](../../../doc/report/CONTEXT_MENU_FIX.md).

## Topmost recovery acceptance

- **Title:** Check the recovery interval with the user's triggering applications.
- **Problem or opportunity:** Native regression coverage can reproduce Z-order loss, but the original intermittent trigger and full desktop interaction matrix have not been observed.
- **Desired outcome:** Visible desktop clocks recover without restart and without focus theft or input regressions.
- **Scope:** [topmost.rs](../windows/topmost.rs), [interaction.rs](../input/interaction.rs), and the [investigation checklist](../../../doc/report/TOPMOST_RECOVERY.md).
- **Acceptance criteria:** Test launching another topmost app, borderless fullscreen and Alt-Tab, lock/unlock and resume, and display disconnect/reconnect. Verify recovery in roughly two seconds when the UI is responsive, hidden display clocks stay hidden, Ctrl-drag/menu and released click-through work, tray Settings/Quit work, and settings/positions survive restart.
- **Dependencies and risks:** Requires the affected apps and an interactive multi-display Windows session. Two apps repeatedly raising themselves can flicker; exclusive fullscreen and secure desktops are outside this recovery's scope.
- **Verification:** Run `npm run tauri:dev` and the checklist; record the triggering app/display mode and observed results before claiming the intermittent incident resolved.
- **Priority:** High before release because the original failure is intermittent and native tests cannot validate all desktop/game behavior.

Progress configuration, countdown duration, optional appearance fields, and per-range weekday validation pass Rust tests, including legacy Progress instances without those fields. Missing or empty weekday selections still mean every day; overlapping times are accepted only for disjoint weekday sets. Independent Progress countdown sessions and native commands are implemented. The first-Start duration lock now persists through Pause and restart, with legacy active sessions migrated on load. The running Windows settings persistence and clock interaction check remains in the [frontend Progress backlog](../../../src/doc/backlog.md).

The new language schema, Windows UI language command, and tray update compile and pass Rust tests. Installed MSIX behavior remains to be checked in the [package backlog](../../doc/backlog.md), alongside the frontend's [live localization check](../../../src/doc/backlog.md).

TODO 4's settings-folder command and per-display windows, visibility and positions are implemented. Manual verification with multiple physical displays remains in the [frontend backlog](../../../src/doc/backlog.md).

The Clock tab's reset command now centers visible windows and stores their per-display positions. Its mixed-DPI, disabled-display, click-through, and restart behavior still needs the live Windows check in the [frontend backlog](../../../src/doc/backlog.md).

Use this file for verified unfinished native work. Each item should include problem, desired outcome, scope, acceptance criteria, risks, verification and priority, following [the template](../../../templates/doc/backlog.md).

The runtime module extraction is complete; [main.rs](../main.rs) remains a small entry point and [lib.rs](../lib.rs) owns startup wiring. TODO 7's shortcut persistence, modifier key validation, and dynamic Win32 modifier polling are complete. TODO 3's persistence, validation of independent animation choices and the 24–200 pixel size range, and Windows font enumeration are complete. Existing proposals in the [repository backlog](../../../doc/backlog.md) may be outdated; check [config model](../config/model.rs), [interaction.rs](../input/interaction.rs), and [fonts.rs](../platform/fonts.rs) before adding them here.

## Store update command verification

- **Title:** Verify Store update checks and installation in a certified private package.
- **Problem or opportunity:** The new StoreContext commands compile but a local unpackaged process cannot query a published update or show the Store permission dialog.
- **Desired outcome:** A Store-installed TopClock reports a higher version and installs it from Settings.
- **Scope:** [store_updates.rs](../platform/store_updates.rs), [lib.rs](../lib.rs), and the packaged Settings UI.
- **Acceptance criteria:** A first private Store version reports no update; after a higher-version private submission is published, Settings shows Update, the Store dialog appears, installation completes, and the new version starts with settings intact. Cancellation, offline failure, and a stale update result show recoverable status. Direct builds cannot invoke the Store commands.
- **Dependencies and risks:** Requires two certified private MSIX versions with the same identity; preserve package data and allow Windows to close the app during installation.
- **Verification:** Install version one through Store, submit version two, check and update in Settings, then repeat the failure and cancellation cases.
- **Priority:** High before public Store release because compilation cannot prove Store service behavior.

## Packaged settings location and startup behavior

- **Title:** Verify the MSIX data path, folder action, and sign-in state in an installed package.
- **Problem or opportunity:** The code compiles but package redirection can make Explorer show a different path from the one Rust reads; StartupTask behavior cannot be proved in an unpackaged process.
- **Desired outcome:** General opens the real settings directory, and the sign-in toggle follows Windows Startup settings while preserving restart and upgrade state.
- **Scope:** [lib.rs](../lib.rs), [window_commands.rs](../windows/window_commands.rs), [startup.rs](../platform/startup.rs), and the generated MSIX manifest.
- **Acceptance criteria:** The folder command reveals the actual `settings.json`; edits, positions, and Timer state survive restart and higher-version package installation; a Windows user-disable cannot be overridden by the app; direct builds keep their Run-key behavior.
- **Dependencies and risks:** Requires signed package installation. If a path change is needed, preserve the schema and avoid an implicit import from direct builds.
- **Verification:** Inspect the file path in an installed package, reopen it from General, and repeat after upgrade and sign-out/sign-in.
- **Priority:** High for Store release correctness.

## Clean Windows WebView2 check

- **Title:** Verify missing-runtime guidance on supported Windows 10.
- **Problem or opportunity:** The [WebView2 preflight](../platform/webview_runtime.rs) compiles, but its missing-runtime path has not run on a clean machine.
- **Desired outcome:** TopClock shows the Evergreen installation page before creating a blank webview and starts normally after installation.
- **Scope:** [webview_runtime.rs](../platform/webview_runtime.rs) and the MSIX acceptance environment.
- **Acceptance criteria:** Windows 10 without WebView2 shows guidance and exits; after Evergreen installation the clock and Settings open; Windows 11 starts normally.
- **Dependencies and risks:** Requires a clean test VM and signed MSIX. Keep the package small and avoid silent runtime downloads.
- **Verification:** Install on clean Windows 10 and Windows 11 images and follow the message's link.
- **Priority:** High before Store submission because a missing runtime prevents startup.

## Timer clock-change resilience

- **Title:** Detect wall-clock jumps in a running Timer session.
- **Problem or opportunity:** Resume-after-restart uses a saved Unix start time. A manual clock change or time synchronization can change apparent elapsed time.
- **Desired outcome:** A running in-process Timer uses a monotonic clock; restart reconciliation explains or bounds an unexpected wall-clock jump.
- **Scope:** [addons/](../addons/doc/architecture.md), [Timer runtime](../addons/runtime.rs), [config store](../config/store.rs), and Timer state tests.
- **Acceptance criteria:** Forward and backward system clock changes do not cause an in-process timer to jump; restart behavior is defined and tested.
- **Dependencies and risks:** Keep the persisted session format backward compatible and preserve countdown completion at zero.
- **Verification:** Simulate clock jumps in focused Timer tests and check a real Windows session.
- **Priority:** Medium because ordinary sessions work, but manual time adjustments can affect long timers.

## Native refactor smoke verification

- **Title:** Exercise the grouped backend modules in a live Windows session.
- **Problem or opportunity:** Rust unit tests pass, but this structural refactor has not been manually checked through the clock and Settings windows.
- **Desired outcome:** Confirm that the unchanged command, event, window, and persistence behavior still works in the running app.
- **Scope:** [lib.rs](../lib.rs), [display module](../displays/mod.rs), [interaction.rs](../input/interaction.rs), [tray.rs](../windows/tray.rs), [config commands](../config/commands.rs), and [window_commands.rs](../windows/window_commands.rs).
- **Acceptance criteria:** Open Settings from the tray and clock menu; change and reload settings; use the configured modifier to interact with the clock and verify click-through after release; save and restore a clock position; confirm Quit and enabled shortcuts; check a second display if available.
- **Dependencies and risks:** Requires an interactive Windows desktop; preserve per-display preferences and the layered click-through style.
- **Verification:** Run `npm run tauri:dev` and exercise the listed flows, then remove this item once checked.
- **Priority:** Medium because the code movement compiled and passed tests, but native window and input behavior requires live confirmation.
Live-check notifications on a disposable Windows profile: Timer finish, Test twice in quick succession, Snooze, Stop, Settings Acknowledge and Delete, sound-only unread, message-only read, restart before a due snooze, and two display copies clicked in sequence. Check Settings, tray, ordinary popup clicks, clock/Todo interaction key, and position restore. Unit tests cover SQLite persistence and duplicate acknowledgment; the WebView and multi-display path remains to verify.

- [ ] **Todo List live acceptance:** Live-check startup after an older Todo database and during a pending missed-repeat decision. The frontend build and automated tests cover static contracts, but cannot prove native WebView behavior.
