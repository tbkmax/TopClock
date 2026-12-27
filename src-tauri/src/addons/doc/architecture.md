# Native add-on architecture

## Progress range names and countdown (2026-12-27)

`progress.rs` accepts an optional trimmed, nonempty range name up to 40 characters. It tolerates a previously saved Boolean `show_range_name` as an inert compatibility field; new frontend instances omit it. Older saved ranges and options remain valid. Countdown sessions and Timer validation are unchanged.

## Timer visibility option (2026-12-24)

[timer.rs](../timer.rs) accepts an optional Boolean `show_after_start` in Timer instance options. New frontend instances save false; older instances without the field remain valid and behave as off. The preference changes frontend clock visibility only, so `timer_options` still returns mode and duration and a switch edit does not reconcile or reset `TimerSession`. Start, Pause, completion, and Reset retain their existing durable action and event paths.

## Todo panel background option (2026-12-23)

[registry.rs](../registry.rs) permits an optional Todo `background_transparency_percent` integer from 0 to 100 alongside the existing horizon, project, and sort options. Older instances without it remain valid; the frontend uses 16% as the visual fallback. The option is saved with the instance in the ordinary settings JSON and never enters `todo.db` or task actions.

[timer.rs](../timer.rs) sets the existing serialized `TimerSession.has_started` flag when Timer starts or pauses. [actions.rs](../actions.rs) sets it for preset starts and includes it in mode/preset reset confirmation, including a pause recorded at zero milliseconds. Reset and a confirmed mode change clear it through the existing default session. Older saved Timer sessions still deserialize without the flag; the frontend treats elapsed or finished state as started. This session behavior introduced no new command or migration.

[counter_afk.rs](../counter_afk.rs) owns Counter's saved idle threshold, grace duration, and return choice. The worker reads these on each observation. Timely input keeps counting by default; the alternate choice calls the existing cutoff transaction. After either timely return result, it pauses for at most 1.3 seconds while a visible popup confirms detection; Windows events remain queued with their original timestamps. Expiry always stops at the last input. A grace edit adjusts an open prompt's deadline. [counter_db.rs](../counter_db.rs) closes a run at a monotonic cutoff, saving signed balance, measured duration, run end, and event together. The Windows observer and notification service remain shared infrastructure.

[counter_db.rs](../counter_db.rs) now offers a read-only chart projection over the selected Default or named balance. It returns every run intersecting a requested timestamp lower bound, the earliest run time, revision, and an opening balance derived by subtracting the returned completed run durations from the durable state. The existing 1,000-run history-list command remains unchanged. The chart projection adds no SQLite table or schema version and leaves the v2-compatible Default tables and named-balance storage intact. Its unit tests live in the sibling [counter_db_tests.rs](../counter_db_tests.rs), compiled only for tests; runtime database ownership remains in `counter_db.rs`.

## Named Counter balances

[counter_db.rs](../counter_db.rs) retains the schema v2 `counter_state` row (`id = 1`), `counter_run`, and `counter_event` as the authoritative Default balance. Additional named balances live in `counter_profile_state`, `counter_profile_run`, and `counter_profile_event` in the same `topclock.db` file. `counter_meta` stores the selected ID, a cached next ordinal, and Default's optional custom name. Add computes its ordinal from the highest remaining profile, so deleting the highest allows that number to be used again and deleting all profiles restarts at 1; existing ordinals and names never change. The cached ordinal is refreshed on add and delete, including for older databases with a stale high value. `PRAGMA user_version` remains 2 so the immediately preceding v2 build can read and change Default while ignoring additional balances. There is no duplicated Default balance to reconcile. Add and Select stop the current run before changing selection. Each run table enforces one open run within its group; new-build actions also check the other group before starting. Rename accepts 1–40 visible characters. Confirmed Delete and Reset remove only the targeted balance's data. The single Counter add-on's format option in `settings.json` applies to all balances.

The preceding v2 build never reads `counter_meta.default_name`, so it shows its old generic Counter label. Its Count, Stop, and Reset SQL leaves that metadata untouched. The [compatibility test](../counter_db.rs) now renames Default before those v2 operations and checks that the name remains visible after reopening in the new build. This tests the storage contract; a real older executable remains a separate live check.

[counter.rs](../counter.rs) returns the collection from `get_counter_state`, `counter_action`, and `counter_manage`, and emits it through `counter-state-changed`. Actions may supply an expected selected ID to reject a stale Settings Reset. On startup the new build closes any abandoned run in either storage group at its last durable balance, including after an older build was opened. A later, adoption-gated migration to one schema is planned in the [rollout plan](../../../../doc/feature/COUNTER_COMPATIBILITY_ROLLOUT.md); it is not part of this release.

[todo.rs](../todo.rs) owns a versioned, separate `todo.db` schema for task occurrences. Completion records remain visible for three minutes, then appear in the archive query. Schema 5 stores calendar series separately: a daily monitor generates occurrences through the configured horizon independent of completion. Undo preserves other occurrences; this-and-future deletion deactivates the series while retaining completed history. The original monthly anchor is retained, and large missed batches await an explicit Keep or Skip decision. The registry validates the singleton Todo option and excludes it from pairs.

[counter.rs](../counter.rs) exposes the collection command and event while validating the configured singleton add-on. [counter_db.rs](../counter_db.rs) owns each signed balance, open run, reset epoch, transition events, and selected-balance run query in `topclock.db`. Count up/down and Stop commit state, run, and event in one SQLite transaction before `counter-state-changed` is emitted. A confirmed Reset deletes the selected balance's runs and events, zeros it, and advances its epoch in one transaction. The state retains its latest Reset action ID for retry protection. The database imports the old JSON balance once, without inventing earlier runs. On an unclean restart it closes an abandoned run at the last durable checkpoint with zero additional measured time. [config commands](../../config/commands.rs) coordinates an explicit disable with the JSON settings save; removing the add-on retains database balances. `stop_on_quit` records a final stopped value before exit. Timer and Progress remain in JSON and retain their separate behavior. Counter's optional instance `format` is `hms` or `dhm`; older empty options remain valid. The app-wide glow intensity stays in `ClockSettings`, and display format never enters `topclock.db`.


[actions.rs](../actions.rs) also owns Timer mode and preset transactions. The mode operation accepts either compiled mode and resets a started, running, or elapsed Timer after confirmation; the preset operation accepts a minute value only from `timer_countdown_presets` and only in countdown mode, then resets and starts. Each warning has its own saved dismissal flag. Both restore settings and the singleton Timer session on write failure and broadcast settings and Timer state on success. [config model](../../config/model.rs) defaults the Timer fields for old files; [configuration validation](../../config/validation.rs) checks both Timer and Progress lists through one helper.

The serialized [AddonPair](../instance.rs) holds two adjacent instance IDs and a shared size percentage; it does not own type options, sessions, enabled state, or actions. `valid_pairs` allows Date, Region clock, Timer, and Counter members with identical placement and independent enabled flags, and enforces unique membership. Progress remains ineligible. The parent [settings loader](../../config/store.rs) can dissolve stale links while keeping both flat instances; normal settings saves reject invalid links.

[actions.rs](../actions.rs) now owns the atomic Progress preset restart in addition to toggle/reset. It accepts only an enabled countdown ID and a value from shared `ClockSettings.progress_countdown_presets`, requires confirmation when a session is running or has elapsed time unless warnings are dismissed, resets and starts that one session, and saves the duration and optional dismissal in the same config write. A write failure restores prior settings and the selected session; success emits settings and Progress-session events. Other IDs and the numeric Timer are unaffected.

This folder contains compiled add-on validation, session calculations, and the shared native action service. The [Rust application architecture](../../doc/architecture.md) owns startup, settings persistence, commands, and Win32 behavior.

| Module | Responsibility |
| --- | --- |
| [mod.rs](../mod.rs) | Internal compatibility re-exports and tests |
| [registry.rs](../registry.rs) | Static known-kind lookup, instance limits, and validator selection |
| [instance.rs](../instance.rs) | Serialized `AddonInstance` and optional `AddonPair`, IDs, common constraints, pair invariants, total limit |
| [date.rs](../date.rs), [region_clock.rs](../region_clock.rs) | Type options validation |
| [timer.rs](../timer.rs), [progress.rs](../progress.rs) | Type options, action application, and type-specific settings cleanup |
| [counter.rs](../counter.rs) | Counter command/event adapter, legacy session shape, and quit stop |
| [counter_db.rs](../counter_db.rs) | SQLite schema, migration, transactional state and history, monotonic interval measurement |
| [counter_db_tests.rs](../counter_db_tests.rs) | Counter database tests, including v1/v2 compatibility and named-balance behavior |
| [session.rs](../session.rs) | Existing `TimerSession` calculations and Progress duration lock |
| [actions.rs](../actions.rs) | Typed Timer/Progress target resolution, save rollback, and successful event publication |
| [runtime.rs](../runtime.rs) | Tauri Timer and Progress command adapters and completion checks called by the clock input monitor |

The JSON field names, optional defaults, limits, and Timer migration remain unchanged except that `counter_session` is read only for first database import and omitted from new JSON writes. `timer_session` and `progress_timer_sessions` keep separate storage and event paths. [config commands](../../config/commands.rs) owns the settings transaction: it validates, reconciles Timer and Progress, coordinates a Counter stop when disabled, and emits after durable success. [config store](../../config/store.rs) still loads legacy settings and normalizes sessions; semantically invalid add-on data can still clear the add-on list, an existing recovery limitation.

[runtime.rs](../runtime.rs) retains the public Tauri command functions and main-window completion monitor. Commands and global shortcuts enter [actions.rs](../actions.rs), which checks current target and enabled state, applies a typed action, persists, and emits only after success. Type helpers do not write the config independently. No network access, credential storage, or plugin loader is introduced. The Timer preset fields extend the saved settings schema with defaults for older files.
Timer is the first producer of the shared [native notification service](../../doc/architecture.md). After a countdown normalizes, its finished session and pending notification UUID save together; the service publishes that ID and clears the pending field. A restart retries the same UUID without a duplicate record. Todo publishes optional overdue alerts and actionable missed-repeat batch notices through the same notification service; Progress does not publish notifications. The Timer session remains finished when the notification's Stop action acknowledges the alarm; Snooze schedules a notification record without restarting the Timer session.

## Todo List improvements (2026-12-13)

`todo.rs` owns schema 5 task occurrence migrations and scoped task mutations; `todo_management.rs` owns projects, tags, graph invariants, transfer, and manual order; `todo_recurrence.rs` owns calendar generation and overdue scans. Completion never controls recurrence. No project is nullable membership and a valid dependency group. The two-week default generation horizon follows the existing add-on option.

## Todo display correction (2026-12-21)

The Todo option validator accepts the legacy horizon value plus optional project_id and sort values. It rejects unknown keys and invalid sort choices. Recurrence still reads the legacy horizon value, defaulting to two weeks.
