# Built-in add-on definitions

The [Todo definition](../todo.js) now contributes a registered Preferences card for archive retention. Its display options and `createOptions` remain unchanged; the retention value is read from native `todo.db` through Settings rather than from `AddonInstance.options`. The native [Todo architecture](../../../../src-tauri/src/addons/doc/architecture.md) owns deletion timing.


## Progress range names and countdown (2026-12-27)

Progress range names are optional saved strings. The Daily time Controls grid shows each saved name or a localized numbered fallback; the clock bar does not show names. Progress owns its countdown wheel helpers and styles independently from Timer.

## Progress Controls value (2026-12-27)

[progress.js](../progress.js) asks the shared [progress display calculation](../progress-display.js) for the selected instance's current row at the Settings ticker time. Controls and the clock use the same single percentage and bar: the first unfinished range scheduled today, or the final range after all finish. A day without a scheduled range and an unstarted countdown show 0%. Date and countdown also have one row. The native countdown session and saved options are unchanged.

## Timer display visibility (2026-12-24)

[timer.js](../timer.js) owns the optional `show_after_start` and `hide_finished_after_30_seconds` instance options. Both default off. With the first on, the normal display contract reports `hidden` before Start and after Reset; Pause stays visible. The second option applies only with the first and hides a finished countdown 30 seconds after its deadline, unless a matching notification Snooze or Stop has held it visible. The running deadline is projected before native normalization. Older finished sessions without a completion timestamp stay visible until Reset. The [clock page](../../../clock/main.js) filters hidden display results before paired layout and measurement. Timer actions remain available through Settings, menu, and shortcuts while the row is hidden. The [native validator](../../../../src-tauri/src/addons/timer.rs) accepts the optional Boolean fields without resetting the session.

## Counter Today only (2026-12-23)

The [Counter definition](../counter.js) formats the chart-derived signed today change when `settings.counter_today_only` is true. It keeps `options.format` for both modes, and Direction glow still follows the active direction. A missing today value shows a dash until history loads; the saved balance and chart are unchanged.

## Counter Controls workbench (2026-12-23)

[counter.js](../counter.js) now registers `counter-workbench.html` as its Settings view. Its actions, management view, Behavior view, Appearance view, native settings, and menu contract remain in place; the optional separate Chart view is no longer registered. [counter-chart.js](../counter-chart.js) still owns the Chart.js instance and native history read, and resizes the chart once when the Controls tab becomes visible again. The view places Count up/down/Stop beside the live quote and sends them through the existing host; Reset remains a separately confirmed native action. [Settings CSS](../../../settings/settings-workspace.css) owns the split layout and small red Reset styling.

## Timer preferences card (2026-12-23)

[timer.js](../timer.js) registers the preset and reset-warning controls as a countdown-only inline Countdown presets card. The definition no longer advertises a Details dialog. Its mode and preset menu sections, native action descriptors, saved preset fields, and warning flags are unchanged. The presets feed both the clock menu and Mouse palette. Shared [Settings workspace styles](../../../settings/settings-workspace.css) size the preset cards; Timer keeps its concise empty state and no explanatory copy.

## Todo deletion surface (2026-12-23)

[todo.css](../todo.css) uses the existing full-window Todo overlay and transfer-dialog styles for task deletion. The task warning can scroll within the overlay on a short Settings window, and long task names wrap. The former task-card fixed-position warning style was removed. [Settings](../../../settings/doc/architecture.md#todo-task-deletion-dialog-2026-12-23) owns dialog state and the store call.

## Todo background percentage (2026-12-23)

[todo.js](../todo.js) creates a Todo instance with `background_transparency_percent: 16` and accepts only integer 0–100 edits. Older instances without the option still render at 16%. The [Todo style](../todo.css) imports the shared [glass surface](../../../ui/doc/architecture.md) instead of owning a separate paint recipe; its default fill, blur, border, and Windows fallback are unchanged. The percentage changes only the panel background, not task text or the notification popup.

[todo.css](../todo.css) now sizes the shared dropdown trigger in Todo query and transfer controls. [counter-chart.css](../counter-chart.css) sizes the same trigger for the compact chart average control. The select value and add-on behavior stay with their existing owners.

## Shared delete-project checkbox (2026-12-20)

[todo.css](../todo.css) imports the Todo checkbox style so the Settings delete-project dialog uses the same visual control as the editor without a second copy of its CSS.

## Roomier Todo Tasks layout (2026-12-20)

[todo.css](../todo.css) follows the [TopClock spacing guide](../../../../doc/design/SPACING.md) for the Settings Tasks list: a 24/16/24px sequence separates project navigation, search, filters, and results. Rows use 16px vertical and 24px horizontal padding, a common name/metadata/Details keyline, and larger completion and action targets. The list remains height-limited and scrollable while each row grows for wrapped content.

## Todo spacing rhythm (2026-12-20)

[todo.css](../todo.css) uses the shared [Todo spacing scale](../../todo-ui/spacing.css) for panel rows, Settings task rows, controls, and dialogs. Larger gaps and insets use 8px steps; labels, icons, and within-row details use 4px steps following [Material spacing methods](https://m2.material.io/design/layout/spacing-methods.html#baseline-grid). Rows and dialogs can still grow for wrapped text and translated labels.

## Todo on-top display card (2026-12-13)

[todo.js](../todo.js) gives the Todo options card its own translated “On-top Display” heading. Project scope and sort are editable; the saved `horizon_weeks` value remains only for native recurrence generation and does not filter the panel.

## Project and tag dialog styling (2026-12-13)

[todo.css](../todo.css) styles the new project edit/delete and tag management dialogs with the existing dark/yellow Todo surface. The project strip no longer reserves space for a No project tab. Tag rows wrap long names and show their project in All.

## Compact Todo Settings controls (2026-12-13)

[todo.css](../todo.css) gives the project strip a scrolling project-name area while + remains at the right. The filter/sort/+ row uses two flexible menu triggers and a fixed icon button. Project and tag dialogs use the existing dark Todo overlay.

## Todo UI refinement (2026-12-13)

[todo.css](../todo.css) styles the floating Todo title to wrap after its existing font-size calculation reaches a readable floor. Settings Todo rows place project and due metadata below the full title; the transfer dialog sits over the whole Settings page and follows the dark/yellow [design tokens](../../../../doc/design/DESIGN.md).

[timer.js](../timer.js) provides Settings-only countdown face text and progress from the existing Timer session and Settings ticker. It formats the first visible time field without a leading zero, so a minute reads `1:00` on both the desktop add-on and Settings face. [timer-wheel.js](../timer-wheel.js) maps the saved 1–359,999-second duration into wrapping 0–99 hours and 0–59 minutes/seconds columns, rejecting zero; it also validates a typed replacement for one column. The editor collects wheel, direct-entry, and horizontal mode gestures, then uses the established `timerChange` path. The wheels appear only before Start or after Reset; an active, paused, or finished countdown shows the live face instead. [timer-control.css](../timer-control.css) uses an SVG stroke transition to smooth the 200 ms progress updates. The wheel and face behavior changed no native command or menu action; the separate visibility option is described above.

[counter.js](../counter.js) declares the Counter Controls workbench without changing saved options or actions. [counter-chart-data.js](../counter-chart-data.js) owns available ranges, calendar-aware time windows, reconstruction of signed run segments, interpolation, fixed trailing elapsed-time-weighted averages of 10, 50, and 200 continuous 24-hour days, and the restored range-adaptive Auto window. It also derives today's change from the selected balance at local midnight; percentage uses the absolute baseline and is undefined when that baseline is zero and change is nonzero. The full history feeds both the plotted average and an exact value evaluator for the cursor. [counter-chart.js](../counter-chart.js) owns the Settings-only Chart.js instance, native history read, live quote, cursor readout and vertical line, right-axis manual scaling, tab-return resizing, and cleanup; [counter-chart.css](../counter-chart.css) uses the [design palette](../../../../doc/design/DESIGN.md) green/red for the small daily change while the main balance stays white. The selected Off/Auto/10/50/200-day display choice uses WebView localStorage, outside `settings.json` and SQLite; the older boolean key remains synchronized for downgrade compatibility. Time range and manual axis positions stay in memory. Chart.js ships in the Settings bundle, with no runtime network request.

[counter.js](../counter.js) declares an Appearance fragment for Display format and Direction glow and an optional Behavior card fragment for AFK preferences, with no Settings or Details fragment. Glow remains app-wide and defaults to 50% in older files; format remains a shared instance option for all balances. Its action descriptors are unchanged, so the Controls card and menu still offer the same actions.

[counter.js](../counter.js) and [todo.js](../todo.js) declare optional management view keys and localized title keys. Counter includes its balance table inside Controls; Todo places its task list on Tasks. The definitions own Counter format and Todo project/sort options; see the [bundled views](../../views/doc/architecture.md).

[todo.js](../todo.js) defines the singleton Todo List, its project scope and sort options, menu Add action, and panel selection. All active tasks can appear; recently completed rows remain for three minutes. Newest-created is the default sort. [todo.css](../todo.css) styles the separate following panel with a translucent black outer surface and a solid charcoal detail card. Its shadow uses the shared floating-surface token so it fits the reserved native paint inset. [addon-panel.css](../../todo-ui/addon-panel.css) bounds and scrolls long lists; Todo no longer expands the clock window.

[counter.js](../counter.js) accepts a transient `received_at_perf_ms` anchor from the parent [add-on state](../../state.js). For native snapshots it calculates running elapsed time from `performance.now()`; direct pure formatter calls without that anchor retain the explicit wall-time argument. The field is view-local and never saved. The native [Counter database](../../../../src-tauri/src/addons/counter_db.rs) determines accepted Stop values and history.

Date, Region clock, and Progress now import shared translation and weekday functions from [i18n/index.js](../../../i18n/index.js). Their formatting rules and saved options are unchanged; the [localization architecture](../../../i18n/doc/architecture.md) owns the bundled messages.

[counter.js](../counter.js) adds a singleton Counter definition with an optional `options.format` choice and an allowlisted Appearance view shown for the selected Counter. Its pure formatter calculates a signed balance from an explicit session and time. The default `hms` choice shows `H:MM:SS` at every duration; `dhm` shows `D:HH:MM` at every duration. New and older instances with empty options use `hms`; selecting hours removes the field again. Running positive/negative balances use blue/red text; stopped balances use lighter blue/red. Zero has no text override and uses the clock's configured color. The [appearance helper](../signed-balance-appearance.js) returns `up` or `down` from the session's direction, independently of the balance sign, and computes text-glow alpha from the app-wide `settings.counter_halo_intensity_percent` value. Missing values use the 50% default with the same shadow opacities as the Ctrl-held clock. [text-glow.css](../../../ui/text-glow.css) applies the shared shadow recipe with 4px/8px blur around Counter glyphs and 10px/20px around the Ctrl-held clock; zero intensity or Stop removes the colored glow. The appearance helper remains independent of Counter's session shape and format so another signed-time add-on can use it. `H` grows to three or more digits; `HH` remains two digits within a day. The existing [clock resize path](../../../clock/main.js) measures the wider text and grows the native window. Counter never renders a minus sign. The definition declares Count up, Count down, Stop, and a Settings-only Reset role; it declares no clock click action. The native session owns the balance and running direction. See the [parent host architecture](../../doc/architecture.md).


[timer.js](../timer.js) declares grouped Mode and Set menu sections plus a countdown-only preferences card. [countdown-presets.js](../countdown-presets.js) shares preset list editing and confirmation choice metadata with Progress; each definition supplies its own settings fields and copy. Timer's mode choice resets even a running session through the native mode command, while preset choices restart countdown from zero. The two warning preferences are independent, as are Timer and Progress preset lists. Timer Start/Pause and Reset are available in the menu in either mode.

[progress.js](../progress.js) now declares `toggle` and `reset` for the clock menu as well as its existing Settings and click roles. It still derives Start/Pause from the shared per-instance session. The definition declares an optional `menu` contribution, a countdown-only preferences card, and an Appearance fragment. The menu contribution supplies shared preset choices and reset-confirmation metadata; the Settings card edits that app-wide list, while Appearance edits each instance's bar presentation. A preset restart uses a dedicated native command because it changes both an option and session. No custom Progress naming field was added; menu rows use the existing localized instance numbers.

This folder owns type-specific behavior for the six compiled add-ons. See the [host architecture](../../doc/architecture.md) for registry, state, and action routing.

[region-picker.js](../region-picker.js) builds search records and per-editor Alpine picker state only in Settings. [zone-country-codes.js](../zone-country-codes.js) is a bundled, public-domain country map generated from IANA tzdb 2026e `zone.tab`, including ICU-resolved aliases. `zone.tab` provides one country code per row and country-specific zone aliases; the map needs refreshing when the bundled tzdb snapshot is updated. `Intl.DisplayNames` supplies both the selected Settings language and English country names. The filter matches country names/codes, city, or full IANA ID, ranks exact-country matches first, and returns exact IDs for selection. No query is written to `options.time_zone`; the clock/menu's [Region definition](../region-clock.js) does not load the country index, and the application makes no runtime network request.

| Definition | Options and display | Settings behavior |
| --- | --- | --- |
| [date.js](../date.js) | Local date and optional localized weekday | Date format and weekday switch |
| [region-clock.js](../region-clock.js) | Named time zone with main clock format and animation parts | Time zone and label switch |
| [timer.js](../timer.js) | Numeric countdown or stopwatch from the singleton session | Mode/duration confirmation and reset warning |
| [progress.js](../progress.js) | Date, daily-range, or per-instance countdown bar | Range, weekday, appearance, mode, and duration rules |
| [counter.js](../counter.js) | Signed time balance in a selected `H:MM:SS` or `D:HH:MM` format with app-wide direction halo | Appearance format, Today only, and shared halo intensity; Count up/down, Stop, and confirmed Settings Reset |
| [signed-balance-appearance.js](../signed-balance-appearance.js) | Pure signed balance and running/stopped color mapping | No editor or saved options |
| [progress-display.js](../progress-display.js) | Pure local date, daily-range, countdown, phase, and completion calculations | No editor behavior |
| [progress.css](../progress.css) | Clock and Settings Progress bar phases, fill, pulse, and reduced-motion styling | No editor behavior |

Every definition has a stable kind, label, required `iconPath`, maximum instances, fresh `createOptions`, pure `display`, `describe`, an `editor`, view keys, and declared actions. The paths draw Date, Region clock, Timer, Progress, Counter, and Todo symbols in the Add catalog and configured rail; they are bundled SVG geometry, not saved instance data. Date and Region clock have no runtime actions. Timer and Progress countdown declare toggle/reset for the clock menu; Counter declares Count up/down/Stop. The host checks availability and Rust validates actions again.

Display functions receive an explicit time and read-only context. Animation and completion history are separate in [main.js](../../../clock/main.js) and [settings.js](../../../settings/settings.js), so a preview cannot consume a clock animation. Progress calculations and styles live beside its definition. Type editors read the shared [add-on host](../../host.js) sessions; preset list edits use the Settings save controller, while Timer mode changes use the native menu choice transaction. Editors do not write the config directly.

## Todo List improvements (2026-12-13)

The Todo definition keeps the saved `horizon_weeks` value for native recurrence generation but does not expose or use it as a panel display limit. Its list uses the selected project and sort, and the panel CSS styles compact project and dependency cues.

## Todo display update (2026-12-21)

Todo definition saves project_id and sort alongside horizon_weeks. The panel color dot is supplied by its task project, with gray for no project.

## Todo display correction (2026-12-21)

The on-top Todo list shows all active due dates and retains the recent-completion window. The hidden legacy horizon option remains in settings for recurrence generation, but no longer filters the panel.
