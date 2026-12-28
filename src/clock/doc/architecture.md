# Clock page architecture

## Clock tick work (2026-12-28)

[main.js](../main.js) retains the 200 ms tick for live add-ons, opacity, and local-day rollover. It rebuilds the clock digit parts only when the second changes, clock settings change, or a number-change mark expires. The add-on display path uses one traversal and one shared tick context, while each visible add-on still receives a fresh display at the original cadence. Rust continues owning click-through and window lifecycle.

## Progress range names and countdown (2026-12-27)

The Progress clock row shows one selected Daily time bar and optional percentage. Range names stay in Settings Controls; the bar's accessible label keeps the selected time interval.

## Progress daily range display (2026-12-27)

The [shared Progress calculation](../../addons/builtins/progress-display.js) now supplies one row for a Daily time instance: the first scheduled range that has not finished, or the final range after all finish. The [clock row](../../addons/views/clock-row.html) continues rendering the supplied rows, so it shows one bar without a clock-specific selection rule. Date and countdown remain single-bar modes. The saved ranges, clock click behavior, and window measurement path are unchanged.

## Counter Today only (2026-12-23)

[main.js](../main.js) requests the existing `get_counter_chart` projection only while Counter's Today only preference is enabled. It caches that selected-balance snapshot and reuses [chart data helpers](../../addons/builtins/counter-chart-data.js) once per displayed second to calculate the signed change since local midnight, including a live run crossing midnight. Counter state changes and local midnight refresh the snapshot; stale responses are ignored. A pending or failed read shows a dash rather than an all-time value. A failed read gets at most three retries, after 2, 5, and 15 seconds; changing the selected Counter or local day starts a new budget, while turning the mode off cancels pending retries.

## Optional stack background (2026-12-23)

The [clock page](../../../windows/index.html) adds the shared [glass surface](../../ui/doc/architecture.md) to `.clock-container` only when `clock_background_enabled` is true. It covers the digits and rendered in-window add-ons; the Todo panel remains a separate native window. `clock_background_transparency_percent` changes only the background alpha, defaulting to 16% transparency for older files while the background switch defaults off. The existing [visibility helper](../clock-visibility.js) still fades the entire clock for schedule and pointer proximity, and the tight clock window omits the external glass shadow.

The desktop clock entry in [windows/index.html](../../../windows/index.html) loads [main.js](../main.js) and [style.css](../style.css). `main.js` owns the Alpine `clockApp`, settings/event subscriptions, digit drag, native position save, measured resize, and the anchor sent to the Todo panel. Rust remains authoritative for click-through and effective modifier state; the page consumes `ctrl-state` rather than deriving it from local key events. See the [parent frontend architecture](../../doc/architecture.md) and [native input architecture](../../../src-tauri/src/input/doc/architecture.md).

[time-format.js](../time-format.js) formats local or IANA-zone time for the clock, Settings, and Region add-on. [clock-animations.js](../clock-animations.js) supplies the number-change marks used by clock and Settings preview. [clock-layout.js](../clock-layout.js) computes only clock bounds; [clock-visibility.js](../clock-visibility.js) computes content opacity from saved settings, proximity, and modifier state. These helpers do not persist settings or change native windows. The page renders add-ons through the existing [add-on host](../../addons/doc/architecture.md). No network service, credential, or new deployment component belongs to this folder.
