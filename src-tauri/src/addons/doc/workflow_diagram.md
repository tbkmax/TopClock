# Native add-on workflows

## Main monitor completion pass (2026-12-28)

Every 30 ms, the main monitor checks the current Timer and each borrowed Progress countdown entry. A Timer that is not due skips rollback copies; when it is due, the shared session normalization, save, pending-notification publication, and event path run as before. Progress reads configured IDs without a temporary map, then normalizes its existing sessions and saves only after a change. Other clock monitors return before these main-only completion checks.

## Todo retention and recurring controls (2026-12-28)

```mermaid
sequenceDiagram
    participant Settings
    participant Todo as todo_recurrence.rs / todo_retention.rs
    participant DB as todo.db
    Settings->>Todo: Preview retention choice
    Todo->>DB: Record group eligibility; count expired rows
    alt Existing rows would be deleted
        Todo-->>Settings: Count for confirmation
        Settings->>Todo: Confirm and save choice
    else No immediate deletion
        Settings->>Todo: Save choice
    end
    Todo->>DB: Save preference; prune eligible groups
    Todo-->>Settings: todos-changed after deletion
    Settings->>Todo: Pause, resume, or remove series
    Todo->>DB: Remove rule and future templates; detach existing tasks
    Todo-->>Settings: todos-changed with one-time task instances
```

The [retention service](../todo_retention.rs) checks connected occurrence groups on completion and each worker pass. An unfinished member clears the group's clock; completed groups retain the first durable ready time. Deleting the final unfinished member starts the clock. The worker checks every minute and after a preference save. Pause keeps the rule visible and Resume uses existing generation, including its Keep/Skip notice above 20 missed occurrences. Remove hides and deactivates the rule, clears future link templates, and converts every generated instance to a one-time task without removing task or occurrence-link rows. The same conversion repairs previously removed series at schema 8 migration. Previously stopped rules remain visible for removal. The diagram omits the separate JSON display settings path.

## Progress names and controls (2026-12-27)

Settings saves validate each Progress range's optional name. A previously saved name-visibility Boolean is accepted for compatibility and has no display effect. Existing unnamed ranges remain untouched on disk and receive their Controls fallback in the frontend.

## Timer visibility settings validation (2026-12-24)

Settings save → `valid_addons` → Timer `valid_options`: require mode and duration, and accept optional Boolean `show_after_start` and `hide_finished_after_30_seconds`. The normal settings transaction saves and broadcasts either preference without changing the native session. On countdown completion, normalization records the exact deadline; the main monitor saves a matching notice ID with the session and pending publication. A matching Snooze or Stop later saves a visibility hold and emits `timer-state-changed`; Reset clears the fields. The clock's Timer definition decides whether to hide its row from options, time, and session snapshot; native Timer actions remain unchanged.

Todo On-top Display slider → Settings save → [registry validation](../registry.rs) accepts optional integer 0–100 → JSON settings event → Todo panel updates its background. No Todo database transaction or window command participates in this visual preference.

Timer Start records `has_started` in the saved session. Pause retains it even when elapsed time rounds to zero, so Settings keeps the live face and locks the duration wheels. Reset clears it and returns to the editable setup state. The existing mode and preset transactions require reset confirmation for a started session unless their warning preference was dismissed; a confirmed mode change clears the session.

After the saved idle minutes without input (60 by default), Counter asks if the user is present. Timely input during the saved grace minutes (five by default) keeps the session running by default; the alternate return choice stops at the last input. Both paths publish a durable result, show the return animation briefly, then dismiss the prompt. Prompt expiry stops at that cutoff without a return animation. A grace edit changes the deadline of an open question on the next observation. Sleep, lock, screen saver, and display off close at the transition. A stale event cannot stop a newer run.

`get_counter_chart` reads the currently selected profile under the existing database lock. It selects runs whose end is at or after `from_utc_ms`, includes an open run, and reconstructs the balance at the beginning of that returned sequence from the durable balance and completed signed durations. The frontend supplies the live endpoint from its current Counter session. Count, Stop, Reset, and selection retain their existing transactions and events; the chart query performs no write or migration.

## Balance selection

Settings calls `counter_manage` to add, select, rename, or confirm deletion. Add uses one more than the highest ordinal among current profiles, or 1 when only Default remains; the calculation ignores a stale cached next ordinal from older data. Add and Select commit a Stop for the running balance, including elapsed time, then change `counter_meta.selected_id`. Rename changes only a name. Delete removes a nondefault balance and its history, selecting Default first if necessary, and refreshes the cached next ordinal without renaming survivors. Each successful command emits the full collection. `counter_action` checks an expected selected ID when supplied, then applies Count up/down, Stop, or confirmed Reset to that balance. Default uses the unchanged v2 tables; added balances use separate tables. New-build actions check both groups before starting and each run table has an open-run index. The Settings format option is shared across balances.

Renaming Default writes only `counter_meta.default_name`. The preceding v2 build ignores that table when it counts or resets Default, so the name is hidden there and reappears when the new build reads the collection. The [compatibility test](../counter_db_tests.rs) exercises that ordering with the v2 SQL.

A create/edit validates name, description, due date, recurrence, and weekdays before SQLite writes. Complete updates one occurrence and inserts a successor in one transaction only if that occurrence holds `recurrence_head`. Uncomplete clears its completion timestamp without removing any successor or restoring the head; delete removes only the selected row. Mutations broadcast the current task list. Archive membership is computed from the three-minute completion timestamp, so restart does not reset it. Schema v1 upgrades in a transaction by marking the newest row per series and carrying the first due-date day as its monthly anchor.

## Counter state and normal quit

A confirmed Reset follows the same command boundary but deletes only the selected balance's event and run rows in one SQLite transaction: v2 `counter_event`/`counter_run` for Default or `counter_profile_event`/`counter_profile_run` for an added balance. It zeros and stops that state row, increments its reset epoch, and stores its latest Reset action ID for retry protection. A rejected or failed Reset leaves state and history intact. The action emits the collection event only after commit.

```mermaid
sequenceDiagram
    participant UI as Menu or Settings
    participant Rust as counter.rs
    participant Disk as topclock.db
    participant Windows as All webviews
    UI->>Rust: counter_action(action, confirmed_reset)
    Rust->>Rust: Validate enabled Counter and capture wall/monotonic time
    alt Count up/down or Stop
        Rust->>Disk: Transaction: state, event, close/open run
    else Confirmed Reset
        Rust->>Disk: Transaction: delete selected events/runs; zero selected state
    end
    alt Commit fails
        Rust-->>UI: Error
    else Commit succeeds
        Rust-->>Windows: counter-state-changed
    end
    UI->>Rust: Quit through common helper
    Rust->>Disk: Commit final stopped balance and run
    Rust->>Rust: Exit only after successful Counter save
```

[counter.rs](../counter.rs) adapts the Tauri commands and [counter_db.rs](../counter_db.rs) owns the SQLite transaction. [window_commands.rs](../../windows/window_commands.rs) supplies the common quit helper for menu, tray, and shortcut entry points. [lib.rs](../../lib.rs) also stops a running Counter on another Tauri exit request. If the process terminates without an exit request, database startup closes the abandoned run at its last durable balance with zero additional measured time. The diagram omits separate position persistence, which remains in the quit helper.

Removing Counter through Settings changes only the add-on list. Its database state keeps its balance and continues running if it was running; adding Counter again exposes it. An explicit disable stages a database stop, saves JSON settings, then commits the stop. A failed JSON save rolls back SQLite; a failed SQLite commit attempts to restore JSON. After a crash between files, startup treats a disabled JSON instance as stopped at the durable checkpoint. The quit helper stops a running Counter even when its add-on instance is absent.

The Counter inspector saves `options.format` through the ordinary settings update route. [counter.rs](../counter.rs) accepts `hms`, `dhm`, or older empty instance options; an invalid value rejects the save. The Counter Details slider saves the app-wide `counter_halo_intensity_percent` through that route. [configuration validation](../../config/validation.rs) checks 0–100, while [config model](../../config/model.rs) defaults a missing field to 50. Neither preference changes CounterSession or the action event above.


For a Timer mode or preset choice, [actions.rs](../actions.rs) rechecks the enabled Timer and session under the config lock, then requires confirmation if a started, running, or elapsed session would be discarded unless that choice's warning was dismissed. A mode choice writes the new mode and an idle session; a preset choice writes its duration and a running session. If saving fails, prior settings and Timer session are restored with no event. Success emits both settings and Timer session events. Progress continues using its per-ID transaction and session map.

## Pair validation

```mermaid
classDiagram
    class ClockSettings {
      addons
      addon_pairs
    }
    class AddonInstance {
      id
      kind
      enabled
      placement
      size_percent
    }
    class AddonPair {
      left_id
      right_id
      size_percent
    }
    ClockSettings --> AddonInstance : ordered flat list
    ClockSettings --> AddonPair : optional pair links
    AddonPair --> AddonInstance : two adjacent IDs
```

[instance.rs](../instance.rs) validates pair references, eligibility (Date, Region clock, Timer, or Counter), shared placement, scale, and uniqueness before a settings save. Either member may be disabled independently. Progress remains ineligible. [config store](../../config/store.rs) keeps valid flat instances when pair links are stale after loading. Pair metadata is durable; row rendering is derived in the frontend, while Counter's session remains separate.

The Progress preset action reads the selected instance and shared preset list under one config lock, checks whether an existing session needs confirmation, then writes its option duration and new running session together. On write failure it restores the prior settings and session and emits nothing. On success it broadcasts the settings snapshot and all Progress sessions; the frontend's single reactive host updates Start/Pause labels by instance ID.

```mermaid
classDiagram
    class AddonInstance {
      id: String
      kind: String
      enabled: bool
      placement: String
      size_percent: u8
      options: Value
    }
    class AddonKind {
      Date
      RegionClock
      Timer
      Progress
      Counter
      valid_options()
    }
    class TimerSession {
      running: bool
      elapsed_ms: u64
      started_at_ms: Option~u64~
      finished: bool
      has_started: bool
      normalize()
      toggle()
      toggle_progress()
    }
    class ActionTarget {
      Timer
      Progress
    }
    class CounterSession {
      value_ms: i64
      running: bool
      direction: i8
      started_at_ms: Option~u64~
    }
    AddonInstance --> AddonKind : validated by
    ActionTarget --> TimerSession : selects session
    AddonKind --> CounterSession : Counter command snapshot
```

These names correspond to [instance.rs](../instance.rs), [registry.rs](../registry.rs), [session.rs](../session.rs), and [actions.rs](../actions.rs). The diagram omits persistence, which remains in the application service.

```mermaid
sequenceDiagram
    participant Entry as Tauri command or hotkey
    participant Service as actions.rs
    participant Type as timer.rs or progress.rs
    participant Store as config/store.rs
    participant UI as All webviews
    Entry->>Service: Typed target and toggle/reset
    Service->>Service: Resolve current enabled instance
    alt Invalid target or action
        Service-->>Entry: Error, no mutation
    else Valid
        Service->>Type: Apply session calculation
        Service->>Store: Save configuration
        alt Write fails
            Service->>Service: Restore previous session
            Service-->>Entry: Error
        else Write succeeds
            Service->>UI: Existing timer/progress event
            Service-->>Entry: Saved session
        end
    end
```

[config commands](../../config/commands.rs) separately asks type modules to reconcile cloned sessions before replacing durable settings. Disabling Progress retains its countdown session; removing, changing mode, or changing duration can remove it. Timer uses its existing different reset rules. The [parent workflow](../../doc/workflow_diagram.md) covers load recovery and settings broadcasts.
The main native monitor normalizes a finished Timer countdown and saves a pending notification UUID with the session. A successful settings-file save triggers publication of that ID; a failed save restores the prior in-memory running session so completion can retry. After SQLite accepts the ID, the monitor clears it in settings. A restart or failed clear retries the same ID, and SQLite ignores the duplicate. The notification service handles display popups and actions independently of the Timer state event. Progress countdown normalization remains unchanged.

## Todo List improvement flow (2026-12-13)

At launch and local date changes, the monitor generates independent occurrences through the configured horizon, cloning only same-generation series edges. More than 20 missed dates pauses generation for Keep/Skip. Task commands transact before broadcasting snapshots; overdue scans publish once per active task.

## Todo display correction flow (2026-12-21)

Settings update -> Todo option validator -> saved project and sort; recurrence reads horizon independently of the panel display.
