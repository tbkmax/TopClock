# Configuration backlog

- [ ] **Live-check first-run classification:** In disposable current and legacy config directories, confirm a genuinely new profile enables Windows sign-in launch after the first settings save, while either existing file leaves the prior Windows state untouched. Check a failed startup settings save and restart. The file-presence unit test covers classification; packaged Windows startup state remains in the [platform acceptance](../../platform/doc/backlog.md). Priority: high before release because existing users must retain their choice.

- [ ] Verify new and legacy clock background fields across restart and a rejected save in a disposable native profile. Confirm the prior clock settings and position remain intact after rollback; the Rust serde test covers defaults and bounds but not a real file round trip.

The [Counter live acceptance](../../addons/doc/backlog.md) includes restart with AFK on/off, both return choices, nondefault idle and grace durations, changes during an active prompt, and rejection of invalid values.

In a disposable profile, verify first-run Skip/Finish survives restart, an old file without `tutorial_seen` does not prompt, and a failed seen or language write leaves the guide visible with an error. See [tutorial native acceptance](../../tutorial/doc/backlog.md#first-run-and-replay-verification).

Live-check that each interaction mode survives closing and reopening Settings and restarting TopClock for Ctrl, Alt, and Shift. Confirm a failed write restores the prior mode in Settings and the clock, an older file without the field opens with Immediate, and the prior Shift-specific field migrates without losing Near clock. Unit tests cover validation and deserialization; native persistence still needs a live pass.

Live-check a Counter disable while a nondefault balance is running: the selected balance should stop, other balances should retain their values, and clock/Settings WebViews should receive the collection event after persistence.

The [frontend Clock visibility acceptance](../../../../src/doc/backlog.md#clock-visibility-live-acceptance) covers real restart persistence and rejected-save recovery. Serde and validation unit tests cover defaults, round-trip, and bounds.

- [ ] **Exercise two-file failure recovery:** In a disposable profile, fault JSON replacement, SQLite commit, and process exit between them. Verify failed saves report errors without publishing a successful Counter stop; after restart, disabled JSON and any open run reconcile at the last durable checkpoint. Check Settings persistence and position restore. Unit tests cover JSON replacement and staged SQLite rollback; full crash timing remains a release risk.

Live persistence verification should include a mixed enabled pair, a targeted menu or palette switch that leaves the partner unchanged, a Settings Combined save that sets both flags, and restart/readback. A pre-change build may dissolve a mixed pair when it saves the file; check that it retains both flat instances. Use disposable settings data and the [frontend combined acceptance](../../../../src/doc/backlog.md#combined-add-on-live-acceptance).

The structural move is complete. The [Rust application backlog](../../doc/backlog.md) tracks live settings persistence and controlled write-failure checks. They must use disposable configuration data and confirm that a failed user save leaves the previous settings and sessions intact. There is no additional folder-specific proposal here.
Live-check notification preference persistence and failed-save readback on a disposable profile, including the global force switches and Timer override fields. A real older binary may drop the new nested preference object if it saves settings; existing older releases cannot preserve fields they do not know.
