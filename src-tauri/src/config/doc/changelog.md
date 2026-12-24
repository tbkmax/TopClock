# Configuration changelog

## 2026-12-23

- Added default-off `counter_today_only`; older settings keep the all-time Counter display without migration.
- Added a default-off clock background and validated 0–100% transparency, defaulting to 16% for older files.
- First-run sign-in launch now checks both current and legacy settings locations. Existing files, including recoverable files, keep their Windows startup choice.

## 2026-12-11 to 2026-12-12

- Added Counter Away detection defaults and validation: idle timeout defaults to 60 minutes, grace to five minutes, and Continue on return is on. Existing files load without migration.
- Added notification preferences with legacy-safe defaults, Timer overrides, retention choices, and bounded snooze duration. Notification history stays outside `settings.json`; a pending Timer notice ID supports restart recovery.

## 2026-12-03 to 2026-12-07

- Added tutorial seen state, welcome language, and interaction activation mode. Older profiles do not unexpectedly open the guide; former `shift_activation_mode` and `near_hold` values remain readable.
- Disabling a running Counter now broadcasts its full collection after the selected balance is stopped.

## 2026-11-17 to 2026-11-19

- Counter disable stages a SQLite Stop, replaces the synced JSON settings file, and then commits the Stop. Legacy `counter_session` is read for first import but no longer written. An older binary cannot read new Counter balances after downgrade.
- Added Clock visibility defaults and bounds. `set_addon_enabled` targets one member of a pair, while the Settings group control writes both through `update_settings`.
- Grouped configuration code and created this folder's documentation without changing command names or requiring a settings migration.

Earlier configuration history is in the [Rust application changelog](../../doc/changelog.md).
