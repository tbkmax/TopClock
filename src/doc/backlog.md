# Frontend backlog

## Progress live review (2026-12-27)

- [ ] Complete a native Windows pass for Progress names, countdown input, switches, click-through, tray routes, settings persistence, and position restore.

These are unfinished native acceptance checks. Use disposable settings and task data with `npm run tauri:dev`; repeat package-specific checks in an installed build. Automated tests and Vite verify logic and composition but cannot establish physical input, WebView layout, tray behavior, or position restore. Folder backlogs own detailed UI checks.

## Todo shadow and detail contrast acceptance

- [ ] Compare collapsed and expanded Todo on bright/dark desktops at screen edges and mixed DPI. Confirm the outer panel stays translucent, details stay readable, and shadow paint is not clipped.

## Todo panel live acceptance

- [ ] Check Ctrl reveal/release, complete/undo/detail/edit, quick-add focus, long-list scrolling, slot placement and side fallback, multi-display fitting, and unchanged clock bounds and saved positions.

## Floating surface live acceptance

- [ ] Open and expand the menu at every display edge with long names and scrollable rows. Confirm full shadow, pointer/focus access, click-through recovery, and no clock movement; test standard and mixed DPI.

## Clock visibility live acceptance

- [ ] Check 0/partial/100% baseline transparency, proximity fade, modifier reveal, :00 and :30 schedules, preview/save rejection, restart, menu/palette/tray access, click-through, and multiple displays. Preserve access even when clock content is hidden.

## Mouse palette live Windows acceptance

- [ ] Hold each configured key, navigate all radial rings and pages, then release to run exactly one current action or cancel at center. Check Escape/Alt-Tab, long paired labels, menu and add-on choices, Settings open/save-close, stale actions, display edges, focus, click-through, tray, and position restore.

## Add-on menu live verification

- [ ] Check Add-on switches for enabled/disabled and paired members, Timer Mode/Set and Progress Set, confirmations, persistence, failed save, reduced-motion reveal, scrollbar behavior, Escape/outside dismissal, and cross-window state. A pending full Settings write may still replace a simultaneous menu toggle; use a disposable profile to reproduce or rule it out.

## Counter live Windows acceptance

- [ ] Compare selected balances and Today only with the Chart through up/down, sign reversal, Stop, Reset, local midnight, restart, sleep, and wall-clock adjustment. Verify bounded failed-read retries and dash behavior. Check both formats at 100/1,000 hours, colors, 0/50/100% glow, pairing, names, accessibility, shutdown/re-add, and second-display synchronization. Reset must remain confirmed in Settings; native input, tray, click-through, and position restore must still work.

## Timer menu live Windows acceptance

- [ ] Check Start/Pause/Reset, Mode and countdown Set choices, running-session confirmation and dismissal, inline Settings preset/warning card, keyboard and physical menu input, older preset defaults, write-failure rollback, restart, and second-display synchronization. Progress sessions must remain independent.

## Separate menu live acceptance

- [ ] Test physical Ctrl-right-click, outside click, Escape, Alt-Tab, tray, and display-edge fitting. Settings/Quit should shrink while translated labels, badges, Progress rows, and confirmations expand without clipping or moving the clock.

## Progress preset menu live acceptance

- [ ] With two countdowns and disabled/date-mode Progress, test each preset, empty list, confirmation, warning re-enable, per-ID restart, Settings/menu labels, click-through, persistence, mixed DPI, and a second display.

## Memory failure release acceptance

- [ ] Investigate Store-reported 1.0.0.0 memory failures. Run the [sampler](../../scripts/Measure-TopClockMemory.ps1) for at least an hour per one/two-display and Settings closed/open scenario, comparing baseline and candidate builds with representative add-ons, minimize/restore, completion, and reconnects. Do not claim resolution from the hidden-preview fix alone.

## Context menu live Windows acceptance

- [ ] Follow the [native checklist](../../doc/report/CONTEXT_MENU_FIX.md#residual-risks-and-verification) for shadow clipping, outside buttons, modifier release, Escape/Alt-Tab, tray, restart, and mixed-DPI or negative-origin displays. The native 30 ms pointer poll may miss short nonactivating clicks.

## Add-on dashboard live verification

- [ ] Check zero, one, paired, and 16-instance Settings layouts at default and minimum widths: add/remove, drag and keyboard order across the clock, child pages, catalog, translated names, focus, and saved order. In Region search, test city/country/ID queries and exact saved selection. The [Settings workspace checklist](../settings/doc/backlog.md#wide-workspace-live-acceptance) owns detailed fit.

## Progress add-on live verification

- [ ] Check Progress Controls' icon-led mode surface, directional date fields, aligned week grid and auto-hide row, 48px controls, and matching single clock bar and live percentage across active/gap/completed/unscheduled daily ranges and countdown Start/Pause/Reset at default and minimum widths in all four languages. Check time-field auto-save, invalid draft handling, sorted-index retention, trash icon focus and last-range disablement. Check Settings tabs, the countdown-only preset card, Appearance sliders and separate on-clock percentage switch, fold state, and no add-on Details button. Then check independent instances, weekday overlap validation, legacy every-day ranges, week-grid editing, final pulse and auto-hide, modifier-click, Timer independence, restart, dense stacks, and daylight-saving transitions.

## Language layout and live package check

- [ ] Check all four explicit languages plus System default in direct and installed builds, including Date weekday, menu, Settings, long labels, font fallback, and restart. Chinese/Japanese Windows UI language should select the matching System default.

## Packaged General-tab verification

- [ ] In signed MSIX and direct builds, compare Store update and GitHub release paths, cancellation/retry, Windows startup state, and display switches. Store update delivery needs two increasing private versions before claiming package acceptance.

## Multi-display interaction verification

- [ ] Move a secondary clock independently, change shared appearance/add-ons/Timer, disconnect and reconnect displays, then verify each visibility choice and saved position. Include mixed DPI, reordered displays, tray access, and Reset positions for visible clocks only.

## Settings window live verification

- [ ] Check tab keyboard navigation, shortcut capture/conflicts, language switching, saved drafts across every clock, and rollback after a controlled write failure. The [Settings backlog](../settings/doc/backlog.md) owns card and inspector fit.

## Add-on layout verification

- [ ] On a small or mixed-DPI monitor, test 16 large add-ons above and below the clock. Rows must remain reachable without overlap or silently dropped instances; any automatic size policy requires separate design review.

## Combined add-on live acceptance

- [ ] Pair, swap, split, and move eligible types with mouse and keyboard. Check independent member switches, Combined on when either is on, lone-member centering, menu/palette labels, session state, failed save, restart, and a pre-change build with a mixed pair. Use disposable data; an older build may flatten the pair but should retain both instances.
