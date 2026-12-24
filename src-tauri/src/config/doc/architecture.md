# Configuration architecture

## Counter Today only (2026-12-23)

[ClockSettings](../model.rs) stores `counter_today_only` as a default-false app-wide Counter display preference beside Direction glow. It is serialized in `settings.json`, not in Counter instance options or `topclock.db`; older settings files continue to display the all-time balance.

## Clock background preferences (2026-12-23)

[ClockSettings](../model.rs) stores `clock_background_enabled` (false for new and older files) and `clock_background_transparency_percent` (16 by default). [Validation](../validation.rs) bounds the percentage to 0–100. The ordinary `update_settings` save, preview, and event flow applies; the fields do not change window transparency or click-through.

`ClockSettings.counter_afk_stop_enabled` defaults to true, `counter_afk_idle_minutes` to 60, `counter_afk_grace_minutes` to 5, and `counter_afk_continue_on_return` to true for older JSON. [validation.rs](../validation.rs) accepts 1–240 idle minutes and 1–60 grace minutes. The return switch changes only the response path; expiry still stops and corrects the run. These app-wide Counter fields do not enter instance options or `topclock.db`.

`PersistedConfig.tutorial_seen` is separate from the flattened `ClockSettings`: new configurations start false, and older files missing the field deserialize as true. [tutorial/mod.rs](../../tutorial/mod.rs) marks it true before hiding the guide. The `set_tutorial_language` command updates only the language field through the existing validated save and broadcast path, so a welcome-screen choice does not overwrite other Settings edits.

`ShortcutSettings.interaction_activation_mode` stores `immediate`, `hold`, or `near` for the selected Ctrl, Alt, or Shift key; missing fields default to `immediate`. [validation.rs](../validation.rs) rejects other values. The model reads the prior `shift_activation_mode` key as an alias and maps its removed `near_hold` value to `near`, then writes only the new field. The [input monitor](../../input/doc/architecture.md) owns runtime timing and proximity; the saved setting contains no transient key state.

[commands.rs](../commands.rs) emits the full Counter collection after a settings save disables its running selected balance. This matches `get_counter_state` and `counter_action`; the native database still stages the Stop beside the JSON save and commits before broadcasting. See the [Counter architecture](../../addons/doc/architecture.md) for the schema and selected-balance invariant.

`ClockSettings` in [model.rs](../model.rs) now saves a 0–100 `default_transparency_percent` and off-by-default `show_only_on_hour` and `show_on_half_hour` flags. Serde defaults keep older settings files at full-time, fully opaque display. [validation.rs](../validation.rs) rejects percentages above 100. [Frontend visibility policy](../../../../src/doc/architecture.md) consumes these fields; this folder does not hide native windows or change input handling.

This folder owns the saved `settings.json` shape, validation, load recovery, and Settings commands. See the [Rust application architecture](../../doc/architecture.md) for startup and cross-folder ownership.

| File | Responsibility |
| --- | --- |
| [model.rs](../model.rs) | `ClockSettings`, `ShortcutSettings`, display preferences, session-containing `PersistedConfig`, Serde defaults, and the legacy Timer flag |
| [validation.rs](../validation.rs) | Settings, shortcut, preset, and add-on constraints applied to user saves and loaded settings |
| [store.rs](../store.rs) | Detect current or legacy saved settings, copy the legacy path, recover JSON, normalize add-ons/sessions, and write files |
| [commands.rs](../commands.rs) | Tauri Settings commands, shared settings-change transaction, rollback, and change events |
| [tests.rs](../tests.rs) | Serialization, default, validation, and compatibility tests |
| [mod.rs](../mod.rs) | Module declarations; no persisted state |

`PersistedConfig` flattens `ClockSettings` into the existing top-level JSON object. It stores per-display positions and Timer/Progress sessions. The legacy `counter_session` field is accepted for one-time [database import](../../addons/counter_db.rs) but omitted from new JSON writes; the Counter database is authoritative after import. Add-on-specific rules remain in [addons](../../addons/doc/architecture.md); physical monitor and window management remain in [displays](../../displays/doc/architecture.md). The targeted `set_addon_enabled` command changes one instance, even when paired; `update_settings` saves a Settings group switch's two flags together.

On startup, `store::load_config` reads or recovers the file, applies legacy migrations, validates settings, and normalizes sessions. `lib.rs` opens the Counter database before rewriting JSON. `commands::update_settings` and `set_addon_enabled` validate under the config lock and reconcile Timer/Progress. If a disabled Counter is running, they stage its stop in SQLite, save JSON, then commit SQLite before publishing events. A JSON failure rolls back SQLite; a SQLite commit failure attempts to restore prior JSON. Startup closes any abandoned database run at the last checkpoint, including a crash between the two files. Other domains still call `store::save_config`; it now writes and syncs a temporary file before replacing `settings.json`.

Before loading, `lib.rs` calls `store::has_prior_settings` to distinguish a new installation from an existing current or legacy settings file. An existing file counts as prior settings even when its contents need recovery. This classification is used only to initialize the Windows sign-in launch state after a successful first save; it adds no JSON field. See the [platform startup service](../../platform/doc/architecture.md).

There is no authentication or network service in this folder. The Tauri command boundary accepts settings from webviews and validates them before writing. Callers hold the config mutex when modifying and saving shared state. JSON and SQLite are separate files and cannot commit atomically; startup recovery and user-initiated failure handling are described in the [parent workflow](../../doc/workflow_diagram.md).
`ClockSettings.notifications` stores defaults for delivery, bundled sound, force flags, read retention, Timer snooze minutes, and per-add-on overrides. An add-on choice of `inherit` uses the global mode or sound; force flags replace explicit add-on choices. Missing fields deserialize to the current defaults, so older settings files open without an upgrade step. [validation.rs](../validation.rs) bounds snooze to 1–120 minutes and accepts only registered mode, sound, and retention values. Notification history itself is in a separate SQLite file owned by [the native service](../../doc/architecture.md).

`PersistedConfig.pending_timer_notification_ids` is a list of UUIDs saved beside the Timer session between finished countdowns and their successful notification inserts. It is omitted from JSON when empty. The native Timer monitor retries pending IDs after restart; SQLite accepts each once. A user reset of the Timer session cannot erase a pending alert.
