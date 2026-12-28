# Add-on test workflow

## Timer finish visibility (2026-12-28)

Create a Timer with the two visibility switches → pass fixed dates and sessions to `displayAddon` → assert default visibility, the 29,999/30,000 ms boundary, held visibility, and legacy behavior. No real clock or notification popup is started by these tests.

## Progress names and controls (2026-12-27)

Run the focused Progress test after changing the display calculation, editor methods, appearance options, or countdown wheel. It checks one selected Daily time row and the option's independent per-instance behavior.

Progress test fixture → `progressDisplay` with multiple saved ranges → one currently tracked clock row; `progressControlPercent` with a Settings ticker time and optional countdown session → the same text value. Tests advance across two Monday ranges, then an unscheduled day, a date interval, and an unstarted or partially elapsed countdown. They do not open the Settings WebView.

An editor fixture submits an invalid intermediate pair, observes no save, then submits a corrected pair and observes one save plus the new sorted index. The WebView owns the temporary input draft.

`node --test --test-isolation=none` runs these tests in one process when child processes are unavailable. [Layout tests](../layout.test.js) supply card, centered-content, and rail viewport rectangles, drag an instance, then assert the resulting order or intact pair after an outer-margin or offscreen release. Counter tests create local fixtures, call [displayAddon](../../model.js) and [chart data helpers](../../builtins/counter-chart-data.js), then assert their returned values. They do not open a WebView or modify saved Counter data. Native window acceptance remains in the [clock backlog](../../../clock/doc/backlog.md).

The registry test composes the bundled Settings markup, checks Progress's registered card fragments and removed Details route, and reads all four locale objects to verify section title key coverage. It runs after the repository localization gate in `npm run test:frontend`.

A class diagram would misrepresent these independent test functions as runtime objects, so it does not apply. The [parent workflow](../../doc/workflow_diagram.md) describes the actual add-on state and display pipeline.
