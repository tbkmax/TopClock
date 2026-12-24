# Configuration workflow

## Counter Today only (2026-12-23)

Counter Appearance switch → `update_settings` → JSON save → `clock-settings-changed`. Missing `counter_today_only` deserializes to false, while true tells clock WebViews to read the existing chart projection. Counter actions and stored runs are unchanged.

Clock tab → draft switch or percentage → `update_settings` → [validation](../validation.rs) → JSON save → existing `clock-settings-changed` event. A missing field deserializes to the off switch and 16% setting; an invalid percentage is rejected through the existing settings error path.

The Counter AFK card saves its switch, return choice, and durations through `update_settings`; validation and JSON persistence precede the normal settings event. The native worker reads these preferences at its next observation. A changed grace duration adjusts an active question's deadline, and a changed return choice applies to the next timely response. Turning AFK off dismisses the question without changing the balance.

The tutorial welcome screen calls `set_tutorial_language`, which validates and saves a cloned current settings value, then publishes `clock-settings-changed`. `finish_tutorial` writes `tutorial_seen` through the same atomic JSON writer before the guide hides. The seen flag is outside whole-settings updates; see [tutorial workflow](../../tutorial/doc/workflow_diagram.md).

Selecting an Interaction activation mode in Settings enters the existing preview and `update_settings` save queue. Native validation accepts three codes, JSON stores the code in `shortcuts`, and settings events update the input monitor on its next poll for any selected modifier. Missing values read as `immediate`; the prior Shift-specific field is accepted and normalized on load. Failed writes use normal Settings readback. See the [native input workflow](../../input/doc/workflow_diagram.md) for timing, proximity, and editor focus rules.

When a Settings save disables a running Counter, the command stages a Stop for the selected balance, saves JSON, commits SQLite, then broadcasts the full Counter collection. A failure restores settings or rolls back the transaction as before. Other balances are retained.

The Clock tab sends the three visibility fields through the existing `update_settings` command. Validation checks the percentage, persistence writes them with the other flattened `ClockSettings` fields, and the normal settings event updates all clock webviews. Missing fields on an older JSON file default to 0%, false, and false. There is no timer or native window state to reconcile for these preferences.

The model is durable; `ClockState` owns its in-process copy. See the [parent workflow](../../doc/workflow_diagram.md) for application startup and other command paths.

At process startup, [store.rs](../store.rs) checks for either the current `settings.json` or the legacy `com.maxtc.topclock/settings.json` before copying or recovering either file. Only when both are absent does `lib.rs` treat the configuration as new. The Windows sign-in initialization follows a successful save and is described in the [platform workflow](../../platform/doc/workflow_diagram.md).

## Ownership

```mermaid
classDiagram
    class PersistedConfig {
      settings
      displays
      timer_session
      progress_timer_sessions
      legacy_counter_session
    }
    class ClockSettings {
      shortcuts
      addons
      addon_pairs
    }
    class ClockState {
      config
      settings_path
      counter_db
    }
    ClockState --> PersistedConfig : mutex-protected copy
    PersistedConfig --> ClockSettings : flattened in JSON
```

[model.rs](../model.rs) defines the saved types; [state.rs](../../state.rs) owns the mutex and path. The diagram omits fields not needed to show ownership.

## Settings save

```mermaid
sequenceDiagram
    participant UI as Webview
    participant Command as commands.rs
    participant State as ClockState.config
    participant Disk as settings.json
    participant Counter as topclock.db
    UI->>Command: update_settings or set_addon_enabled
    Command->>State: Lock, validate, reconcile Timer/Progress
    alt Invalid change
        Command-->>UI: Error without write
    else Valid change
        opt Disabling a running Counter
            Command->>Counter: Stage Stop in SQLite transaction
        end
        Command->>Disk: Replace settings.json
        alt Write fails
            Command->>Counter: Roll back staged Stop
            Command->>State: Restore prior settings and sessions
            Command-->>UI: Error
        else Write succeeds
            Command->>Counter: Commit staged Stop if present
            Command-->>UI: Settings and changed events after commit
        end
    end
```

[commands.rs](../commands.rs) emits after successful writes. A database commit failure after JSON replacement attempts to restore prior JSON; startup recovery closes any abandoned run at the last durable balance after a crash. [store.rs](../store.rs) reads legacy Counter JSON only for database import. There is no authorization step beyond existing Tauri command permissions described by the [package architecture](../../../doc/architecture.md).

`set_addon_enabled` targets one ID even when it belongs to an `AddonPair`; `update_settings` accepts both changed flags from the Settings group control. Both use the sequence above. Mixed enabled flags pass pair validation, and disabling a Timer or Counter still follows its own session reconciliation rule.
Notification preference changes follow the existing validated `update_settings` transaction and `clock-settings-changed` broadcast. Runtime publication reads a copy of the saved preferences, resolves global force flags over the add-on mode and sound, then writes a notification to SQLite. No inbox action writes `settings.json`; it changes only the notification database.
