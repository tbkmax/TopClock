# Built-in definitions backlog

- [ ] In a disposable Windows profile, confirm Todo's retention card appears only for Todo on its Settings tab, preserves its native value after removing/re-adding the display instance, and does not alter on-clock project, sort, transparency, or modifier behavior.


## Timer finish visibility live review (2026-12-28)

- [ ] With both Timer Appearance switches on, check a 30-second countdown through Start, Pause, completion, the 30-second hide, Snooze, Stop, Reset, restart, paired layout, and two displays. Check a stopwatch Pause and an older finished session without a timestamp. Confirm a hidden Timer can still be started from Settings, menu, and shortcuts.

## Progress live review (2026-12-27)

- [ ] In native Settings, check long translated names, countdown wheel focus and pointer input, and restart persistence; confirm clock bars remain name-free.

Run live checks with disposable data; unit tests cover pure display and routing rules but cannot establish native WebView geometry or event timing.

- [ ] **Counter:** Compare Today only with Chart Today across up/down, Stop, zero, midnight, both formats, colors, and glow. Check wall-clock correction, sleep/resume, selected balance, chart resize after tab return, average continuity across ranges, large-run performance, cursor and right-axis controls, and restart persistence. See the [clock checklist](../../../clock/doc/backlog.md) and [Settings checklist](../../../settings/doc/backlog.md).
- [ ] **Timer controls:** Check wheel rollover at 00:00:01 and 99:59:59, direct entry and invalid/zero rejection, focus, lock after Pause/finish, save failure, countdown-only presets and warnings, and independence from Progress. The visibility checklist above covers hidden rows, pairing, and multiple displays. See the [Timer menu checklist](../../../doc/backlog.md#timer-menu-live-windows-acceptance).
- [ ] **Todo rendering:** Investigate the reported first-open glass-opacity difference with a reproducible Windows session. Compare computed background and visible pixels before/after task interaction and reopening, including reduced transparency. Check long names, task actions, project markers, filter/sort, far-future due tasks, and the remainder link on narrow panels.
- [ ] **Region and Progress:** Verify Region search, keyboard selection, localized country labels, and exact IANA ID persistence; refresh the bundled [country map](../zone-country-codes.js) when tzdb/ICU changes. Check Progress Controls and Settings navigation, one matching clock bar and Controls percentage before/between/after daily ranges and on unscheduled days, countdown-only presets and warning, Appearance bar controls, and two independent countdowns across Settings, menu, and displays.
- [ ] **Visual and compatibility:** Check all built-in icons at native scaling, legacy Counter and Todo defaults, and translated controls at minimum Settings width. The [view backlog](../../views/doc/backlog.md) owns fragment layout and the [host backlog](../../doc/backlog.md) owns event synchronization.

Future installable or connected add-ons remain proposals in the [refactor plan](../../../../doc/feature/ADDON_REFACTOR_PLAN.md).
