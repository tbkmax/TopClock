# Frontend add-on host backlog

- [ ] With disposable native data, switch Todo Tasks, Recurring, and Settings while the clock panel is open. Verify cleanup events refresh visible and archived rows, a recurring future edit opens the focused editor, series Delete keeps task instances and changes every Repeat value to None, and removing/re-adding the visual add-on leaves native series and retention data intact. Check narrow Settings widths and keyboard access; frontend unit tests do not exercise WebView focus.


## Timer finish visibility (2026-12-28)

- [ ] Verify a hidden, paired Timer can still receive menu, shortcut, Settings, and modifier-click actions; confirm both clock hosts update together after completion and Snooze or Stop.

## Progress live review (2026-12-27)

- [ ] Check both Progress and Timer side by side in Settings and on the clock, including independently saved durations and actions.

Use a disposable Windows profile with `npm run tauri:dev`; focused host tests cover pure routing and stale-event guards, while native WebView delivery and pointer input remain open.

- [ ] **Registered views and navigation:** Switch between Counter, Timer, Progress, and Todo and back. Confirm Counter's nested balance table composes once and stays interactive, Counter's Behavior fragment appears only for Counter, Timer's conditional Appearance switches appear only for Timer, Timer and Progress presets appear only in countdown, Progress's icon-led mode buttons and one Controls percentage match its single clock bar, its date and Daily time sections fit the shared body width, time-field auto-save and trash action work, bar controls appear in Appearance, and neither shows an add-on Details button. Add/remove single, paired, and disabled instances; verify sidebar fallback and saved order after readback.
- [ ] **Todo queries and snapshots:** Check All and named projects, quoted tags, description search, every sort, archive, and newest-created defaults while explicit saved choices remain. Confirm panel, Settings, and editor receive complete/undo/delete and project changes without stale results, including display reconnects. The [editor backlog](../todo-ui/doc/backlog.md) covers completed prerequisite visibility after those events.
- [ ] **Cross-window actions:** Run Timer and two Progress countdowns across clock, Settings, menu, palette, and a second display. Check immediate labels, per-instance targeting, confirmation, failed save, restart, and click-through after menu dismissal.
- [ ] **Counter collection:** Select balances while counting and while the menu is open; confirm clock and Settings show the current selection, stale menu actions are rejected, Stop freezes the database value, and duplicate action IDs do not create another run. Exercise Today only, both formats, glow, pairing, and sleep/wall-clock changes through the [Counter clock checklist](../../doc/backlog.md#counter-live-windows-acceptance).
- [ ] **Pair and palette routing:** Check member-specific switches and Mixed/Combined behavior, lone-member scale, drag/swap/split across the clock and near both rail edges, long translated labels, physical palette release/cancel, and menu state after native events. A release in the outer overview margin should leave the pair intact. The [combined checklist](../../doc/backlog.md#combined-add-on-live-acceptance) owns full input and persistence acceptance.

The [Settings backlog](../../settings/doc/backlog.md#wide-workspace-live-acceptance) owns rail and child-page layout; the [view backlog](../views/doc/backlog.md) owns fragment fit; the [native Counter backlog](../../../src-tauri/src/addons/doc/backlog.md) owns database and AFK transactions.
