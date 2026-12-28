# Rust application changelog

## 2026-12-28

- Registered Todo archive-retention and recurring-series commands against the existing SQLite owner. The native Todo worker checks cleanup at startup and each minute; removing the visual add-on does not remove its task or series data. Series removal now publishes a task snapshot after converting occurrences to one-time tasks, including repair of previously removed series on database upgrade. No settings-file migration is required.

- Timer completion now saves its deadline and matching notification ID so the new optional display rule survives restart. Snooze or Stop saves a visibility hold and broadcasts Timer state; native window and input behavior is unchanged.

## 2026-12-27

- Extended native Progress validation for optional range names; a previously saved name-visibility Boolean remains accepted but inert so existing settings need no migration.

### 2026-12-26 - Check native tray terminology at build time

- The frontend build now compares the existing native tray's shared Quit and Settings names with its four locale catalogs. Rust runtime behavior and saved language values are unchanged.

### 2026-12-23 - Start new installations at sign-in

- After saving a new profile, application startup requests the existing Windows sign-in integration while opening the webviews. Existing current or legacy settings profiles retain their prior startup state. A failure is logged and does not block the clock. No migration or user action is required.

### 2026-12-23 - Preserve the Settings resize ratio

- Installed a Settings-only native sizing handler and reused its ratio geometry when the window opens on a smaller monitor. Clock window geometry, input behavior, and saved settings are unchanged. No user action is required; live drag and mixed-DPI checks remain open.

### 2026-12-13 - Improve Todo List

- The application state continues to own the Todo and notification mutexes. `lib.rs` registers the Todo management commands and starts the native recurrence/overdue monitor after opening storage.

### 2026-12-12 - Centralize notification state

- Startup now gives the notification database and active popup state to one service owner. Display reconciliation uses its clear-active entry point; native command names and user behavior are unchanged. No user action is required.

### 2026-12-12 - Match native WebViews to moved pages

- Runtime-created clock, Todo panel, and notification WebViews now load bundled pages from `windows/`. Native actions and saved positions are unchanged; no user action is required.

### 2026-12-12 - Hold Counter return confirmation

- The native AFK worker now saves and announces a detected return before the popup is dismissed.

### 2026-12-12 - Apply the Counter return choice

- The AFK worker now distinguishes a timely return from expiry and keeps the running session by default.

### 2026-12-12 - Apply saved Counter grace duration

- The existing AFK worker now follows the Counter response-window setting, including edits during a prompt.

### 2026-12-12 - Wire Counter AFK stop

- Started the local AFK worker and connected Counter to TopClock notifications. Older settings default to AFK stop on; no operator action is required.

### 2026-12-11 - Register notification Clear all

- Registered the Settings-only bulk command to remove notification history, pending Timer alerts, and active popup copies through the notification service.

### 2026-12-11 - Cancel snoozes on Timer Delete

- The notification service now removes all unacknowledged Timer snoozes when a Timer inbox record is deleted. The database write is atomic, and an active snoozed popup is hidden if its row was removed.

### 2026-12-11 - Inset notification popups from display corners

- Popup placement now uses the bottom-right of each monitor's work area, with space from both edges and ordinary click input. The clock and Todo panel retain their configured modifier behavior.

### 2026-12-11 - Follow clocks with notification popups

- Registered only action-bearing notification commands after removing popup Close. Per-clock popups now attach to their clocks and follow the configured interaction key, while the Settings inbox keeps a single chronological list.

### 2026-12-07 - Expose read-only Counter chart history

- Registered a Settings chart query that reads all selected-balance runs beyond the existing history-list limit and reconstructs the opening balance for a requested window. No storage schema or saved setting changed; the v2 downgrade compatibility test still passes.

### 2026-12-07 - Keep only Rust panic reports

- Normal launches, exits, and palette use no longer write an activity log. Startup removes the old `topclock.log` and `topclock.log.old` files; a Rust panic writes one bounded `topclock-crash.log` report. No user action is required. Native crashes still rely on Windows crash evidence.

### 2026-12-07 - Start the guide for fresh configurations

- Registered the tutorial lifecycle and targeted welcome-language commands. Startup shows the guide after clocks are reconciled for a fresh configuration; existing users can replay it from General. No operator action is required.

### 2026-12-07 - Make interaction activation configurable

- Added three activation modes for Ctrl, Alt, and Shift, with Immediate as the default. Brief hold activates at once near the clock and after 250 ms elsewhere; Near clock uses native physical bounds. Settings and Todo editor focus suppresses activation only while the pointer is away, preserving Shift typing without blocking near-clock use.

### 2026-12-03 - Register staged Counter balance management

- Registered `counter_manage` and changed Counter state and action payloads to the balance collection while retaining the existing command and event names. The v2 database tables remain Default so an older build can still start during the compatibility stage.

### 2026-12-03 - Accept a saved Counter format

- Native settings validation accepts the Counter's optional manual display format while keeping older empty options valid. The Counter session and action event are unchanged.


### 2026-11-29 - Keep the wide Settings window fixed

- Native Settings uses the same monitor-fit show path with manual resizing disabled in Tauri configuration. No command or persisted field changed.

### 2026-11-29 - Keep wider Settings within the display

- The Settings show path now fits the larger resizable window inside the active monitor work area. Already fitting user bounds remain intact; no settings migration or user action is required.

### 2026-11-28 - Fit Todo in its slot before using the side

- The clock supplies neighboring row bounds to the panel positioning command. Native fitting now prefers inline placement and tests fallback when an add-on blocks it.

### 2026-11-28 - Add following Todo panel and stable position path

- Created per-clock hidden Todo panels with native screen fitting and modifier click-through. Position saves now come from a completed clock digit drag or settled unmodified layout instead of the input poll, disconnect, or quit path.

### 2026-11-28 - Keep bounded local crash breadcrumbs

- TopClock now writes process lifecycle, panic location, and palette-stage breadcrumbs to a rotating log beside Settings. Logs omit Todo content and pointer coordinates. A native access violation may leave only the preceding stage; no user action is required.

### 2026-11-25 - Route Todo undo and delete

- Registered native commands for undo and single-occurrence deletion. Existing Todo data migrates automatically before webviews start; clock input and position behavior are unchanged.

### 2026-11-25 - Add Todo List

- Added native Todo state, commands, and startup wiring beside the existing Counter and settings stores. The Interaction Modifier and click-through monitor are unchanged.

### 2026-11-19 - Persist frontend Clock visibility choices

- Rust now defaults, validates, saves, and broadcasts the new transparency and display schedule fields through the existing Settings path. Native window visibility, input monitoring, and click-through are unchanged.

### 2026-11-19 - Make Counter Reset erase its history

- Confirmed Reset now removes every Counter run and transition event, zeros the balance, and stops counting in one database transaction. A schema upgrade adds a small retry marker to the required singleton state row. Existing database files upgrade automatically; no user action is required.

### 2026-11-19 - Persist Counter in a local database

- Startup imports the old JSON Counter checkpoint once and opens `topclock.db` before webviews. Counter commands, normal Quit, and settings disable now use the database; Timer, Progress, positions, and click-through keep their prior owners. Older binaries cannot read the new Counter balance after downgrade. No action is needed for a normal upgrade.

### 2026-11-17 - Let paired add-ons have independent visibility

- Native pair validation retains mixed enabled states, and a targeted Add-on switch changes one instance at a time. Settings can still save both flags together. Existing files and command names remain compatible; live Windows persistence and downgrade checks remain open.

### 2026-11-17 - Group backend domains

- Configuration, displays, input, window handling, and Windows platform services now have dedicated source folders and folder documentation. Display discovery, geometry, and position commands are separated from window reconciliation; settings validation is separated from the saved model. The add-on Timer command runtime moved beside add-on actions. Existing JSON fields, Tauri command and event names, and click-through behavior require no user action. Live Windows smoke verification remains in the backlog.

### 2026-11-17 - Accept Counter direction glow preference

- Settings now stores and validates one app-wide 0–100% Counter glow intensity, defaulting to 50% for older files. Counter instance options remain empty; the saved Counter session, input handling, and command names are unchanged.

### 2026-11-16 - Restore click-through after native style drift

- Visible clocks now recheck their actual Windows input style on each existing monitor pass, restoring click-through if a window operation clears it while the interaction modifier is released. The setter leaves matching styles alone. This requires no settings migration or user action. A native style-drift test passes; the intermittent desktop trigger still needs live verification.

### 2026-11-16 - Move the palette monitor beside native input modules

- The palette monitor and its commands now live in `src/palette.rs`. Window behavior, settings fields, and command names remain unchanged; no user action is required.

### 2026-11-16 - Toggle Settings through the palette

- The palette can close an already visible Settings window through its existing save-and-close handler, or open a hidden or minimized Settings window. Other Settings controls remain unchanged.

### 2026-11-16 - Close the palette on release and cancellation

- The native monitor now closes the overlay on key release before action completion, and cancels on Escape or mouse clicks as well as modifier combinations. It reapplies the nonactivating and click-through styles on reveal. Saved settings and action commands are unchanged.

### 2026-11-16 - Persist and run the optional mouse palette

- Added an off-by-default palette setting and Alt-preselected modifier with validation against the clock Interaction Modifier. The add-on palette monitor shows a nonactivating, click-through WebView and emits physical cursor events for release selection. Choices needing confirmation use the existing menu panel and native transaction. Existing settings files load with defaults; no user migration is needed. Physical Windows interaction remains to be checked.

### 2026-11-12 - Save add-on switches from the clock menu

- Added a targeted command for enabling or disabling an existing add-on from the clock menu. Paired members switch together, and the normal settings validation, session rules, rollback, and broadcast apply. Existing settings files need no migration or user action.

### 2026-11-12 - Retain Counter session without its display

- Settings removal no longer clears the independently saved Counter. Startup keeps a saved balance even when no Counter add-on is configured; it still stops a leftover running snapshot so closed-app time is not added. Existing settings files need no migration.

### 2026-11-12 - Accept Counter in paired settings

- Saved pair metadata can now reference Counter with Date, Region clock, or Timer. It does not combine runtime sessions, and older unpaired Counter settings remain valid.


### 2026-11-12 - Stop Counter through one quit path

- Menu, tray, shortcut, and other Tauri exit requests now save a running Counter's current signed balance and stop it before exit. Its data is separate from Timer and Progress; older settings load with an idle zero Counter. If the Counter save fails, the normal exit is prevented.

## Latest update

### 2026-11-10 - Persist Timer menu changes atomically

- Added separate Timer preset and warning fields with defaults for existing settings files. Native mode and preset commands save the chosen option and reset session together, roll back on write failure, and notify every webview. No upgrade action is required; saving settings in an older build drops the new Timer preset fields.

### 2026-11-09 - Persist optional add-on pair links

- Added validated `addon_pairs` alongside flat add-on instances. Older settings files default to no pairs. Stale pair links are dropped on load without dropping their members; an older build can display paired members separately. No user migration is required, though saving in an older build removes the pairing.

### 2026-11-08 - Fit menu window independently of clocks

- Added menu request commands and physical display fitting. The input monitor dismisses outside the menu HWND and leaves clock click-through tied to the modifier. Rust fitting tests cover screen edges and negative origins.


## Changed

### 2026-11-08 - Save Progress countdown presets and atomic restarts

- Added a backward-compatible shared minute-preset list and warning preference. The new per-ID command validates an enabled Progress countdown and selected preset, requires confirmation before discarding recorded progress, saves duration and restarted session together, and broadcasts settings and session changes. Unit tests cover defaults and list validation.

### 2026-11-07 - Extract native add-on rules and actions

- The four built-in validators, shared instance checks, Timer session calculations, and typed action routing now live in `addons/`. Existing Timer and Progress commands, global shortcuts, saved fields, events, and settings rollback keep their behavior. No migration or user action is required.
- Added this new folder's architecture, workflow, changelog, and backlog documents. Rust tests pass; live action failure and cross-window checks remain open.

## Fixed

### 2026-11-06 - Allow startup after a settings write failure

- Startup configuration and legacy position-migration writes log failures while retaining the usable in-memory state. A locked or unwritable settings file no longer aborts these startup paths. Other initialization failures keep their existing handling.
- Verification passed with 25 Rust tests, a release build, and a native launch while an external read handle denied writes to the existing settings file. The running clock logged Windows error 32 and displayed its windows. Store-specific failure reproduction remains open.

## Added

### 2026-11-06 - Validate optional Progress weekdays

- Progress time ranges can now save unique weekday selections. Missing or empty selections retain everyday behavior for existing settings, so no migration or user action is required. Invalid weekday values are rejected with the rest of the settings update.

### 2026-10-30 - Persist independent Progress countdown sessions

- Progress accepts a countdown duration per instance and stores sessions by add-on ID, separate from the numeric Timer. Native commands start, pause, reset, restore, and finish those sessions; state changes reach all clock windows and Settings. Invalid durations are rejected, and removed or changed countdowns discard their old session. Older settings files load with an empty session map. Live Windows interaction verification remains open.

### 2026-10-30 - Validate repeatable Progress add-ons

- Saved settings now accept multiple Progress instances with date or daily-time mode, valid date bounds, ordered same-day time ranges, and an auto-hide flag. Invalid options are rejected without changing other settings. Existing saved add-ons need no migration; live Windows behavior still needs review.

### 2026-10-29 - Request published updates from Microsoft Store

- Packaged Settings can now query available Store packages and ask Windows to download and install an update with the Settings window as dialog owner. Direct builds reject these commands and keep the GitHub browser reminder. Store-signed installation remains to be tested; no settings migration is required.

### 2026-10-29 - Persisted language and Windows UI language detection

- Existing settings files now default to System language; users can save English, Simplified Chinese, Traditional Chinese, or Japanese. The tray Quit label and tooltip follow that choice, and direct and MSIX builds read the Windows UI language for System default. No user action is required.

## Changed

### 2026-11-06 - Allow Progress overlaps on separate weekdays

- Native settings validation now accepts overlapping time periods when their weekday selections do not intersect. It still rejects overlaps on a shared day, treats missing weekday selections as every day, and requires periods sorted by start time. Existing settings need no migration.

### 2026-10-30 - Lock Progress minutes after first Start

- A Progress countdown now remembers that it was started even after Pause or restart. Its duration stays fixed until it finishes or is reset. Older running or elapsed countdown sessions recover this lock when loaded; numeric Timer controls are unchanged.

### 2026-10-30 - Accept optional Progress appearance settings

- Saved Progress instances may now include a percentage switch and independent bar length and thickness values. Older instances without these fields still load; invalid values are rejected. No migration or user action is required.

### 2026-10-29 - Explain a missing WebView2 Runtime

- TopClock checks for Evergreen WebView2 before creating windows. If missing, a native message directs the user to Microsoft's runtime download page and the app exits. This adds no bundled runtime. No action is required where WebView2 is installed; clean Windows 10 behavior still needs verification.

### 2026-10-29 - Route sign-in and release actions by package identity

- MSIX builds now use the declared Windows StartupTask for the sign-in switch, including Windows' user-disabled state. Direct builds keep the Run key. Packaged builds cannot open the GitHub installer release page. The saved settings schema and native clock behavior are unchanged. No action is required for direct-build users; installed MSIX behavior still needs validation.

### 2026-10-29 - Separate native runtime responsibilities

- The binary entry point now delegates to a library runtime. Settings persistence, display windows, input monitoring, Timer actions, commands, startup registry handling, and tray setup have separate Rust modules. Command and event names, saved settings, and clock behavior are unchanged. No operator action is required.

## Fixed

### 2026-11-06 - Observe outside input for clock menu dismissal

- The existing monitor now requests per-clock menu dismissal on new outside mouse-button presses and foreground changes. Presses within the HWND send logical coordinates so the frontend can dismiss clicks in transparent padding as well. Held buttons and releases do not repeatedly dismiss; input is observed without capture.
- Three new tests cover button transitions, focus baselines, and negative-origin physical bounds; all 25 Rust tests passed. Live cross-app and mixed-DPI acceptance remains in the [frontend checklist](../../../src/doc/backlog.md). No migration, capability change, or user action is required.

### 2026-11-06 - Recover clock stacking order without restarting

- Visible clocks now reassert native topmost order every two seconds and after returning from hidden state, without activation, movement, resizing, or changes to click-through styles. This repairs both lost topmost status and coverage by another topmost window; exclusive-fullscreen games remain outside the guarantee.
- Added native Windows regression tests for competing topmost windows, forced demotion, preserved geometry/input styles/focus, and hidden/minimized exclusions. Full game, tray, Ctrl interaction, and multi-monitor acceptance remains in the [backlog](backlog.md). No settings migration or operator action is required.

### 2026-10-29 - Preserve saved positions beyond display edges

- Restoring a display clock no longer pushes a saved origin back inside monitor bounds. This keeps intentionally placed edge positions when reopening or reconnecting a display. No operator action is required.

### 2026-10-27 - Apply click-through on first visible monitor pass

- The clock now reconciles its native click-through style immediately after showing the window, so a newly launched build does not require a Ctrl interaction before clicks pass through. Style changes also refresh the Windows frame while retaining `WS_EX_LAYERED`, preserving the earlier first-Ctrl white-background fix. No operator action is required.

### 2026-10-25 - Direct Win32 click-through toggle preserving layered window style

- Replaced Tao's `window.set_ignore_cursor_events` with direct Win32 `SetWindowLongPtrW` extended style modification (`set_click_through`), preserving `WS_EX_LAYERED` while toggling only `WS_EX_TRANSPARENT`. This prevents Windows DWM from falling back to an opaque white GDI redirection bitmap when Ctrl is pressed.
- Set `WEBVIEW2_DEFAULT_BACKGROUND_COLOR` to `0` at application start to ensure WebView2 default backing surface is transparent.

## Added

### 2026-10-29 - Center visible clock windows

- Added a Clock-tab command that centers each visible clock on its own display and saves the new positions. Disabled displays keep their prior positions and visibility. A failed move or save is reported to Settings. No operator action is required.

### 2026-10-29 - Per-display clock windows and positions

- TopClock now creates a clock on every connected desktop display by default, detects connected and removed displays, and persists visibility and position for each display independently. Windows display target paths are used as identities with a display-slot fallback. Existing single-clock positions migrate to the matching display. Appearance, add-ons, Timer and shortcuts remain shared. No operator action is required.

### 2026-10-29 - Open settings folder

- Added a native command that opens the directory containing TopClock's settings file in Explorer for the General tab. It creates the directory if needed and reports launch errors. No operator action is required.

### 2026-10-27 - Optional Date and Region display settings

- Added validation for Date weekday and Region label switches while keeping earlier add-on records valid. The minimum saved size is now 10%, and newly migrated legacy Timers start at 30%. Existing saved add-on sizes are not changed. No operator action is required.

### 2026-10-27 - Add-on persistence, Timer sessions and optional global shortcuts

- Added a validated ordered add-on list for Date, multiple Region clocks and Timer in [addons.rs](../addons/mod.rs) and [config model](../config/model.rs). Existing enabled Timer settings migrate to a Countdown instance; malformed add-on data can be discarded while preserving valid clock appearance.
- Added durable Timer Start/Pause, Reset, resume-after-restart and countdown completion state. Timer state is separate from add-on appearance and broadcasts `timer-state-changed`.
- Added per-action enable switches, off by default, and system-wide Windows hotkey registration in [hotkeys.rs](../input/hotkeys.rs). Registration failures are shown in Settings. The configured interaction modifier remains active. The default Quit binding changes to `Ctrl+Alt+Q`; older `Ctrl+Q` defaults migrate. No operator action is required.

### 2026-10-26 - Shortcut settings and configurable interaction modifier

- Added `ShortcutSettings` to `ClockSettings` in [config model](../config/model.rs) with serde default fallbacks for `interaction_modifier` ("Ctrl"), `open_settings` ("Ctrl+,"), `quit` ("Ctrl+Q"), `timer_toggle` ("Ctrl+Shift+S"), and `timer_reset` ("Ctrl+Shift+R").
- Added validation for `interaction_modifier` (accepting "Ctrl", "Alt", or "Shift") and shortcut string length/control character limits.
- Updated `start_monitor` in [main.rs](../main.rs) to poll the dynamically configured modifier virtual key code (`VK_CONTROL`, `VK_MENU`, or `VK_SHIFT`) via `GetAsyncKeyState`.
- Added unit tests in `settings.rs` validating shortcut serialization round-trip, empty string acceptance (no shortcut), and invalid modifier rejection.

### 2026-10-25 - Release reminder command and auto-update setting

- Added `open_release_page` Tauri command in [main.rs](../main.rs) that opens the GitHub releases download page in the default web browser, eliminating internal dropper/updater code.
- Added `auto_check_updates` boolean setting (defaulting to true) to `ClockSettings` in [config model](../config/model.rs) with serde default fallback for existing config files.
- Added unit tests in `settings.rs` validating serialization and roundtrip of `auto_check_updates`.

### 2026-10-24 - Legacy settings migration

- Added automatic migration from legacy `%APPDATA%\com.maxtc.topclock\settings.json` to `%APPDATA%\topclock\settings.json` during setup if the new settings file does not yet exist.

### 2026-10-24 - Startup key name and tray tooltip update

- Updated [main.rs](../main.rs) registry Run key identifier from `OnTopClock` to `TopClock`.
- Updated system tray tooltip to `TopClock · Click for settings`.

### 2026-10-22 - Larger clock size range

- Accepted saved clock sizes up to 200 pixels and rejected larger values. No operator action is required.

### 2026-10-22 - Independent animation settings

- Persisted and validated separate colon and number change animation choices. Either can be set to None without disabling the other. Older settings files missing these fields reset to defaults. No operator action is required.

### 2026-10-22 - Installed font enumeration

- Added a command that lists font families installed in Windows for the Clock tab. No operator action is required.

### 2026-10-22 - Clock settings schema

- Added saved outline thickness, installed font name, time layout, AM/PM visibility and animation choice. Invalid values are rejected.
- Moved settings types and validation into `settings.rs` to keep native window behavior separate. Older files without the new fields reset to defaults; users can reapply preferences. No other operator action is required.

### 2026-10-22 - Folder documentation

- Added this folder's architecture, workflow, changelog and backlog documents for native behavior.
- No operator action is required.
### 2026-12-11 - Add native notification service

- Added a separate SQLite notification history and queue, one synchronized Timer popup per active clock display, generated bundled sounds, read and acknowledgment actions, snooze, and retention. Duplicate popup actions are guarded by the active notification ID; no external audio file or executable is loaded.
