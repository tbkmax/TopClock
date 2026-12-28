# Settings page changelog

## 2026-12-28

- Todo gained a Recurring child tab with Edit, reversible Pause/Resume, and confirmed Delete. The separate square Stop control was removed; the toggle uses recognizable pause bars and a play triangle. Delete remains available on active and previously stopped rules, keeps task instances, and resets all of their Repeat settings to None. A separate Archive retention card under Settings previews existing deletions when choosing a finite period and confirms before applying them. The small Recurring and retention helper sentences are gone. Native Todo storage keeps series and retention state across visual add-on removal; existing on-top display settings still use their prior JSON path.


## 2026-12-27

- Added inline Progress range naming in Controls and separate Progress countdown controls.

- The Daily time range editor now gives its two time fields more room and saves each valid committed change. Save and Cancel were removed; a labeled trash icon alone sits at the far right. The clock now renders one selected range bar instead of stacking all ranges.
- Progress Controls now has an aligned 880px body with an icon-led mode surface and one live percentage beside the buttons. Date fields have a directional arrow, and Daily time aligns Add, the week grid, and auto-hide. Narrow layouts stack mode buttons and date fields; the existing ticker, saved fields, and native actions are unchanged.

## 2026-12-26

- Progress now opens on Controls with a Settings tab for countdown presets and Appearance. The Details action and add-on dialog were removed. Existing option values, preset lists, warnings, and native actions need no migration.

## 2026-12-25

- Documented the current Todo On-top Display controls and their independent Tasks filter, replacing obsolete weeks-input descriptions. The shared dropdown now restores a saved project choice when its option loads later.

## 2026-12-24

- Widened the centered Add-ons stack, moved its scrollbar to the Settings edge, and placed the shorter “+ Add” action beside the installed count. Ordering, pairing, and saved settings are unchanged.
- Timer Settings gained a default-off Appearance switch to show its clock row from Start until Reset. It uses the existing Settings save and rollback path; older saved Timers remain always visible.

## 2026-12-23

- All add-on Appearance cards now use full-width rows. Counter gained a default-off Today only switch for its on-top value; the chart and balances keep all-time data.
- Counter Controls now combines Chart and Counting balances, with icon actions and a separately confirmed Reset. Behavior and Appearance stay on Settings.
- Timer countdown presets and reset warnings moved from Details into a foldable Settings card. Timer and Todo use transient child-page tabs, with controls or tasks first and Settings second.
- Todo task deletion moved to a Settings-root dialog so scrolling cannot hide it; recurring scope, cancellation, and focus return remain available.
- Settings supports proportional native resizing. Clock gained an off-by-default background and Todo gained an independent background percentage. Existing save and rollback paths remain; no user action is required.

## 2026-12-20 to 2026-12-21

- Installed add-ons gained individual Settings pages. Todo Tasks uses grouped search, project, Sort, Add, and archive controls; newest-created became the default sort while explicit choices remain.
- Shared floating dropdowns, interactive slider values, and spacing and focus adjustments changed presentation without changing saved values or commands.

## 2026-12-13

- Todo project, tag, transfer, and deletion flows moved to Settings-root dialogs with focus handling. Todo query and per-project sort state remain owned by the Todo Settings controller.
- Fixed a blank Settings window by composing Todo getters after Alpine state initialization; a regression test covers startup.

## 2026-12-11 to 2026-12-12

- Timer gained a wheel and live face, validated direct duration entry, mode reset confirmation, and countdown-only preset access. Later entries above describe its current Settings placement.
- Add-on inspector cards gained per-instance fold state and Expand/Fold all actions; this is WebView-local and needs no settings migration.
- Counter Away detection gained a Behavior card for idle time, grace time, return choice, and reset to defaults. Its longer explanation lives in the feature guide.
- Notifications gained a larger inbox, Clear all confirmation, and shared Settings row styling. Fixed startup after notification getters were initially evaluated before Alpine state.

## 2026-12-03 to 2026-12-07

- Counter gained named balances, a selected-balance Reset confirmation, display format in Appearance, Direction glow, and a chart with history ranges, averages, local-day change, and cursor values. Chart display choices remain WebView-local; native Counter actions retain their routes.
- Settings gained tutorial replay and interaction activation choices. Mouse palette key selection was clarified for disabled and older empty bindings.
- Counter balances and translated sidebar or rail names gained bounded layout and accessible full names.

## 2026-11-25 to 2026-12-01

- The Add-ons inspector, rail, and preference pages were reorganized into cards with a live rail clock and responsive controls. Shortcuts follow installed add-ons; saved command and instance contracts remained.
- Todo List gained Settings management, archive and deletion actions. Add-on and shortcut controls received spacing, focus, and label-fit adjustments.

## 2026-11-17 to 2026-11-19

- Clock visibility and interaction settings gained controls. Counter Reset warns that it removes saved history; Combined add-ons keep independent member switches.
- Settings code and native event hooks were grouped without changing persisted settings or command names.
