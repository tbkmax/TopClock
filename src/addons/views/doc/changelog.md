# Bundled view changelog

## 2026-12-28

- Todo gained a Recurring child page with compact series rows and Edit, reversible Pause/Resume, and Delete controls. Pause/Resume uses SVG bars and a play triangle; the separate square Stop control was removed. Trash remains on active and previously stopped rows, and confirmed removal turns retained instances into one-time tasks. A separate Archive retention Settings card keeps its choices. The Recurring and retention helper sentences were removed; row metadata, empty state, option labels, and confirmations remain. Existing Tasks controls and on-top display fragment remain available. The retention warning is rendered above the scrolling inspector.

- Timer Appearance gained a default-off Hide 30 seconds after finish switch below Show only after Start. The second row appears only when the first switch is on; both retain the shared Appearance row layout and Boolean save path.

## 2026-12-27

- Added inline Daily time names in Controls and independent Progress countdown controls. The clock bar remains name-free.

- The Daily time editor now saves valid start/end time changes when committed, keeps invalid pairs as unsaved drafts, spreads the fields across its width, and places an icon-only Remove action on the right. Save and Cancel buttons were removed.
- Progress Controls now groups icon-led mode buttons and one live percentage in a bounded surface. Date fields share a row with a directional arrow; Daily time aligns its Add action, grid, and auto-hide row on one body keyline. Countdown actions and the Settings card remain available.

## 2026-12-26

- Progress bar controls moved into Appearance, and its preset editor and warning moved into a countdown-only Settings card. The former Details fragment was removed; its Controls content and save handlers remain the same.

## 2026-12-25

- Todo's on-top project and sort dropdowns now read their saved option values. Reopening Settings shows the saved on-top project after project choices load; the Tasks tab's project filter stays independent.

## 2026-12-24

- Timer Appearance gained a default-off Show from Start until Reset switch in the shared row layout. The Controls face remains available while the clock row is hidden.

## 2026-12-23

- Counter Appearance gained the translated Today only switch; its Display format and Direction glow controls now follow the shared Appearance row design.
- Counter Controls now combines the live quote, icon actions, Chart, and Counting balances in one workbench. Reset remains separately confirmed.
- Timer countdown presets and warnings moved into a Settings card.
- Todo Delete opens the Settings-root dialog. Todo's on-top panel gained an independent background percentage.

## 2026-12-20 to 2026-12-21

- Todo Tasks grouped search, Sort, project, Add, and archive actions; dated-task controls and manual ordering were removed. On-top Todo gained project and sort choices and shows all active tasks.
- Shared dropdowns, slider value bubbles, task spacing, and readable Todo titles changed presentation without changing task storage.

## 2026-12-13

- Todo gained global search, named transfer and tag or project dialogs, readable wrapping, and clearer task details. Dialogs moved to Settings-root so scrolling does not hide them.
- Long task titles, horizon controls, and task actions were adjusted for narrow Settings widths.

## 2026-12-12

- Timer gained a wheel, live face, direct numeric entry, and state-dependent controls; countdown editing remains locked until Reset after Start. Later entries above describe the current preset location.
- Counter Away detection gained a separate Behavior card with idle and grace durations, return choice, and Reset to defaults. Explanatory copy moved to the feature guide.

## 2026-12-03 to 2026-12-07

- Counter Chart gained history ranges, averages, a running marker, right-axis controls, local-day change, current quote, and cursor values. The plot reads native history; chart preferences remain WebView-local.
- Counter balances gained selection, naming, Add/Delete, and a table that fits narrow cards. Display format and Direction glow moved to Appearance, and Reset retained confirmation.

## 2026-11-07 to 2026-12-01

- Bundled fragments began composing through the fixed add-on registry before Alpine starts; no runtime HTML injection or saved-data migration was introduced.
- Timer, Progress, Region clock, Counter, and Todo gained their registered controls and details. Region search keeps exact IANA IDs; paired add-ons keep individual editors and member switches.
- Todo moved into a separate following panel with bounded scrolling. Counter text gained signed colors and direction glow. Rail names and controls gained accessible labels and bounded text fitting.
