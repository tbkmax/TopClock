# Built-in definitions backlog

Run live checks with disposable data; unit tests cover pure display and routing rules but cannot establish native WebView geometry or event timing.

- [ ] **Counter:** Compare Today only with Chart Today across up/down, Stop, zero, midnight, both formats, colors, and glow. Check wall-clock correction, sleep/resume, selected balance, chart resize after tab return, average continuity across ranges, large-run performance, cursor and right-axis controls, and restart persistence. See the [clock checklist](../../../clock/doc/backlog.md) and [Settings checklist](../../../settings/doc/backlog.md).
- [ ] **Timer:** Test wheel rollover at 00:00:01 and 99:59:59, direct entry and invalid/zero rejection, focus, lock after Pause/finish, Reset, save failure, countdown-only presets and warnings, and independence from Progress. See the [Timer menu checklist](../../../doc/backlog.md#timer-menu-live-windows-acceptance).
- [ ] **Todo rendering:** Investigate the reported first-open glass-opacity difference with a reproducible Windows session. Compare computed background and visible pixels before/after task interaction and reopening, including reduced transparency. Check long names, task actions, project markers, filter/sort, far-future due tasks, and the remainder link on narrow panels.
- [ ] **Region and Progress:** Verify Region search, keyboard selection, localized country labels, and exact IANA ID persistence; refresh the bundled [country map](../zone-country-codes.js) when tzdb/ICU changes. Check independent Progress presets, warnings, and two countdowns across Settings, menu, and displays.
- [ ] **Visual and compatibility:** Check all built-in icons at native scaling, legacy Counter and Todo defaults, and translated controls at minimum Settings width. The [view backlog](../../views/doc/backlog.md) owns fragment layout and the [host backlog](../../doc/backlog.md) owns event synchronization.

Future installable or connected add-ons remain proposals in the [refactor plan](../../../../doc/feature/ADDON_REFACTOR_PLAN.md).
