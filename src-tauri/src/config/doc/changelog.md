# Configuration changelog

### 2026-12-23 - Identify new installations for sign-in launch

- Startup now checks both current and legacy settings locations before enabling sign-in launch on first run. Existing settings files, including files requiring recovery, keep their Windows startup choice. No settings schema change or user action is required.

### 2026-12-23 - Store optional clock background

- Added an off-by-default clock background switch and a validated 0–100% transparency value. Existing files load with the background off and a 16% value; no migration or user action is required.

### 2026-12-12 - Choose the response behavior

- Added a default-on Continue on return preference for Counter AFK. Older settings files receive the default; expiry still stops and removes idle time.

### 2026-12-12 - Save Counter grace duration

- Added a validated 1–60-minute response window, defaulting to five minutes for older settings files.

### 2026-12-12 - Save Counter AFK preference

- Added a default-on Counter setting and bounded idle timeout. Older files load with 60 minutes; no migration or operator action is required.

### 2026-12-07 - Save tutorial seen state and welcome language

- Fresh configurations offer the guide once, while older files without the field remain uninterrupted. The welcome language saves through the normal validated settings path; no migration or operator action is required.

### 2026-12-07 - Save interaction activation mode

- Added a validated `shortcuts.interaction_activation_mode` field for Ctrl, Alt, and Shift with an Immediate default and three choices. Prior `shift_activation_mode` files remain readable; a removed `near_hold` value loads as Near clock. The existing save and broadcast path is unchanged.

### 2026-12-03 - Broadcast Counter collection after disable

- The settings save path now emits the complete Counter collection after stopping the selected balance on disable, matching the updated Counter command and event contract.

### Changed

#### 2026-11-19 - Save Clock visibility preferences

- Added defaults and percentage validation for baseline transparency and the hourly and half-hourly display flags. Older settings files remain compatible; no migration is needed.

#### 2026-11-19 - Coordinate Counter disable with database state

- A settings change that disables a running Counter now stages a SQLite Stop, replaces JSON, then commits the Stop. JSON writes use a synced temporary file. The old `counter_session` field is still read for first import but is no longer written. Existing settings migrate automatically; an older binary cannot read the new Counter balance after downgrade.

#### 2026-11-17 - Target one paired member from menu and palette

- `set_addon_enabled` now changes only the requested instance, including inside a pair. The Settings group control saves both flags through the existing `update_settings` path. Validation, session reconciliation, rollback, and settings events remain shared; no new saved field is required.

#### 2026-11-17 - Group configuration code and add folder documentation

- The same saved fields, validation, recovery, and Settings commands now have one source folder. Existing `settings.json` files and frontend command names require no user action.

Earlier configuration history remains in the [Rust application changelog](../../doc/changelog.md).
### 2026-12-11 - Save notification preferences

- Added validated notification settings with legacy-safe defaults, Timer overrides, five read-retention choices, and 1–120-minute snooze. History remains separate from `settings.json`.
- Timer completion temporarily saves a pending notification ID with its session so an interrupted database insert can resume after restart without creating a duplicate.
