# Add-on test workflow

`node --test --test-isolation=none` runs these tests in one process when child processes are unavailable. [Layout tests](../layout.test.js) supply card, centered-content, and rail viewport rectangles, drag an instance, then assert the resulting order or intact pair after an outer-margin or offscreen release. Counter tests create local fixtures, call [displayAddon](../../model.js) and [chart data helpers](../../builtins/counter-chart-data.js), then assert their returned values. They do not open a WebView or modify saved Counter data. Native window acceptance remains in the [clock backlog](../../../clock/doc/backlog.md).

The registry test reads all four locale objects to verify section title key coverage; it runs after the repository localization gate in `npm run test:frontend`.

A class diagram would misrepresent these independent test functions as runtime objects, so it does not apply. The [parent workflow](../../doc/workflow_diagram.md) describes the actual add-on state and display pipeline.
