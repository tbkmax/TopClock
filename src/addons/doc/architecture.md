# Frontend add-on host architecture

## Todo retention and recurring management (2026-12-28)

[todo-store.js](../todo-store.js) keeps the existing task snapshot path and forwards an optional future-edit flag to the focused editor. The Todo add-on definition registers a separate [retention Preferences fragment](../views/todo-retention.html); the policy and recurring-series rows are fetched by [Settings](../../settings/settings-todo.js) directly from native `todo.db` commands, not stored in the visual add-on instance. Series Delete hides its rule and keeps its task instances as independent one-time tasks; the existing snapshot event refreshes every task view. Removing the visual instance leaves task, series, and retention records available to native maintenance.


## Progress names and countdown (2026-12-27)

Progress's optional Daily time name stays in the existing instance shape and appears only in Controls. Its countdown wheel is frontend-only and its session remains keyed by Progress ID. The Timer definition and its UI are independent.

## Progress Controls live value (2026-12-27)

The registered [Progress view](../views/progress.html) groups direct icon-led mode buttons and one read-only percentage in a bounded Controls surface. Its date, named week-grid, and auto-hide sections share a body keyline; the date arrow and other SVGs are visual cues with hidden accessibility semantics. [Progress display](../builtins/progress-display.js) selects one range scheduled today: the first unfinished one, or the final one after completion. The clock renders that single bar without the name, and [Progress editor methods](../builtins/progress.js) read its percentage at the Settings ticker time; a day without a scheduled range reads 0%. Time fields save a valid change on commit and keep an invalid pair as an unsaved draft. The add-on host session subscription and native action routing are unchanged; optional range names extend the saved options.

## Todo prerequisite choices (2026-12-27)

[todo-graph.js](../todo-graph.js) selects prerequisite choices by project and completion timestamp. Completed tasks remain available to the connected graph for existing links, but cannot be newly selected from the Depends on list. The editor keeps saved links in its draft and native storage continues to own dependency changes.

## Timer display visibility contribution (2026-12-24)

Timer registers `timer-appearance` through the existing allowlisted Appearance slot. Its definition reads optional `show_after_start` and `hide_finished_after_30_seconds` instance options and returns `hidden` through the normal display contract before Start or 30 seconds after a finished countdown when both switches are on. A saved native Snooze or Stop hold keeps the finished row visible until Reset. The host's action and menu routes do not depend on clock visibility; the clock already removes hidden results before paired layout. See the [Timer definition](../builtins/doc/architecture.md) and [view](../views/doc/architecture.md).

## Counter Today only (2026-12-23)

The shared [display model](../model.js) passes the clock page's optional Counter today change to the [Counter definition](../builtins/counter.js). Other consumers omit it and keep the saved all-time balance; the native Counter collection remains authoritative.

## Counter workbench registration (2026-12-23)

Counter now registers a Controls workbench through the existing `settingsViewKey` rather than a separate `chartViewKey`. The workbench includes its registered management fragment through the allowlisted build-time slot, preserving one table implementation. [Counter chart](../builtins/counter-chart.js) still reads native history and uses the same WebView-local average preference. Count actions and confirmed Reset still dispatch through the existing host and native adapter. No saved setting or command contract changed.

## Timer preset card contribution (2026-12-23)

[registry.js](../registry.js) accepts an optional `preferencesViewKey`, translated title, and visibility predicate for a Settings inspector card. [build-fragments.js](../build-fragments.js) inserts only registered preferences fragments through the allowlisted `preferences-types` slot. Timer uses this for its countdown-only preset and reset-warning controls. Progress now uses the same countdown-only card and the Appearance slot for bar controls; the unused Details route was removed. The card changes presentation only; both preset lists, native menu choices, and Settings save fields keep their existing owners.

## Todo Tasks query controls (2026-12-20)

[todo-query.js](../todo-query.js) keeps its project, text, due-period, and sort selectors. [Settings](../../settings/settings-todo.js) passes project, search, and sort to active and archive queries; the Todo Tasks page does not expose due-period, Due only, or manual-order controls.

## Settings child pages (2026-12-20)

[instance-editor.js](../instance-editor.js) still creates and removes native add-on instances and pairs. Add now selects the new instance's child page, while Remove closes that page if it was selected. [Settings](../../settings/doc/architecture.md) owns the temporary child-page and catalog state. The registry's existing icon path supplies each installed sidebar item's icon; definitions and saved add-on fields are unchanged.

The overview scrolls on `#addon-layout-rail`, while `.addon-rail-content` bounds the centered cards. Pointer auto-scroll continues to use the rail. On release, [instance-editor.js](../instance-editor.js) accepts a split drop only within both the content width and the visible rail height, so the extra side margins and offscreen content cannot split a pair.

## Todo default sort (2026-12-20)

[todo-query.js](../todo-query.js) exports `DEFAULT_TODO_SORT` as `created` and applies it when callers do not specify a sort. Project ordering groups by project name and then newest-created task.

## Todo UI refinement (2026-12-13)

The pure [Todo query selector](../todo-query.js) parses one global search string into plain words and explicit `#tag` terms (including quoted multiword tags). It matches task title, description, and project names for plain words; tag terms match assigned tags. Queries span all projects without changing saved manual order.

The shared Add-ons inspector reads an optional `inspectorTitleKey` from a compiled definition for its options section. Timer, Progress, and Counter use flat Controls pages; other add-ons keep their registered option presentation. A definition can declare `preferencesVisible(addon)` for an inline card; Timer and Progress use it to show preset and warning controls only in countdown mode. The fragment composer and action registry stay shared; Timer's icon controls use the same host actions and native session as the menu and desktop clock. [Built-in Timer behavior](../builtins/doc/architecture.md) owns wheel and typed duration calculations and formats `1:00` without a leading zero; [view markup](../views/doc/architecture.md) owns the Settings-only face. The desktop add-on consumes the same formatter.

The Todo panel and focused editor page modules now live in [todo-ui/](../todo-ui/doc/architecture.md). The shared Todo store, definition, fragments, and native action contract remain in their existing add-on owners. This page move does not add another Todo state store or action route.

The add-on view build transform still runs after the new [Settings panel assembly](../../../windows/settings/README.md), so registered view slots inside the Add-ons panel resolve in the final Settings entry. The add-on registry and runtime contract are unchanged.

The Counter host consumes the existing `counter-state-changed` collection after an AFK correction; a timely return under the default preference needs no state event because the run continues. It does not read Windows activity or calculate a cutoff; the native Counter database remains authoritative.

The Counter definition uses its Settings view slot for a combined Controls workbench and retains its registered management slot for the balance table. [The fragment composer](../build-fragments.js) bundles the management fragment inside the workbench at build time. [Counter chart](../builtins/counter-chart.js) reads the selected collection through Settings state, queries native run history separately, and never writes chart state to add-on options. Its live quote, daily change, and cursor are view-local; its single Off/Auto/10/50/200-day average selection uses WebView localStorage. Manual scale and range stay transient.

The registry accepts optional `appearanceViewKey`, `behaviorViewKey`, and `settingsViewKey` fields. [build-fragments.js](../build-fragments.js) composes only declared fragments into the selected inspector. Counter uses [counter-workbench.html](../views/counter-workbench.html) for Controls, [counter-appearance.html](../views/counter-appearance.html) for Display format and Direction glow, and [counter-afk.html](../views/counter-afk.html) for a Behavior card. It has no Details view. Other add-ons keep their registered fragment routes.

The [native adapter](../native-adapter.js) maps `counter_manage` and Counter collection payloads. [state.js](../state.js) keeps the full collection for Settings and projects its selected profile into `counterSession` for the existing clock formatter and menu actions. It adds a view-local monotonic receipt anchor only to that selected running profile. [host.js](../host.js) exposes management through the same reactive store. The single Counter add-on's `options.format` is shared across balances; names are Settings-only and the clock stays numeric. The [registry](../registry.js) optionally declares `managementViewKey` and `managementTitleKey`; [build-fragments.js](../build-fragments.js) bundles Counter's table inside its Controls workbench and Todo's tasks on its Tasks page.

The [Settings dashboard helper](../instance-editor.js) returns above rows, one clock boundary, and below rows without section-heading flags. [Settings](../../../windows/settings.html) owns the live time display without placeholder cards. The helper still changes saved placement only through the existing reorder and save methods.

The Settings rail's member-name fragment in [views/settings-row.html](../views/settings-row.html) uses the page-owned [fit-text directive](../../settings/fit-text.js). This is a visual adaptation to localized names; the add-on model, host, and persisted fields are unchanged. See the [view architecture](../views/doc/architecture.md).

Todo keeps its registry definition, settings order, and event-backed snapshot in this folder. [addon-panel.js](../todo-ui/addon-panel.js) now consumes that snapshot in a separate WebView; [main.js](../../clock/main.js) excludes Todo from its rendered clock rows. The bundled Todo fragment is shared through the fixed build-time view composer. Other add-ons keep the existing host and row layout.

[todo-store.js](../todo-store.js) exposes complete, uncomplete, and delete commands through the same revision-guarded snapshot path. A task mutation emits one `todos-changed` snapshot across webviews; the archive is a separate query refreshed while open in Settings. Task recurrence remains owned by native SQLite.

[visibility.js](../visibility.js) applies the saved per-instance `modifier_only` rule to every add-on; absent fields remain false. [todo-store.js](../todo-store.js) subscribes to `todos-changed` and rejects stale read or command responses. The fixed registry adds a singleton Todo definition while the existing pair allowlist excludes it. Todo task records remain separate from `AddonInstance` options.

The [native adapter](../native-adapter.js) now supplies a UUID on each Counter action while retaining the `counter_action` command and `counter-state-changed` event. [state.js](../state.js) adds a transient `performance.now()` anchor to running snapshots in each webview. That field never enters saved settings; Rust's [Counter database](../../../src-tauri/src/addons/counter_db.rs) remains the accepted balance and history source.

Add-on regression tests live in [tests/](../tests/). Shared files cover the registry, runtime routing, and layout; one file per built-in add-on covers its behavior. The folder contains only tests, so [repository guidance](../../../AGENTS.md) exempts it from its own `doc/` folder. [package.json](../../../package.json) uses Node test discovery to include future `*.test.js` files automatically.

[model.js](../model.js) imports translation functions from the [shared localization folder](../../i18n/doc/architecture.md). Add-on definitions still own their labels and display behavior; this path change does not alter their registry or native action contract.

The [controller](../controller.js) derives all configured clock-menu switches through [addonLayout](../layout.js), then emits one switch per member, including disabled members. Paired switches carry a Combined marker for the menu and palette. Names come from each compiled definition's `describe` method. The [native adapter](../native-adapter.js) sends a typed `set_addon_enabled` command for one instance; the host exposes this separately from runtime Start/Pause/Reset actions. The menu owns whether a successful control closes the window. See the [frontend menu architecture](../../doc/architecture.md).

Grouped menu definitions can now supply named sections. [controller.js](../controller.js) flattens them for choice revalidation and preserves the existing Progress choice contract. [native-adapter.js](../native-adapter.js) maps Timer mode and preset choices to separate native commands; [state.js](../state.js) applies Timer command results only when no newer Timer event arrived. Both add-ons still share one host contract, while their saved presets remain independent. Timer and Progress declare allowlisted preferences card fragments.

The Settings-only [Region picker](../builtins/region-picker.js) builds searchable records for its [view](../views/region-clock.html) from browser-supported IANA zones, the bundled [country map](../builtins/zone-country-codes.js), and localized/English names. The Settings page rebuilds those records on a language change. Each editor owns its transient query and active result. Only a chosen zone ID reaches `editAddonOption`; the [Region display definition](../builtins/region-clock.js), host, and saved `options.time_zone` contract are unchanged. See the [frontend architecture](../../doc/architecture.md) for persistence.

The shared [layout helper](../layout.js) turns flat instances and optional `addon_pairs` into single or two-member rows. [instance-editor.js](../instance-editor.js) applies reorder, combine, swap, split, add, and remove operations to the Settings draft and saves through the existing controller. Pointer targeting uses the overview cards and clock block; drop acceptance also checks the centered content width and visible rail height. The editor tracks a transient selected ID; Settings opens that ID in a full-width child page. Date, Region clock, Timer, and Counter can pair with one another. Progress cannot enter a pair.

The add-on controller composes menu entries for the separate menu webview. Definitions may declare a grouped menu with sections and choices; Progress supplies per-instance Start/Pause and Reset plus shared duration choices, while Timer supplies Mode and its own Set choices. `dispatchMenuChoice` rechecks the current instance before the native adapter invokes the atomic transaction. Definitions may declare a `preferencesViewKey` for an inspector card; Timer and Progress use that route for their preset editors. Counter provides the app-wide Direction glow control when selected. These compiled view contributions keep markup out of the native action contract.

This folder owns the fixed built-in registry and shared add-on host. The separate [mouse palette](../../palette/doc/architecture.md) consumes this host's menu contributions without adding a registry kind or an `AddonInstance`. The [frontend architecture](../../doc/architecture.md) covers the four Alpine pages; [built-in definitions](../builtins/doc/architecture.md) own type behavior, and [bundled views](../views/doc/architecture.md) own markup.

| File | Responsibility |
| --- | --- |
| [registry.js](../registry.js) | Registers all six built-ins; requires an icon path and validates definition shape and known actions; supplies catalog metadata |
| [layout.js](../layout.js) | Derives single and paired rows, scales child display sizes, and performs pure pair/order operations |
| [controller.js](../controller.js) | Resolves current instances, checks action role and enabled state, and composes clock-menu contributions |
| [host.js](../host.js) | Constructs one reactive store and controller for each clock or Settings webview |
| [state.js](../state.js) | Owns the reactive native session snapshot, subscribes to session events, rejects stale command responses, and disposes listeners |
| [native-adapter.js](../native-adapter.js) | Maps typed actions to existing Tauri commands and events |
| [model.js](../model.js) | Creates instances and delegates shared display results to type definitions |
| [instance-editor.js](../instance-editor.js) | Adds, removes, selects, and reorders instances around the clock block; the Settings page composes one selected type editor |
| [build-fragments.js](../build-fragments.js) | Allowlisted Vite HTML composition from bundled views |
| [contracts.json](../contracts.json) | Checked kind and action IDs shared by frontend and Rust tests |
| [tests/](../tests/) | Add-on routing, state, view composition, editing, and per-add-on display regression tests |

The registry contains compiled definitions only. Each definition supplies an SVG path used in the Add catalog, overview rail, and installed sidebar child. Registry validation rejects a definition without an icon. Definitions also supply fresh options, a pure display result, Settings descriptions and rules, bundled view keys, and action descriptors. Icons are bound as path attributes without runtime HTML insertion. The clock, menu, and Settings pages each create one host with the same Alpine-reactive session object. Rust remains authoritative for saved settings and sessions. [model.js](../model.js) passes named session context to definitions.

The controller checks actions before and after the Settings save flush. The adapter maps action descriptors to `timer_action` and `progress_timer_action`, and menu choices to Timer or Progress commands, with the existing event names. Rust revalidates targets and persists before broadcasting. A command result cannot overwrite a session event received while that command was pending. The stable reactive snapshot makes Start/Pause labels update when either a command response or event changes a session. `dispose()` removes the add-on event subscriptions when Alpine destroys the page.

All views are local files inserted by [the Vite helper](../build-fragments.js) before Alpine starts. The host never renders settings, server responses, or arbitrary paths as HTML. Text values use Alpine text bindings; the native validator remains the final settings boundary. No package installer, remote code, account, credential, or network service is present.
## Counter integration

The [Counter definition](../builtins/counter.js) is a singleton with an optional `options.format` choice; empty options from new or older instances resolve to `hms`, while selecting `dhm` saves that field. Its glow intensity belongs to shared `ClockSettings.counter_halo_intensity_percent` (0–100, default 50 for older files). Its signed runtime balance is projected from the selected profile in the native Counter collection, independently of Timer and Progress. Its shared display result uses `H:MM:SS` or `D:HH:MM` by choice at every duration; the [signed-balance helper](../builtins/signed-balance-appearance.js) maps balance sign and running state to the blue/red active palette or lighter stopped palette, while active direction supplies a separate `up`/`down` text glow scaled by the shared setting. [state.js](../state.js) subscribes to `counter-state-changed` in the same per-webview reactive store; [native-adapter.js](../native-adapter.js) maps its actions to `counter_action` and management to `counter_manage`. The menu derives Count up, Count down, and Stop from the definition. Settings exposes profile selection, naming, format, Direction glow and Today only in Appearance, and confirmed Reset. The shared [clock row](../views/clock-row.html) applies Counter's semantic color, motion hint, and accessible signed state; [the shared glyph glow](../../ui/text-glow.css) stays on Counter's own member rather than its paired layout row. See the [native add-on architecture](../../../src-tauri/src/addons/doc/architecture.md) for persistence and quit handling.

## Todo List improvements (2026-12-13)

`todo-store.js` holds one revision-safe snapshot of tasks, projects, tags, and dependency edges per webview. `todo-query.js` derives search, filters, and sorting; `todo-graph.js` derives the connected dependency view. Rust owns every mutation.

## Todo display update (2026-12-21)

Shared Todo query supports newest-created, due-date, priority, and project-name order. On-top filtering and sorting use the same query; old manual-order data remains stored but has no visible control.
