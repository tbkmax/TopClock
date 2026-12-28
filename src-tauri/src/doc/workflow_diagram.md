# Rust workflows

At startup `lib.rs` opens and migrates `todo.db` before starting the Todo worker; schema 8 repairs task instances belonging to previously removed series. The worker checks archive eligibility and pruning each minute, independently of the display instance; retention commands can preview and save the policy immediately. The Recurring tab calls series commands through the same database lock. A successful cleanup or series removal emits the existing `todos-changed` snapshot. See [add-on workflow](../addons/doc/workflow_diagram.md).


## Timer finish visibility (2026-12-28)

Main monitor normalizes completion and saves its deadline with a pending notice ID → popup Snooze or Stop saves a matching Timer visibility hold before acknowledgment → `timer-state-changed` refreshes clock displays. A switch edit uses the ordinary settings transaction; Reset clears the hold. See the [add-on](../addons/doc/workflow_diagram.md) and [notification](../notifications/doc/workflow_diagram.md) workflows.

## Progress settings and display (2026-12-27)

A Progress settings save checks optional range names; unnamed old ranges remain valid. A previously saved `show_range_name` Boolean is accepted but has no display effect. Frontend-only wheel interactions still dispatch the existing Progress action and settings paths.

Tray setup and saved-language updates resolve the existing native effective language, then choose native menu and tooltip strings. The [frontend localization gate](../../../scripts/check-i18n.mjs) checks shared names before packaging; [window and tray workflows](../windows/doc/workflow_diagram.md) own the native actions.

During startup and later display reconciliation, native builders load the page paths emitted by [Vite](../../../vite.config.js) under `dist/windows/`. The main clock, secondary clocks, Settings, and auxiliary windows keep their existing state and event flows.

The AFK worker reads the saved idle and grace minutes, return choice, and local Windows signals, then publishes a prompt. Timely input keeps the run by default or commits a corrected Stop under the alternate choice. It saves and announces either return result, pauses up to 1.3 seconds for the popup transform, then restores any interrupted notice. Expiry always commits a corrected Stop before `counter-state-changed` and closes without a return animation. It reevaluates an open prompt against current settings each observation.

Notification delivery reserves one active ID inside the service gate, then creates a transparent popup near the bottom-right of each visible clock display's work area while holding that gate for the WebView's initial read. The clock monitors maintain corner placement and ordinary click input. Stop or Snooze from any copy resolves that active ID once. Settings Delete removes the selected record and, for Timer, all unacknowledged Timer snoozes in one transaction; if the active row was removed, all popup copies close before delivery continues. Settings Clear all removes all history and pending snoozes, clears the saved Timer publication queue, and closes popup copies. Display removal destroys its popup while leaving the SQLite record intact. See [the notification workflow](../notifications/doc/workflow_diagram.md).

When the Settings Chart card opens, `get_counter_chart(from_utc_ms)` holds the Counter database lock for a read and returns selected run transitions plus an opening balance computed from the durable state. Counter actions still commit through their existing transaction and broadcast `counter-state-changed`; the chart then reads again. The query never modifies SQLite or `settings.json`, so clock, tray, Ctrl interaction, and position restore paths do not change.

Startup saves the loaded configuration and starts an asynchronous Windows sign-in enable request if this was a new profile and the save succeeded. It then creates WebViews, reconciles displays, and asks [tutorial/mod.rs](../tutorial/doc/workflow_diagram.md) to show the guide if `tutorial_seen` is false. Existing config files default that missing flag to true. First-run detection checks both current and legacy settings paths before loading; an existing profile does not change the OS startup state. This path does not move or resize clock windows. See the [platform workflow](../platform/doc/workflow_diagram.md#first-run-sign-in-launch).

The interaction activation choice follows the normal Settings save and broadcast path for all supported modifier keys. Each clock's native input poll reads it, samples physical window bounds and cursor proximity, applies the hold and editor-focus rules, then updates clock/panel click-through and emits `ctrl-state`. The [input workflow](../input/doc/workflow_diagram.md) details the state transitions; Todo task storage and editor commands do not change.

Counter management enters through `counter_manage`, writes `topclock.db`, and emits the full collection after commit. Clock, menu, and Settings consume the same event; the [Counter workflow](../addons/doc/workflow_diagram.md#balance-selection) owns selection, Stop, and Reset ordering.

A Counter format edit follows the ordinary `update_settings` validation and save route. [Counter validation](../addons/counter.rs) accepts `hms`, `dhm`, and older empty options; it does not change the Counter action, event, or database workflow.

Opening Settings runs the [window work-area fit](../windows/doc/workflow_diagram.md) after show and unminimize but before focus. The same 64:35 geometry rule applies to native edge and corner dragging. The pure fit calculation has small and negative-origin monitor tests; no configuration or clock position is written by this route.

## Following Todo panel

The display manager creates a hidden panel for each Todo-enabled clock. The clock reports the Settings-defined slot center and nearby row edges, and the panel reports its Alpine-rendered size. The input monitor keeps it in that slot if clear, moves it beside the clock if blocked, fits it within the active monitor, and shows it once both reports are ready. Modifier transitions change both windows' click-through styles. The panel does not save or move the clock position.

## Local Rust panic reports

```mermaid
sequenceDiagram
    participant App as lib.rs
    participant Log as diagnostics.rs
    participant Disk as App config directory
    App->>Log: Initialize with settings path
    Log->>Disk: Remove topclock.log and topclock.log.old if present
    alt Normal operation and exit
        Note over App,Disk: No diagnostic file write
    else Rust panic after initialization
        App->>Log: Panic hook supplies source location
        Log->>Disk: Replace topclock-crash.log
    else Native access violation or early failure
        Note over Log,Disk: No app-owned crash report is guaranteed
    end
```

The app stores no routine activity or normal-exit markers. The panic report contains only metadata and a bounded source location, and it stays available until a later Rust panic replaces it or someone deletes it. Legacy log deletion is best effort and retries on a later launch if a file is locked. Native faults need separate Windows crash evidence. See [diagnostics.rs](../diagnostics.rs) and [input architecture](../input/doc/architecture.md).

Startup upgrades and opens `todo.db`, then creates the editor and clock webviews. Todo create, update, complete, uncomplete, and delete commands serialize through the Todo mutex, commit in SQLite, and emit `todos-changed`; archive reads remain separate. Settings changes continue through the JSON transaction. Input monitoring and position restore retain their existing paths.

Clock visibility preferences follow the [configuration save workflow](../config/doc/workflow_diagram.md). The native clock monitor continues to emit modifier and proximity events for visible windows; the frontend applies the saved content opacity. Neither menu nor palette window uses the clock container opacity.

Counter Reset is a destructive database transaction in [counter_db.rs](../addons/counter_db.rs): it deletes the selected balance's events and runs, zeros that state, and commits before `counter-state-changed`. Confirmation is required by [counter.rs](../addons/counter.rs) and the database action validator; rejection or failed commit leaves the old data intact.

The Rust crate is organized into [configuration](../config/doc/workflow_diagram.md), [displays](../displays/doc/workflow_diagram.md), [input](../input/doc/workflow_diagram.md), [windows](../windows/doc/workflow_diagram.md), [platform services](../platform/doc/workflow_diagram.md), and [add-ons](../addons/doc/workflow_diagram.md). Each folder documents its own state and command flow; [lib.rs](../lib.rs) registers those commands and starts the runtime monitors.

Counter Details' Direction glow slider saves the app-wide `counter_halo_intensity_percent` field through the existing `update_settings` flow. [Settings validation](../config/validation.rs) accepts 0–100; [config model](../config/model.rs) defaults missing older values to 50. Counter instance options remain empty, and the preference does not modify the separate Counter session or its action event. See the [native add-on workflow](../addons/doc/workflow_diagram.md#counter-state-and-normal-quit).

## Mouse palette window lifecycle

```mermaid
sequenceDiagram
    participant Windows
    participant Monitor as palette.rs
    participant State as ClockState.config
    participant Window as palette WebView
    Monitor->>State: Read palette_enabled and palette_key
    Windows->>Monitor: Hold key for 120 ms without another modifier or Tab
    Monitor->>Window: Fit to current physical monitor; show without focus; set click-through
    Monitor-->>Window: palette-open and palette-move coordinates
    alt Key released
        Monitor-->>Window: palette-release with final position
        Monitor->>Window: Hide immediately
        Window->>Window: Dispatch or cancel while hidden
    else Menu opened, combination pressed, Escape, or mouse click
        Monitor-->>Window: palette-cancel; hide
    end
```

The saved fields are validated by [configuration validation](../config/validation.rs); the thread and pointer are transient. [palette.rs](../input/palette.rs) owns the native window/input boundary. [Frontend palette code](../../../src/palette/doc/workflow_diagram.md) owns the three-ring selection and existing action dispatch. The monitor samples state every 20 ms, so very short presses do not open it.

When the Settings sector is selected, the palette-only command checks visibility. Hidden or minimized Settings is shown; visible Settings receives a close request so its page can flush unsaved edits before hiding. This route does not change the other Settings open commands.

For a Timer or Progress choice requiring confirmation, the palette calls `open_palette_confirmation` in [menu_window.rs](../windows/menu_window.rs). That request stores the selected instance/choice IDs and uses the cursor as the menu anchor. [menu.js](../../../src/menu/menu.js) resolves the current choice and shows the same confirmation panel used by Ctrl-right-click. Cancel makes no native change; Confirm enters the existing validated action transaction.

## Clock menu enabled-state transaction

```mermaid
sequenceDiagram
    participant Menu as menu.js
    participant Command as config/commands.rs
    participant Config as ClockState config
    participant Disk as settings.json
    participant CounterDB as topclock.db
    Menu->>Command: set_addon_enabled(id, enabled)
    Command->>Config: Lock and change only the requested ID
    alt Unknown ID or invalid settings
        Command-->>Menu: Error without write
    else Valid change
        Command->>Config: Reconcile Timer and Progress sessions
        opt Disabling a running Counter
            Command->>CounterDB: Stage Stop
        end
        Command->>Disk: Replace settings.json
        alt Write fails
            Command->>Config: Restore previous settings and sessions
            Command-->>Menu: Error
        else Write succeeds
            Command->>CounterDB: Commit staged Stop if present
            Command-->>Menu: Saved settings and changed events
        end
    end
```

The typed command and the existing whole-settings `update_settings` share [save_settings_change](../config/commands.rs). The targeted command changes one member without submitting a stale copy of the full configuration; Settings saves a Combined switch as one whole-settings update of both flags. This command does not change the separate Settings page's 80 ms draft-save behavior; its pending full snapshot can still race a menu switch.

The Counter command and normal quit path are detailed in the [native add-on workflow](../addons/doc/workflow_diagram.md). Settings removal leaves the database Counter state intact, even if it is running; re-adding the display exposes it again. An explicit disable stages a SQLite stop before JSON replacement and commits after it. Menu, tray, and shortcut Quit use `quit_app`, which stops a running Counter before saving clock position and exiting. [lib.rs](../lib.rs) also applies this stop on other Tauri exit requests. Timer and Progress keep their existing restart rules.

Counter pair validation follows the existing [native add-on pair workflow](../addons/doc/workflow_diagram.md#pair-validation): `update_settings` accepts an eligible adjacent Counter and another Date, Region clock, or Timer instance, while their sessions remain independent.

## Timer menu transactions

`timer_set_mode` and `timer_set_preset` enter the shared action service in [addons/actions.rs](../addons/actions.rs). Under the config lock it verifies an enabled Timer, validates the mode or Timer-only preset, and requires confirmation when a running or elapsed session would be cleared unless that choice's warning was dismissed. Mode changes reset to an idle session; presets set the duration and start from zero. It saves once, restores the previous settings and session on failure, and emits `clock-settings-changed` plus `timer-state-changed` only after success. Settings mode changes use the same command. The two warning preferences remain independent; [frontend workflow](../../../src/doc/workflow_diagram.md#timer-menu-mode-and-preset) covers the confirmation UI.

## Paired add-on settings

```mermaid
sequenceDiagram
    participant UI as Settings webview
    participant Save as config/commands.rs
    participant Validator as addons/instance.rs
    participant Disk as settings.json
    UI->>Save: update_settings(addons, addon_pairs)
    Save->>Validator: Validate instances and adjacent pair links
    alt Invalid draft
        Validator-->>UI: Error; retain saved settings
    else Valid draft
        Save->>Disk: Persist settings and sessions
        Save-->>UI: clock-settings-changed
    end
```

At startup, [config store](../config/store.rs) removes invalid pair links after loading and keeps valid flat instances. A malformed pair field defaults to an empty list. This protects the downgrade path without changing command or session names. The existing save rollback still applies to a write failure.

For `progress_timer_set_preset(id, minutes, confirmed_reset, dont_show_again)`, Rust holds the config lock, verifies membership in the shared preset list and an enabled countdown with that ID, and rejects replacement of a running or elapsed session without confirmation unless the warning is already dismissed. It updates only that add-on's duration and session, starts from zero, optionally persists warning dismissal, and writes once. Failure restores prior settings and session. Success emits `clock-settings-changed` and `progress-timer-states-changed` to all webviews, so Settings and all clock menus redraw from the same saved state.

## Startup persistence failure

```mermaid
sequenceDiagram
    participant App as lib.rs
    participant Config as config/store.rs
    participant Windows as Clock windows
    App->>Config: Load and normalize settings
    App->>Config: Save startup configuration
    Config-->>App: Success or write error
    opt Write error
        App->>App: Log error and retain loaded settings
    end
    App->>Windows: Create windows and reconcile displays
```

[display module](../displays/mod.rs) also logs a failed legacy position-migration save and keeps the migrated in-memory position. User-triggered saves still report errors to their callers. See the [package architecture](../../doc/architecture.md) for startup dependencies.

## Separate menu window and input observation

```mermaid
sequenceDiagram
    participant Clock as Clock webview
    participant Native as menu_window.rs
    participant Menu as Menu webview
    participant Monitor as interaction.rs
    Clock->>Native: open_clock_menu(client anchor)
    Native->>Menu: clock-menu-open(request ID and screen anchor)
    Menu->>Native: show_clock_menu(request ID and content size)
    Native->>Native: Fit menu inside nearest display
    Monitor->>Menu: dismiss-menu on outside press or focus change
    Menu->>Native: close_clock_menu(request ID)
```

`ClockState` stores the current menu request and owning clock in memory. The native input monitor compares pointer presses against the separate menu HWND, while each clock remains click-through unless the modifier is held. A visible menu temporarily prevents that clock's topmost refresh from covering it. Stale request IDs cannot close a newer menu. The monitor samples every 30 ms, so a very short nonactivating click can still be missed. [menu_window.rs](../windows/menu_window.rs) tests fitting against negative-origin and edge displays.

## Clock topmost recovery

```mermaid
sequenceDiagram
    participant Monitor as interaction.rs per-clock monitor
    participant UI as Tauri UI thread
    participant Windows as Win32 window manager
    loop Existing 30 ms monitor poll
        alt Clock hidden
            Monitor->>Monitor: Reset topmost refresh timestamp
        else First visible poll or two seconds elapsed
            Monitor->>UI: topmost::schedule_refresh(clock)
            UI->>UI: Resolve current HWND
            alt Still visible and not minimized
                UI->>Windows: SetWindowPos(HWND_TOPMOST, no activation/move/resize)
                Windows-->>UI: Success or error logged to stderr
            end
        end
    end
```

[topmost.rs](../windows/topmost.rs) bypasses the cached framework topmost flag, restoring order even when another topmost window covers a clock that still has `WS_EX_TOPMOST`. The callback checks visibility again so queued work does not show a disabled display or restore a minimized window. A dispatch failure is logged by [interaction.rs](../input/interaction.rs); retry waits for the next two-second interval. The timestamp is per-monitor in-memory state and is discarded when that clock's monitor exits. Existing input polling, proximity events, position persistence, and display lifecycle continue independently. UI stalls can delay recovery; competing overlays may obscure the clock again. No global OS event hook or additional thread is installed.

## Progress add-on save boundary

```mermaid
sequenceDiagram
    participant Settings
    participant Command as config/commands.rs
    participant Validator as addons/ validators
    participant Store as config/store.rs
    participant Clocks as clockApp windows
    Settings->>Command: update_settings with Progress instances
    Command->>Validator: valid_settings and valid_addons
    alt Valid options
        Command->>Store: Persist settings.json
        Command->>Clocks: clock-settings-changed
    else Invalid options or write failure
        Command-->>Settings: Error, previous settings retained
    end
```

[addons/](../addons/doc/architecture.md) accepts multiple Progress instances within the shared 16-instance limit. It validates date, daily time, and countdown modes, their bounds, auto-hide, optional appearance fields, and optional per-range weekday arrays. Missing or empty weekday arrays mean every day, so older saved ranges remain valid. Time ranges stay ordered by start time; overlapping hours are valid only for disjoint weekday sets. Missing appearance fields from older saved instances remain valid. [config commands](../config/commands.rs) saves only validated settings, rejects duration changes after first Start until finish or Reset, prunes sessions when a countdown mode or duration is removed, and rolls back memory on write failure. Date and daily time bars derive from local time. Countdown sessions are stored by add-on ID in `PersistedConfig`, separate from the numeric Timer. `progress_timer_action` saves Start/Pause or Reset and emits `progress-timer-states-changed`; the monitor normalizes completed sessions. Type-specific cleanup now runs in [progress.rs](../addons/progress.rs) through the same settings transaction. The diagram omits the Settings preview event and countdown action, described in the [frontend workflow](../../../src/doc/workflow_diagram.md).

```mermaid
sequenceDiagram
    participant UI as Settings or clock
    participant Rust as addons/runtime.rs and addons/actions.rs
    participant File as settings.json
    UI->>Rust: progress_timer_action(id, toggle or reset)
    Rust->>File: Save session for id
    Rust-->>UI: progress-timer-states-changed
    loop Clock monitor
        Rust->>Rust: Normalize completed countdowns
        Rust->>File: Save finished sessions
        Rust-->>UI: progress-timer-states-changed
    end
```

## Windows language and saved preference

```mermaid
sequenceDiagram
    participant Windows
    participant Rust as locale.rs and settings.rs
    participant Settings as settingsApp
    participant Tray as tray.rs
    participant Clocks as clockApp windows
    Windows->>Rust: Preferred UI language
    Settings->>Rust: get_system_locale and get_settings
    Rust-->>Settings: UI locale and saved preference
    Settings->>Clocks: clock-settings-preview with language
    Settings->>Rust: update_settings
    Rust->>Rust: Validate and save settings.json
    Rust->>Tray: Update Quit label and tooltip if language changed
    Rust->>Clocks: clock-settings-changed
```

The [native locale command](../platform/locale.rs) reads the current user's Windows UI preference in both direct and MSIX processes. The saved value is only `system` or one of four supported language tags; the frontend resolves `system` and formats Date weekdays. Failed validation or save leaves the old setting and tray text in place. See [frontend localization](../../../src/doc/architecture.md).

The General tab calls `open_settings_folder` in [window_commands.rs](../windows/window_commands.rs). The command derives the folder from `ClockState.settings_path`, creates it if necessary, and asks Explorer to open it. Directory or process launch errors return to Settings; this flow does not write `settings.json`.

The sign-in toggle uses [startup.rs](../platform/startup.rs). `is_packaged` probes the process package identity. Packaged builds query the manifest's `TopClockStartup` task and request enablement or disable it through Windows; direct builds continue to read and write the `TopClock` Run value. If Windows disabled the task as a user action, the enable request reports that state and leaves it disabled. Settings reads the authoritative state after a toggle. The Store update UI uses the same package identity query to select [store_updates.rs](../platform/store_updates.rs) instead of the direct-build GitHub release page.

```mermaid
sequenceDiagram
    participant Settings
    participant Rust as store_updates.rs
    participant UI as Settings window UI thread
    participant Store as Microsoft Store
    Settings->>Rust: check_store_updates
    Rust->>UI: Create StoreContext with Settings HWND
    UI->>Store: Get available package updates
    Store-->>Settings: Available or up to date
    Settings->>Rust: install_store_update when available
    Rust->>UI: Request download and install
    UI->>Store: Show permission dialog and install
    Store-->>Settings: Completed, canceled, or error
```

The installation command rechecks availability before requesting installation, so a stale button can return up to date. The Store owns the package and permission dialog. This path needs a Store-signed two-version check; direct builds can only open the GitHub release page.

```mermaid
sequenceDiagram
    participant UI as Settings
    participant Rust as startup.rs
    participant Windows as Windows startup state
    UI->>Rust: get_startup_enabled or set_startup_enabled
    Rust->>Windows: Probe package identity
    alt MSIX package
        Rust->>Windows: Get TopClockStartup task
        Rust->>Windows: Read state or request enable/disable
    else Direct build
        Rust->>Windows: Read or update HKCU Run value
    end
    Windows-->>Rust: State or error
    Rust-->>UI: Enabled value or error
```

The `TopClockStartup` declaration is generated by [Build-Msix.ps1](../../../scripts/Build-Msix.ps1). The diagram excludes installed-package behavior that still needs manual verification.

Before Tauri creates any windows, [webview_runtime.rs](../platform/webview_runtime.rs) asks the WebView2 loader for an installed Evergreen runtime version. If unavailable, it shows a native message with Microsoft's download page and exits. This check applies to package and direct builds.

The display manager in [display module](../displays/mod.rs) polls connected desktop displays every two seconds. [display identity](../displays/identity.rs) matches GDI names to active Windows target paths. Enabled displays receive separate clock windows, while one `ClockSettings` and `TimerSession` remain shared. A per-display preference stores visibility and a position relative to that display's origin; absent preferences mean visible.

The core Rust types in [config model](../config/model.rs) and [state.rs](../state.rs) own durable configuration and live window state.

```mermaid
classDiagram
    class ClockState {
      menu_open: Mutex~HashSet_String~
      config: Mutex~PersistedConfig~
      settings_path: PathBuf
      hotkey_errors: Mutex~Vec_String~
      active_displays: Mutex~HashMap_String_ActiveDisplay~
      main_display_id: Mutex~Option_String~
    }
    class PersistedConfig {
      settings: ClockSettings
      position: Option~ClockPosition~
      displays: HashMap~String_DisplayPreference~
      timer_session: TimerSession
      progress_timer_sessions: HashMap~String_TimerSession~
    }
    class DisplayPreference {
      visible: bool
      position: Option~ClockPosition~
    }
    class ClockSettings {
      colon_animation: String
      number_animation: String
      font_color: String
      outline_color: String
      outline_width: f32
      font_size: u8
      font_family: String
      twenty_four_hour: bool
      show_ampm: bool
      time_layout: String
      auto_check_updates: bool
      palette_enabled: bool
      shortcuts: ShortcutSettings
      timer_addon_enabled: bool
      addons: Vec~AddonInstance~
      timer_reset_warning_dismissed: bool
    }
    class ShortcutSettings {
      interaction_modifier: String
      palette_key: String
      open_settings: String
      open_settings_enabled: bool
      quit: String
      quit_enabled: bool
      timer_toggle: String
      timer_toggle_enabled: bool
      timer_reset: String
      timer_reset_enabled: bool
    }
    class AddonInstance {
      id: String
      kind: String
      enabled: bool
      placement: String
      size_percent: u8
      options: Value
    }
    class TimerSession {
      running: bool
      elapsed_ms: u64
      started_at_ms: Option~u64~
      finished: bool
      has_started: bool
    }
    class ClockPosition {
      x: i32
      y: i32
    }
    ClockState --> PersistedConfig : owns
    PersistedConfig --> ClockSettings : includes
    ClockSettings --> ShortcutSettings : includes
    ClockSettings --> AddonInstance : ordered instances
    PersistedConfig --> TimerSession : includes
    PersistedConfig --> ClockPosition : optional
    PersistedConfig --> DisplayPreference : by display identity
```

Names and fields match [config model](../config/model.rs), [addons/](../addons/doc/architecture.md), and [state.rs](../state.rs). [config store](../config/store.rs) writes the config to `settings.json`; `menu_open` and hotkey errors are in-memory only. `timer_addon_enabled` is a retained legacy migration field, set false after migration.
The `options` value contains `format` and optionally `show_weekday` for Date, or `time_zone` and optionally `show_label` for Region clock. [addons/](../addons/doc/architecture.md) accepts missing optional switches for older files, requires booleans when present, and validates sizes from 10% to 100% before the save flow below proceeds.

```mermaid
sequenceDiagram
    participant UI as Settings UI
    participant Rust as update_settings
    participant File as settings.json
    participant Clock as Clock UI
    UI->>Rust: update_settings(settings)
    Rust->>Rust: Validate appearance, add-on instances, timer changes and shortcuts
    alt Invalid
        Rust-->>UI: Error
    else Valid
        Rust->>File: Write config
        alt Write fails
            Rust->>Rust: Restore previous settings
            Rust-->>UI: Error
        else Write succeeds
            Rust->>Clock: clock-settings-changed
            Rust-->>UI: Saved settings
        end
    end
```

Before selection, the Settings UI calls `get_font_families` in [fonts.rs](../platform/fonts.rs). It enumerates the Windows font table, removes duplicate family names, and returns an error if enumeration fails; it does not write configuration. [config commands](../config/commands.rs) validates changes and calls [config store](../config/store.rs) to save. Window-position saves in [display module](../displays/mod.rs) use the same file. The background monitor in [interaction.rs](../input/interaction.rs) polls Windows input and window geometry every 30 ms. Each visible poll reconciles the actual HWND click-through style with the current modifier. `set_click_through` changes `WS_EX_TRANSPARENT` while retaining `WS_EX_LAYERED` and refreshes the native frame only when the styles differ, including after a webview operation changes them without a modifier event. The monitor also emits modifier and proximity events. It calls [Timer runtime](../addons/runtime.rs) to normalize a completed Timer on the main window.


```mermaid
sequenceDiagram
    participant User
    participant Win as Windows hotkey service
    participant Rust as hotkeys.rs and addons/actions.rs
    participant File as settings.json
    participant Clock as Clock UI
    User->>Win: Press enabled Timer binding
    Win->>Rust: WM_HOTKEY
    Rust->>Rust: Toggle or reset TimerSession
    Rust->>File: Save session
    Rust->>Clock: timer-state-changed
    alt Countdown reaches zero
        Rust->>File: Save finished session
        Rust->>Clock: timer-state-changed
    end
```

The hotkey service sends only successfully registered bindings. Timer session state survives restart by storing accumulated milliseconds and the last start epoch; the UI formats the current value from that state. The configured interaction modifier is polled separately and never has an off switch.

## Display reconciliation

```mermaid
sequenceDiagram
    participant Windows as Windows display configuration
    participant Manager as reconcile_displays
    participant Rust as set_display_enabled
    participant File as settings.json
    participant Clock as Clock windows
    participant Settings as Settings UI
    Manager->>Windows: Read active target paths and display bounds
    Manager->>File: Read per-display visibility and relative positions
    Manager->>Clock: Create or hide windows for connected displays
    Manager->>Clock: Restore each saved origin relative to its display
    Manager->>Settings: displays-changed
    Settings->>Rust: set_display_enabled(id, enabled)
    Rust->>File: Save selected display visibility
    Manager->>Clock: Reconcile changed visibility on next poll
    Clock->>File: Save only its display-relative position after drag
    Settings->>Rust: reset_clock_positions()
    Rust->>Clock: Center each currently visible clock from its physical size
    Rust->>File: Save centered display-relative positions
```

The manager polls every two seconds and creates a secondary clock only for an enabled connected display. Windows without a target path use a GDI slot identity. The `main` and Settings windows stay allocated even when hidden; disconnected secondary clocks are destroyed. Reset skips clocks that are not currently visible and leaves disabled display preferences unchanged. If moving a clock or saving the config fails, the command tries to put moved windows back and reports the error. `clock-settings-changed` and `timer-state-changed` remain application-wide, while proximity and modifier events target an individual clock.
Timer normalization first saves its finished session, then publishes one typed notification. The service inserts it in `notifications.db` and shows the same ID in a popup for every visible clock display; one bundled sound plays per notice. Popup Stop acknowledges the completed alarm, Snooze atomically acknowledges it and schedules one future record, and a second display's stale action returns without repeating either operation. The popup has no close button; the current record remains in the inbox until retention or explicit deletion. A once-per-second native tick delivers due snoozes and deletes old read records only after any required acknowledgment. Sound-only delivery leaves a record unread. See [Settings workflow](../../../src/settings/doc/workflow_diagram.md) for inbox controls.

## Todo List improvement flow (2026-12-13)

Application startup opens Todo and notification stores → starts the Todo monitor → commands mutate SQLite → `todos-changed` and notification events reach webviews.
