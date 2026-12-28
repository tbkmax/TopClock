# Built-in definition workflow

Todo definition → `preferencesViewKey: todo-retention` → build-time fragment composer → Todo Settings Preferences card. A choice invokes Settings' native preview/save handlers; the definition does not calculate cleanup or alter its on-top display path. See [view composition](../../views/doc/workflow_diagram.md).


## Progress names and controls (2026-12-27)

Progress selects one Daily time range for the Controls percentage and clock bar. Its name stays in the Controls grid. Progress countdown wheel changes write seconds to only that instance; Start locks editing until Reset, while its ring reads the Progress session.

## Progress Controls live percentage (2026-12-27)

Settings ticker time and the selected Progress session → `progressDisplay` → first unfinished range, otherwise final range → one Controls percentage and one clock bar. The fallback is 0% when no range runs today or a countdown has no elapsed session. Mode buttons still call `setProgressMode`; date, weekday, auto-hide, duration, and countdown actions retain their existing save and native event routes.

## Timer optional on-top visibility (2026-12-24)

Timer Appearance switches → optional Boolean instance options → normal Settings save → clock settings event → Timer definition returns `hidden` before Start or after Reset when `show_after_start` is on. With `hide_finished_after_30_seconds` also on, it uses the running deadline or saved finish time to hide 30 seconds after completion. A matching Snooze or Stop session hold keeps the finished row visible. The existing `has_started` flag keeps a zero-elapsed Pause visible; older finished sessions without a timestamp remain visible. The Settings control face and Timer menu are separate from this display rule.

## Counter Today only (2026-12-23)

Counter display receives the selected session, shared settings, and optional today change. The off/default path formats `counterValue`; the on path formats the signed day change through the same text and appearance formatter. [Clock](../../../clock/doc/workflow_diagram.md) obtains the value from chart history.

## Counter workbench view (2026-12-23)

Counter definition → existing Settings view slot → Counter workbench with chart and balance table → current host actions and native history read. Returning from Settings to Controls calls the chart controller's visibility resize once. The chart average remains in WebView localStorage; Count up/down/Stop and confirmed Reset retain their existing commands.

## Timer preferences in Settings (2026-12-23)

Timer countdown mode → definition exposes preferences card → Settings composes preset list and reset-warning switches → `addTimerPreset`, `removeTimerPreset`, or warning setter → existing Settings save queue. Stopwatch mode hides the card; the menu's mode and preset commands remain separate.

## Todo task warning style (2026-12-23)

Settings-root Todo deletion overlay → shared Todo dialog styles → bounded, scrollable task warning when the Settings window is short. The old task-card fixed positioning is gone; deletion and recurrence selection remain in [Settings](../../../settings/doc/workflow_diagram.md#todo-task-deletion-2026-12-23).

Todo On-top Display percentage → [Todo editor](../todo.js) checks integer 0–100 → Settings saves the instance option → [panel view](../../views/clock-todo.html) sets shared glass alpha. Missing legacy option falls back to 16%; the separate notification surface has no instance option.

Shared dropdown trigger → built-in CSS applies local sizing → native select emits the same existing change event. These styles do not write settings.

## Delete-project checkbox styling (2026-12-20)

Shared Todo checkbox stylesheet → Settings delete-project label → existing completed-task deletion choice.

## Todo Tasks spacing flow (2026-12-20)

Project navigation → 24px → search → 16px → filters → 24px → scrollable task list. Each row aligns completion, task summary, actions, and a lower Details disclosure on stable columns.

## Todo spacing flow (2026-12-20)

Shared Todo spacing scale → floating panel rows, Settings controls and task rows, project/tag/transfer dialogs → content-driven row height and wrapping at narrow widths.

## Todo display scope and recurrence (2026-12-25)

Todo project and sort options → translated On-top Display card → panel query. The saved `horizon_weeks` option is not shown in the card and is read only for native recurrence preparation.

## Project and tag styling flow (2026-12-13)

Project + and selected-project click → full-window Todo overlay → edit/create/delete controls. Tags button → scrollable modal with search, scoped creation, and wrapped tag rows.

## Compact Todo Settings flow (2026-12-13)

Project strip scrolls for long project names → + stays visible. Filter/sort triggers can wrap full labels → task + stays on the same row.

## Todo UI refinement (2026-12-13)

Floating panel font sizing → full title fits on one line when possible → wraps inside the panel when necessary. Settings task action → fixed transfer overlay at the Settings root → focus stays in the dialog.

In Timer Controls, wheel buttons, arrow keys, pointer drags, and mouse-wheel input select a duration in seconds before Start or after Reset. Clicking a center value or pressing Enter/Space opens a two-digit input; Enter or blur commits a valid single-column replacement, while Escape discards it. Invalid or zero-total values leave the prior duration unchanged. Start hides the wheels and shows the live face; Pause keeps that face and leaves duration locked. Reset clears the native `has_started` flag and restores the wheels. The Settings ticker advances the numeric face and SVG progress ring from the host's Timer session. Horizontal swipe or either icon mode button calls the same mode-change transaction as before.

The Counter Chart reads `get_counter_chart` for the selected balance, then turns each run start/end into a sloped balance segment with a flat gap between runs. The current running run contributes one replaceable endpoint derived from the host's monotonic receipt anchor; its visible marker pulses while counting. Time ranges change the visible linear timestamp scale; only 1D is offered before two days of history. The selector chooses Off, Auto, 10 days, 50 days, or 200 days; only one average is drawn. Auto restores the old range-adaptive window: 1 hour for 1D, 12 hours for 7D, 3 days for 1M, 14 days for 6M/YTD, 30 days for 1Y, 90 days for 5Y, and one twentieth of the All span bounded to 1 hour–90 days, reduced to at most one quarter of available history and rounded to a minute. Fixed periods require their full recorded history. Average integration includes points before the visible x range. A local-midnight baseline makes today's signed change start at zero, and the percentage divides change by the baseline magnitude; nonzero change from a zero baseline shows an em dash instead of a percentage. The quote updates each running second. Pointer movement draws a vertical line and shows interpolated balance and the selected average at the same timestamp. The selection is remembered in WebView localStorage; an older saved on/off choice maps to Auto, and the legacy boolean stays synchronized. Chart.js handles horizontal panning, wheel zoom, and resizing. Dragging the right scale enters manual vertical scaling; double-clicking that scale restores vertical auto-fit, while Fit restores both axes. The plot's loading text appears only during a history read. Alpine destroys the chart and timer when the card is removed.

Counter's appearance view key includes Display format and Direction glow in the shared Appearance card on Settings. Its Behavior view key composes a separate AFK card, while its Settings view key composes the Controls workbench. Format still saves through `editAddonOption`, and glow still saves `counter_halo_intensity_percent`; no Counter Details modal is registered. Timer and Progress use preferences cards; Progress also contributes bar controls to Appearance.

Counter and Todo definitions register a management view and heading key. Vite's [fragment composer](../../build-fragments.js) includes Counter's table inside its workbench and Todo's task list on Tasks; the page invokes existing Counter host and Todo store methods from the rendered controls. No additional native action or saved option is introduced.

The Todo panel uses content width until the screen-width cap, then [addon-panel.js](../../todo-ui/addon-panel.js) reduces a long task name's font size before ellipsis. The separate panel bounds and scrolls a long list and offers a Settings link for rows beyond its visible limit. The outer glass remains translucent, while the expanded detail card is opaque to keep text readable over a bright desktop. Its shared shadow fits within the floating-surface paint inset. Settings task lists retain a thin themed scrollbar.

Todo display receives a native task snapshot and local time, filters by the saved project and sort choices without a due-week limit, then supplies colored due indicators and recent completed rows. Recurrence and durable completion are native responsibilities.

For a running native Counter snapshot, [state.js](../../state.js) records receipt time and [counter.js](../counter.js) advances the visible balance from that monotonic anchor. A native Stop replaces the estimate with the committed database balance. No history query or graph is rendered in this folder.

Date and Progress weekday rendering, and Region clock labels, still call the shared localization functions. Their import path is now [i18n/index.js](../../../i18n/index.js); the workflows below keep their existing data and native boundaries.

Counter's [display formatter](../counter.js) reads `value_ms`, running direction, and start time from the supplied native snapshot, `counter_halo_intensity_percent` from shared settings, and `options.format` from the Counter instance. It returns `H:MM:SS` for `hms` (also the fallback for older empty options) or `D:HH:MM` for `dhm`, regardless of elapsed hours. The pure [appearance helper](../signed-balance-appearance.js) maps the signed value to a text color and state name, and maps the running direction to `up` or `down` for [shared text-glow styling](../../../ui/text-glow.css). It scales the two glyph-shadow opacities from the setting; 50% uses the Ctrl-held clock's shadow opacities with closer blur, while native settings validation rejects out-of-range saved values. A negative balance counting up therefore keeps red text with a blue glow; the opposite combination keeps blue text with a red glow. Zero leaves the configured text color in place, and Stop removes the colored glow. The clock consumes the display result, including when Counter shares a layout row, and its existing measured resize path grows with wider hour or day numbers. Its three menu actions and Settings-only reset descriptor use the [host workflow](../../doc/workflow_diagram.md); this folder performs no persistence or shutdown write.


The Timer definition builds Mode choices for both modes and Set choices only in countdown mode. [countdown-presets.js](../countdown-presets.js) supplies the same elapsed-session confirmation metadata and bounded sorted-list editing to Timer and Progress. Timer's Settings selector dispatches the same mode choice as the clock menu; a running or elapsed session can be reset after confirmation. Native validation is authoritative if another window changes state while confirmation is open. See [the host workflow](../../doc/workflow_diagram.md).

For Region clock editing, [region-picker.js](../region-picker.js) joins browser-supported time zones with the bundled [IANA country map](../zone-country-codes.js), then derives localized and English names with `Intl.DisplayNames`. The [view](../../views/region-clock.html) filters those records from a transient query and sends only a chosen ID to the existing option editor. A Settings language change rebuilds the records; Escape and blur reset the query to the current selected label. The [display formatter](../region-clock.js) continues using the saved zone ID.

For an enabled countdown, `progressAddon.actions` returns Start/Pause and Reset for the clock menu using the same per-ID session state as the Settings buttons. The menu's Set control renders choices supplied by `progressAddon.menu.choices`; its native action emits a new session map, and the definition's next action calculation changes only the selected row's Start/Pause label. The other Progress modes return no actions.

The required `iconPath` travels from each compiled definition through the registry catalog to an SVG `path` attribute in Settings. Registry validation rejects a missing or empty path before Vite builds the page. The same path appears beside each configured rail member; the add-on kind and saved options stay unchanged. The class diagram shows the shared object contract, rather than JavaScript inheritance.

```mermaid
classDiagram
    class AddonDefinition {
      kind
      iconPath
      maxInstances
      createOptions()
      describe()
      display()
      editor
      actions()
    }
    class DateAddon
    class RegionClockAddon
    class TimerAddon
    class ProgressAddon
    class CounterAddon
    class TodoAddon
    DateAddon ..|> AddonDefinition
    RegionClockAddon ..|> AddonDefinition
    TimerAddon ..|> AddonDefinition
    ProgressAddon ..|> AddonDefinition
    CounterAddon ..|> AddonDefinition
    TodoAddon ..|> AddonDefinition
```

The six definition objects live in [date.js](../date.js), [region-clock.js](../region-clock.js), [timer.js](../timer.js), [progress.js](../progress.js), [counter.js](../counter.js), and [todo.js](../todo.js). The notation describes their common fields; no runtime class or inheritance is created.

```mermaid
sequenceDiagram
    participant Clock as Clock or Settings preview
    participant Registry as Built-in definition
    participant Native as Native session snapshot
    Clock->>Registry: display(instance, settings, time, session)
    Registry->>Native: Read supplied snapshot
    Registry-->>Clock: Text, color, signed state, or other display data
    Clock->>Clock: Apply view-local animation history
```

Definitions calculate display data without writes. Timer and Progress editors read the host's shared reactive sessions and write draft resets through its setters before using the existing Settings save path. [The host workflow](../../doc/workflow_diagram.md) covers actions and persistence.

## Todo List improvement flow (2026-12-13)

Todo display receives the native task snapshot and current local date → applies saved project and sort choices → renders due colors and recent completions. The hidden horizon option drives native future generation only.

## Todo display flow (2026-12-21)

Todo options -> saved add-on configuration -> filtered and sorted panel tasks; CSS draws the project color dot.

## Todo display correction flow (2026-12-21)

Todo snapshot -> all active tasks plus recent completions -> project filter -> sort -> first ten panel rows and a remainder link.
