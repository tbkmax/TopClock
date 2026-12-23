# Frontend add-on host changelog

### 2026-12-23 - Reuse Settings view for Counter Controls

- Registered Counter's combined chart and balance workbench through the existing Settings view slot. The balance table remains a registered management fragment inside that view; host action roles and native contracts are unchanged.

### 2026-12-23 - Register an inline Timer preferences card

- Added an allowlisted optional preferences card slot and moved Timer preset and warning controls from its Details dialog into that card. Timer's card remains countdown-only; Progress keeps its dialog. Native action and saved settings contracts are unchanged.

### 2026-12-20 - Remove Todo due-only query state

- Removed the temporary Due only option and Settings state after simplifying the Todo Tasks toolbar. The pure query still supports its existing due-period option for callers that pass one.

### 2026-12-20 - Filter Todo tasks with a due date

- Added a Due only view filter that works with project tabs and search without changing stored tasks or sort order.


### 2026-12-20 - Route instances to Settings child pages

- Opening or adding an add-on now selects its own Settings page. Removing the open instance returns to the Add-ons overview.


### 2026-12-20 - Default Todo queries to newest

- Made newest-created order the shared Todo query default; manual order remains available and preserves saved positions.

### 2026-12-13 - Refine Todo list UI

- Added one reusable Todo query parser for global text and `#tag` search. Search and sort continue to operate on the event-backed Todo snapshot.

### 2026-12-13 - Improve Todo List

- `todo-store.js` holds one revision-safe snapshot of tasks, projects, tags, and dependency edges per webview. `todo-query.js` derives search, filters, and sorting; `todo-graph.js` derives the connected dependency view. Rust owns every mutation.

### 2026-12-12 - Share concise Timer text

- The compiled Timer formatter now shows `1:00` rather than `01:00` in Settings and on the desktop add-on. Typed wheel edits still save through the existing host and Settings path.

### 2026-12-12 - Show Timer Details only for countdown

- Added an optional definition hook for Details visibility, keeping Timer's mode rule out of the shared inspector markup. Timer controls still use the same native action and save boundaries.

### 2026-12-12 - Name Timer Controls through the registry

- Added an optional inspector title key so Timer and Counter label the shared card as controls without a kind check in the Settings template. Timer actions still dispatch through the add-on host.

### 2026-12-12 - Give Todo windows a folder

- The Todo panel and editor page files now live under `todo-ui/`; their add-on data and native actions are unchanged. The new folder includes its own four documentation files. No user action is required.

### 2026-12-12 - Keep add-on views in assembled Settings

- Add-on views continue to appear in Settings after its panel source was split. The compiled page still uses the existing registered views; no user action is required.

### 2026-12-12 - Compose a separate Counter AFK card

- Added an optional Behavior view slot so Counter AFK settings have their own card without adding Counter-specific markup to the shared inspector.

### 2026-12-12 - Display native AFK corrections

- Counter views use the existing collection event after an AFK stop. Instance options and action names are unchanged. No operator action is required.

### 2026-12-07 - Expose Auto and live chart readouts

- The Counter Chart adds Auto, a local-midnight daily change quote, and a vertical cursor with synchronized values without changing add-on options or native events.

### 2026-12-07 - Select one fixed Counter average

- The Chart card now stores one Off/Short/Middle/Long term and keeps the older boolean preference synchronized. No add-on option, command, or native event changed.

### 2026-12-07 - Keep Counter Chart display preferences local

- The Counter Chart remembers its moving-average toggle in WebView localStorage and supports a draggable right scale and pulsing running marker without changing add-on options or native events.

### 2026-12-07 - Bundle an optional chart card

- Added a registered chart view slot used by Counter above its Balances card. The definition and fragment composer keep chart content out of the shared inspector controls; no add-on option or action contract changed.

### 2026-12-04 - Allow an add-on without a Settings fragment

- The fragment registry now permits an omitted Settings view. Counter uses its Appearance view for Display format and Direction glow while the shared Controls card retains its actions; other add-ons keep their registered Settings views.

### 2026-12-04 - Bundle optional Appearance controls

- Added an optional appearance fragment slot. Counter uses it for Direction glow and no longer advertises a Details modal; Timer and Progress keep theirs. Settings persistence and action routing are unchanged.

### 2026-12-03 - Register optional content cards

- Counter and Todo definitions now opt into separate Balances and Tasks cards in the Settings inspector. The registry bundles only their local views; runtime state, commands, and saved fields are unchanged. No migration or operator action is required.

### 2026-12-03 - Project selected Counter balance

- Added a collection snapshot and management call to the shared add-on host. Clock display still receives one numeric session; Settings receives all names and the selected ID. Count actions include the selected ID to reject stale requests.

### 2026-12-03 - Save Counter format per instance

- The Counter definition now edits a manual hours or days format through the existing add-on option path. An older instance without the option uses hours; action routing and session state are unchanged.


### 2026-12-01 - Keep the clock boundary simple

- The Settings dashboard row helper now returns above rows, one clock row, and below rows without section-heading flags. Settings shows a live clock without empty-side cards at that boundary; ordering and saved add-on state are unchanged. No operator action is required.

### 2026-12-01 - Fit Settings rail names

- The shared rail member view now opts into measured one-line name fitting through the Settings page. Add-on state and serialization are unchanged.

### 2026-11-29 - Require icons in the add-on registry

- Each compiled definition now supplies an SVG path. Registry validation requires it, and catalog metadata carries it to Settings; the same path renders beside configured members. Saved add-on data and runtime actions are unchanged.

### 2026-11-29 - Select add-ons beside their layout

- Settings now keeps one local selected instance for its middle editor, with a valid-instance fallback after removal or readback. Pointer reordering uses the right rail's scroll bounds; saved add-on order, pair data, and actions retain their contracts. The removed Add-ons preview no longer computes display rows in Settings.

### 2026-11-28 - Move Todo display into a following panel

- Kept Todo's registry and snapshot path while moving its visible clock display to the separate add-on panel. Clock rows now exclude the Todo instance.

### 2026-11-25 - Add Todo undo and delete routing

- Added store commands for undo and single-task deletion while retaining the existing event-backed task snapshot and separate archive query.

### 2026-11-25 - Add Todo List

- Registered Todo and its quick-add action, added an event-backed task snapshot, and made modifier-only visibility a reusable per-instance policy. Existing add-ons default to their prior visibility.

### 2026-11-19 - Anchor Counter snapshots in each webview

- The shared add-on state now attaches a local monotonic receipt time to running Counter snapshots, and the native adapter sends an action UUID. Existing command/event names and menu roles remain compatible. No user action is required.

### 2026-11-17 - Treat any visible pair member as Combined on

- The shared pair enabled helper now reports on when either member is enabled. The Settings group control turns both off from that state and turns both on from fully off; member switches remain independent.

### 2026-11-17 - Keep pair membership while switching members

- Combining no longer copies one member's enabled state to the other. The menu and palette receive a switch per member, while the display keeps pair scale for a lone visible member. No saved field or action command was added.

### 2026-11-17 - Split add-on regression tests by responsibility

- Moved 27 tests from one add-on test file into eight files under `src/addons/tests/`, separating shared registry, runtime, and layout checks from Date, Region clock, Timer, Counter, and Progress checks. `npm run test:frontend` now discovers test files automatically; add-on behavior and saved data are unchanged.

### 2026-11-17 - Follow shared localization folder

- The add-on model now imports the relocated localization module. Menu and Settings add-on labels retain their existing keys and behavior; no saved settings change is required.

### 2026-11-17 - Open shared Counter glow setting in Details

- Counter now declares an allowlisted Details view for the app-wide 0–100% glow setting, opened only from the catalog. The display model scales the clock's Ctrl-style text glow for clock and preview; older settings use the 50% default without a migration. Counter instance options remain empty.

### 2026-11-17 - Keep Counter direction on its own display member

- Counter's display result now carries active count direction separately from the signed balance color. Single and paired layouts preserve the glyph glow on Counter alone in the desktop clock and Settings preview; saved instances and native sessions are unchanged.

### 2026-11-16 - Remove palette implementation from add-ons

- The palette now consumes the add-on host from `src/palette/`; add-on kinds, actions, and sessions remain unchanged.

### 2026-11-16 - Fit combined palette names

- The palette now scales labels such as Date+Counter to the available sector width. The shared add-on host and saved instance names remain unchanged.

### 2026-11-16 - Dismiss palette before host actions

- Palette release now closes the overlay before the shared host runs a selected add-on action. The action definitions, command routing, and add-on instance data remain unchanged.

### 2026-11-16 - Place the mouse palette beside the add-on host

- Added a dedicated `palette/` folder and its documentation. The palette reads current menu actions and switches from the existing host; it does not create an add-on instance or duplicate action definitions. Its General and Shortcuts controls remain outside the instance dashboard.

### 2026-11-13 - Cover Counter running and stopped colors

- The display regression test now checks positive and negative balances while running and stopped. The clock and preview continue to use the same definition result; action routing and saved sessions are unchanged.

### 2026-11-12 - Supply configured menu switch rows

- The add-on host now lists enabled and disabled instances for the clock menu, combines paired members into one switch row, and routes switch requests to the native settings command. Existing runtime action descriptors remain unchanged; no saved schema changes are required.

### 2026-11-12 - Test Counter's minute-preserving day format

- Display regression coverage now checks two-digit hours and the `D:HH:MM` boundary at 100 hours. The shared host and session routing are unchanged.

### 2026-11-12 - Allow Counter in combined rows

- Counter can now share the existing two-member layout with Date, Region clock, or Timer. Both members keep independent settings and runtime sessions; the shared pair switch and size work as before. Existing saved pairs need no migration.


### 2026-11-12 - Add an independent Counter channel

- The shared add-on host now observes Counter sessions, routes Count up, Count down, and Stop from the clock menu, and permits confirmed Reset from Settings. Existing Timer and Progress state remains separate. No action is required for existing settings.

## Latest update

### 2026-11-10 - Route Timer menu sections through the host

- Grouped add-ons can expose named menu sections. Timer Mode and Set choices use the same current-instance checks and reactive session store as Progress; native command results cannot replace newer session events.

### 2026-11-09 - Index Region countries for search

- Region editing now matches country names in English and the selected language, city names, and full IANA IDs. The option editor still receives only a selected zone ID; add-on storage and action routing are unchanged.

### 2026-11-09 - Filter Region time zones in Settings

- The Region editor now searches by city or full zone ID while preserving the exact selected `time_zone` value and normal add-on save path. A focused regression test covers `taipei` and exact-ID selection.

### 2026-11-09 - Derive and edit two-member add-on rows

- Added reusable pair layout and editing operations while retaining stable instance IDs and type-specific behavior. Group movement preserves both members; dragging one member out dissolves the pair and removes its shared scale.
- Pointer hit testing now supports left/right member panels and requires a substantial move before splitting on empty space.

### 2026-11-08 - Centralize add-on menu and detail contributions

- Definitions can contribute grouped menu choices and an optional Details fragment. The controller validates menu choices against current instances; the native adapter keeps the preset command mapping in one place.


## Added

### 2026-11-07 - Create this folder's documentation

- Added architecture, workflow, changelog, and backlog documents for the add-on host.

## Changed

### 2026-11-08 - Expose Progress actions in the clock menu

- Progress countdown action descriptors now provide Start/Pause and Reset to the clock menu for each enabled instance. Existing host dispatch and reactive session updates remain the source of those labels.

### 2026-11-08 - Give each webview one reactive add-on host

- `host.js` now constructs the controller and one reactive Timer/Progress session store. The clock, Settings, and action descriptors read that same store, removing page-side session copies that left Start/Pause labels stale.
- Moved the shared instance/display model, Progress styles, and Vite fragment helper into `src/addons/`; removed the top-level add-on import shims. Add-on regression tests now live in this folder. Saved settings, native commands, and events are unchanged.

### 2026-11-07 - Route built-in add-ons through a shared host

- Date, Region clock, Timer, and Progress now use registered definitions for display and action availability. Clock clicks, Settings buttons, and the existing Timer Reset menu item use one controller and the original native commands. Native session events remain authoritative across windows. Saved settings need no migration or user action.

### 2026-12-21 - Todo display choices

- Added project sorting and removed manual ordering from the Todo UI; on-top tasks now use saved filter and sort options.
