# Bundled view backlog

- [ ] At narrow Settings widths and in all four languages, check Recurring row wrapping, icon targets and names, pause/resume/delete states, previously stopped rows, empty state, and retention choice. Confirm the series removal prompt explains that retained tasks become one-time; confirm the first archive-deletion dialog keeps focus, supports Escape and backdrop cancel, and never clips. Inspect Tasks and Appearance afterward for layout regressions.


## Timer auto-hide layout (2026-12-28)

- [ ] Check both Timer Appearance rows at minimum and default Settings widths in all four languages, including the conditional row, keyboard focus, screen reader names, and saved state after restart.

## Progress live review (2026-12-27)

- [ ] Review the name column and Progress countdown controls at minimum and default Settings widths in all four languages; confirm no clock name or name switch appears.

The Timer auto-hide layout checklist above covers Appearance. The [built-in Timer backlog](../../builtins/doc/backlog.md) covers session transitions and paired clock layout.

Use a disposable native Settings profile at default and minimum widths, with pointer and keyboard input in all four languages. The [Settings backlog](../../../settings/doc/backlog.md) owns shared layout, navigation, and persistence checks.

- [ ] **Counter Appearance and Controls:** Check the five aligned rows, translated labels, focus, Today only, both formats, and 0/50/100% glow. Confirm the Controls workbench resizes Chart after tab switches; check quote, local-midnight change, averages, cursor, drag/wheel/right-axis controls, running pulse, and loading text. Verify the table's Add, inline name edit, Select/Delete, Default protection, long-name fit, and confirmed Reset.
- [ ] **Counter Behavior:** Toggle Away detection and Continue on return; save idle limits 1/240 and grace limits 1/60, reset defaults with AFK on and off, switch add-ons, and restart. Confirm the final visible row has no divider.
- [ ] **Timer:** Exercise wheel drag, scroll, buttons, direct entry, Enter/Escape/blur, invalid value rollback, Start/Pause/Reset, mode warning, and reduced motion. On Settings, check countdown-only presets and both warnings, fold/reopen behavior, and Progress using its own Settings preset card.
- [ ] **Todo Tasks and panel:** Check Search/Sort/Add/+ Project, project chips, tag suggestions, on-top project/sort, long or multiline descriptions, archive, dialogs, and active/archived Delete after scrolling. Save a named on-top project, reopen Settings, and confirm the dropdown still shows it while Tasks can remain on All. Check keyboard focus, accessible names, task-row spacing, panel remainder link, screen-edge fit, and 0–100% background slider.
- [ ] **Other registered views:** Check Region city/country/ID search and exact saved zone; Progress's icon-led mode buttons, live percentage, date arrow, full week grid, Add and auto-hide alignment, time-field auto-save, invalid draft handling, right-aligned trash action, countdown actions, Controls/Settings tabs, countdown-only presets, and Appearance controls at default and minimum widths; paired member switches and rail names; every type above/below the clock. Confirm icon visibility and accessible names in all four languages. Compare development and production builds for Alpine scope, duplicate IDs, clipping, and translated controls.

The [Counter clock checklist](../../../doc/backlog.md#counter-live-windows-acceptance), [combined add-on checklist](../../../doc/backlog.md#combined-add-on-live-acceptance), and [Settings content-card checklist](../../../settings/doc/backlog.md#add-on-content-cards-live-acceptance) cover cross-window and native input behavior.
