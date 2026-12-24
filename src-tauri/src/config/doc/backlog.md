# Configuration backlog

Use disposable current and legacy settings files for native persistence and failure checks. Serde and validation tests cover defaults and bounds, but not Windows readback or disk faults.

- [ ] Save `counter_today_only` and the Clock background switch/percentage, reopen Settings, restart, and reject a write. Confirm the prior switch, percentage, clock appearance, and position return after failure.
- [ ] For a genuinely new profile, confirm sign-in launch is enabled after the first save. Existing current or legacy files, including recoverable ones, must retain their Windows choice after startup, failed save, and restart; see [platform acceptance](../../platform/doc/backlog.md).
- [ ] Verify Counter AFK idle/grace/return defaults and nondefault values across restart and an active prompt; check invalid values are rejected. See the [native Counter backlog](../../addons/doc/backlog.md).
- [ ] Check first-run guide Skip/Finish and welcome language through restart, legacy `tutorial_seen`, and failed writes; see [tutorial acceptance](../../tutorial/doc/backlog.md#first-run-and-replay-verification).
- [ ] Check Ctrl/Alt/Shift activation modes through reopen, restart, failed save, legacy Immediate default, and Shift-specific migration. Check Clock visibility persistence and rollback through the [frontend checklist](../../../../src/doc/backlog.md#clock-visibility-live-acceptance).
- [ ] Disable a running nondefault Counter balance and confirm only that balance stops after persistence, other balances remain, and WebViews receive the collection event. Fault JSON replacement, SQLite commit, and exit between them to verify two-file recovery at the last durable checkpoint.
- [ ] Save a mixed pair through targeted menu/palette and Combined controls, then restart and compare. A pre-change build may flatten the pair but should keep both members; see [combined acceptance](../../../../src/doc/backlog.md#combined-add-on-live-acceptance).
- [ ] Verify notification force switches, Timer overrides, retention, and snooze preferences through restart and failed-save readback. Older binaries may drop unknown nested notification fields when they save.

The [Rust application backlog](../../doc/backlog.md) tracks broader persistence and write-failure acceptance.
