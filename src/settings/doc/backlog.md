# Settings page backlog

- [ ] In a disposable Windows profile, check Todo Tasks, Recurring, and Settings at normal and narrow widths in every locale. Verify series Edit opens future scope, Pause/Resume toggles with the correct icon, Delete works on active and previously stopped rules while preserving tasks and links and setting Repeat to None in Tasks and Archive, retention preview and Cancel/Confirm focus behavior, archive refresh after cleanup, and removal/re-addition of the visual Todo instance without changing native data. Check clock, tray, Ctrl interaction, settings persistence, and position restore afterward.


## Progress live review (2026-12-27)

- [ ] Check the Progress grid, wheel, ring, switches, persistence, and narrow Settings layouts in a native Windows run.

- [ ] Live-check Timer's Show from Start until Reset switch with Start, Pause, completion, Reset, restart, a paired row, and a failed settings save. Confirm Settings Controls and the menu still start a hidden Timer; test narrow and default window widths.

Run these checks in a disposable Windows profile with `npm run tauri:dev` at default and minimum window widths, in all four languages. Frontend tests and Vite cannot prove WebView focus, pointer input, persistence, or native window geometry.

- [ ] **Appearance and Counter:** Check row alignment, wrapping, dividers, select/switch/slider focus, and keyboard access for every add-on. Compare Counter Today only with the Chart's Today change while running, stopped, and after reopening or restart. In Counter Controls, check chart resizing after tab switches, table actions and inline rename, icon names, and the smaller confirmed Reset.
- [ ] **Progress child page:** Check the 880px keyline, mode surface, icon visibility, date arrow, 48px day targets, horizontal grid scroll, and switch alignment at default and minimum widths in all four languages. Verify one clock bar and matching Controls percentage before/between/after daily ranges, on unscheduled days and at midnight, and through countdown Start/Pause/Reset. Exercise time-field auto-save, reordering, invalid draft handling, the disabled last-range trash icon, and failed-save readback. Check Controls/Settings switching, weekday editing, countdown-only presets and warning, Appearance sliders and separate on-clock percentage switch, fold state, and action labels.
- [ ] **Timer and Todo child pages:** Switch Timer between Controls and Settings before Start, during Run/Pause, and after Reset. Check wheel gesture and typed entry, invalid input, ring motion, mode confirmation, countdown-only presets and both warnings, folding, and the absence of Timer Details. Check Todo Tasks, Recurring, and Settings, including project, search, sort, archive, series controls, retention, On-top Display, and Appearance. Save an on-top project, reopen Settings, and confirm its dropdown selection while Tasks still opens on All.
- [ ] **Todo dialogs and rows:** From active and archived lists, check task deletion after scrolling, recurrence scope, long names, Cancel/backdrop/Escape/Tab behavior, failed deletion, and focus return. Check project creation/edit/delete, tag search, transfer, No project, completed-task handling, long descriptions, and task actions with disposable records.
- [ ] **Shared controls:** Check floating dropdown placement and save rejection, all Settings slider endpoints and value bubbles, focus rings, reduced motion, and persistence after reopening. Test Clock and Todo background 0%, 16%, and 100%, disabled Todo, paired add-ons, preview delivery, and failed-save rollback.
- [ ] **Notifications, shortcuts, and guide:** Check inbox ordering, Clear all, Timer snooze deletion scope, switches, snooze minutes, language fit, and failed-save readback. Verify interaction activation for Ctrl/Alt/Shift, palette empty-key and off-state hints, Replay tutorial after pending and failed saves, and titlebar drag/minimize/close.

## Add-on content cards live acceptance

- [ ] In Counter's table, check Add, Select, inline Save/Cancel, named Delete, Default protection, signed live values, selected-only Reset, long-text access, focus return, no horizontal scrollbar, and cross-window updates. Switch to Todo Tasks and back to confirm its active/archive actions remain live.

## Wide preference pages live acceptance

- [ ] Check Clock, Shortcuts, and General cards at default and narrow sizes: translated labels, row spacing, color inputs, keyboard navigation, shortcut recording/conflicts, Timer shortcut rows absent/off/on as instances change, update status, display switches, and immediate desktop draft updates.

## Wide workspace live acceptance

- [ ] Check zero, one, paired, and 16-instance Add-ons layouts at default and narrow window widths. Verify the overview cards use the available width, the scrollbar stays at the right edge, “+ Add” remains reachable, and catalog and child pages still scroll. Check drag/reorder/combine/swap/split across the clock boundary, releases in the outer margins, keyboard placement, clock-edge highlight, pair switches and Shared size, one-line names and tooltips, sidebar scrolling, and no clipping. Reopen Settings to confirm saved order and page state.

For clock, tray, Ctrl, multi-display, and position-restore acceptance, follow the [frontend backlog](../../doc/backlog.md). The [Counter view backlog](../../addons/views/doc/backlog.md) owns fragment-specific visual details; the [native notification backlog](../../../src-tauri/src/notifications/doc/backlog.md) owns popup delivery.
