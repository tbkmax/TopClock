# Frontend add-on host changelog

## 2026-12-28

- Recurring series expose Edit, reversible Pause/Resume, and Delete through the existing Settings-to-native series route. Delete converts retained task instances to independent one-time tasks and refreshes the shared snapshot. The square permanent Stop action was removed. The registered views omit their two new explanatory helper lines; task and retention storage paths are unchanged.

- Todo now registers a separate Archive retention Preferences card and passes future-scoped recurring edits to the existing editor. Task snapshots and the display instance still use their previous paths; retention and series state live in `todo.db`.

- Timer's registered Appearance view gained a conditional default-off finished auto-hide switch. Its existing display contract handles the 30-second hide and Snooze or Stop hold without changing shared host routing or paired layout.

## 2026-12-27

- Added Progress range names and separate Progress countdown controls without changing Timer code or host action contracts.

- Daily time now selects one clock bar from its scheduled ranges to match the Controls percentage. Its time editor saves valid committed changes and uses a right-aligned trash icon. Saved ranges and native session routes are unchanged.
- Progress Controls now selects one live percentage beside icon-led mode buttons. A bounded body aligns the date arrow, Add action, week grid, and auto-hide row.
- Added a shared prerequisite-choice selector that excludes completed Todos while leaving saved dependency edges available to the graph.

## 2026-12-26

- Progress uses the existing Appearance and countdown-only preferences fragment slots. The unused Details registry and build slot were removed; native kind, options, actions, and menu contracts remain unchanged.

## 2026-12-25

- Corrected the Todo display workflow description: the panel uses saved project and sort choices, while the hidden horizon remains for native recurrence generation.

## 2026-12-24

- Dragging still auto-scrolls the wider Add-ons overview, while release in its new outer margins no longer splits a pair. Saved pair and order formats are unchanged.
- Timer now contributes an Appearance switch and optional pre-Start clock hiding through existing definition and display hooks. Actions and paired layout remain available without new host routes.

## 2026-12-23

- Added an optional chart-derived Today value to Counter's display context; the saved all-time balance remains the default and native Counter storage is unchanged.
- Registered Counter's combined Controls workbench through its existing Settings view slot. Added an allowlisted preferences card slot for Timer countdown presets and warnings.
- Created [tests/doc](../tests/doc/architecture.md) for the add-on test folder.

## 2026-12-20 to 2026-12-21

- Opening or adding an instance now selects its Settings child page; removing that instance returns to the overview.
- Todo query defaults to newest-created order while explicit choices remain. A temporary Due only filter was added and then removed from the UI; the pure query still accepts due-period input. Todo gained project sort and on-top filter choices.

## 2026-12-12 to 2026-12-13

- Todo gained a revision-safe per-WebView snapshot, query parser, and dependency graph; Rust remains authoritative for mutations.
- Timer display and inspector contributions gained Controls naming, countdown-specific visibility, and concise duration formatting.
- Added an optional Behavior slot for Counter Away detection. Todo panel and editor code moved under `todo-ui/`; add-on commands and saved data remained stable.

## 2026-12-03 to 2026-12-07

- Counter gained selected-balance collection state, management, explicit per-instance format, Appearance and Chart slots, and local chart display preferences. Count actions target the selected ID and reject stale selections.
- The chart's average term and cursor data remain WebView-local; native history uses the existing read path. The settings rail and selected inspector were reorganized without changing saved add-on order.

## 2026-11-12 to 2026-12-01

- Counter gained an independent session channel, confirmed Reset, pairing, signed display, direction glow, and local monotonic receipt anchors. Existing Timer and Progress channels stay separate.
- Todo gained event-backed task state and a separate following panel. Paired add-ons retain independent member switches, size, and stable instance IDs; the Combined switch is on when either member is visible.
- Registry icons, Region city or country search, palette integration, and fitted rail labels changed presentation and discovery without changing saved add-on kinds.

## 2026-11-07 to 2026-11-10

- Created this folder's documentation and routed built-in display, action, menu, and optional card contributions through one registered host. Each WebView uses one reactive session store; native events remain authoritative.
- Pair layout and menu choice validation live in the shared host. Existing settings files and command names remained compatible; no user migration was required.
