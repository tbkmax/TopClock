# Frontend add-on host workflows

Todo Settings → registered retention card → native preview → Settings confirmation if existing rows are eligible → native save and cleanup. Todo Recurring → native series list → reversible pause/resume or removal, or future-scoped edit through [todo-store.js](../todo-store.js) and the focused editor. Remove hides the rule, resets every retained task to one-time, and emits the normal `todos-changed` snapshot; cleanup emits the same event when it deletes archives. [Native workflow](../../../src-tauri/src/addons/doc/workflow_diagram.md) owns the database transitions.


## Progress settings and display (2026-12-27)

Name edits save through the Progress editor and remain visible in the Daily time Controls grid. The clock displays the selected range's bar without a name. The Progress countdown wheel edits duration before Start and native Progress actions manage the session.

## Progress Controls value (2026-12-27)

Settings ticker and host Progress session → built-in `progressDisplay` → one selected clock bar and matching Controls percentage beside the registered mode buttons. The Progress view groups these controls, the date arrow, and the icon-led Daily time grid within a common body width. Committing a valid start or end time saves and may reorder its range; an invalid pair remains an unsaved draft until corrected or dismissed. Mode, date, weekday, and countdown actions continue through their existing editor and host methods. The Controls percentage does not write the on-clock Show percentage option.

## Todo prerequisite choices (2026-12-27)

Editor task snapshot and archive → `availableTodoPrerequisites` checks project, current task, and `completed_at_ms` → Depends on checkboxes. Existing edges still feed `connectedTodoRows`, including completed tasks, so the graph can show saved history. See the [Todo editor workflow](../todo-ui/doc/workflow_diagram.md).

## Timer optional display visibility (2026-12-24)

Registered Appearance switches → Settings option edits → native settings save → all clock hosts receive settings → Timer display returns `hidden` until Start and after Reset when Show only after Start is on. If the conditional finished auto-hide switch is also on, the running deadline or saved finish time hides the row after 30 seconds; a matching Snooze or Stop session event restores it until Reset. Pause remains visible. Menu, Settings, and shortcut actions use the same host and native commands while the row is absent.

## Counter Today only (2026-12-23)

Clock render → `displayAddon` → Counter definition. When the shared `counter_today_only` preference is on, the clock supplies the chart-derived signed change; otherwise Counter formats the selected balance. See the [clock workflow](../../clock/doc/workflow_diagram.md) for the history read and midnight refresh.

## Counter workbench composition (2026-12-23)

Selected Counter → registered Settings view becomes Controls workbench → nested registered management view supplies the balance table → chart controller reads native history and host state. The tab is local Settings state. Count up/down/Stop use `settings-button` action dispatch; Reset opens Settings' existing confirmation and then uses its `counter-reset` role.

## Timer inline preset card (2026-12-23)

Timer definition → optional preferences view and countdown-only visibility → build-time `preferences-types` composition → Timer Settings card → existing preset and warning methods → Settings save queue. Progress uses the same preferences slot for its countdown-only card. Timer action and menu dispatch do not pass through the new card slot.

## Todo Tasks query controls (2026-12-20)

Project tab and Search → Settings `queryTodos` for active and archived rows. Sort → per-project Settings choice → the same query. The Todo Tasks page does not pass a due-period filter. Task data and manual order are not changed by these controls.

## Add-on page selection (2026-12-20)

```mermaid
sequenceDiagram
    participant User
    participant Settings as settingsApp
    participant Editor as instance-editor
    User->>Editor: Add instance from catalog
    Editor->>Settings: Set selectedAddonId and addonPageId
    Settings-->>User: Show instance child page
    User->>Editor: Remove instance from overview
    Editor->>Settings: Clear addonPageId if removed
    Editor->>Settings: Save new instance and pair lists
    Settings-->>User: Update sidebar tree
```

The editor still saves add, remove, order, enabled state, and pair changes through the existing Settings controller. The page selection itself is local UI state.

Pointer drag reads scroll offset from the full-width rail and chooses a drop target from the existing cards or clock block. Release outside the centered `.addon-rail-content` width or the visible rail height cancels the drop; release inside both keeps the existing reorder, combine, swap, or split route. See [instance-editor.js](../instance-editor.js).

## Todo sort default (2026-12-20)

Unspecified sort → shared `created` default → newest task first; explicit manual sort → saved per-project position. Search uses the selected sort without changing stored task order. The pure query still accepts a due-period option for callers that supply one.

## Todo UI refinement (2026-12-13)

Settings search string → `parseTodoSearch` terms → `queryTodos` over active or archived tasks → sorted task rows. Search state stays in Settings; native Todo remains the writer.

Timer's Controls fragment sends its icon Start/Pause and Reset actions through the existing `settings-button` host role. The definition supplies the countdown-only inline preset card; other add-ons still use the shared action row. Wheel and typed duration edits use the existing Settings save queue only before Start or after Reset. The same Timer formatter supplies the Settings face and the desktop add-on without a leading zero in the first displayed field. Mode changes use the existing native menu-choice transaction and reset confirmation. The menu and Mouse palette contributions do not change.

The [Todo UI workflow](../todo-ui/doc/workflow_diagram.md) covers the panel and editor WebViews. They continue to consume this folder's event-backed store and native commands; the page files have only moved into their own folder.

Vite first inserts the [Settings Add-ons panel](../../../windows/settings/addons.html) into the Settings entry, then the existing add-on transform replaces its registered view slots. The resulting static markup enters the same Alpine Settings scope.

After an AFK stop, the native collection event updates clock, menu, and Settings through [state.js](../state.js). A timely return under the default preference dismisses the question while the existing running snapshot continues to tick; no frontend action is added.

When Settings selects Counter Controls, its registered workbench asks Rust for that selected balance's runs. `counter-state-changed` replaces the host snapshot, which triggers a fresh chart read after count actions, Reset, and selection changes. The chart's live endpoint and white quote use the same monotonic receipt anchor as the clock display; the endpoint pulses while running. Local midnight supplies the daily change baseline, and cursor movement shows the balance and selected average at one timestamp. Range and zoom are view-local; right-axis dragging sets a manual vertical range until auto-fit or Fit. The selected average term, including Auto, is read from and written to WebView localStorage; the legacy on/off key remains synchronized for older builds.

For a selected Counter, the fragment composer inserts the Controls workbench and the optional Appearance view on their respective tabs. Display format still uses `editAddonOption`; Direction glow still uses `setCounterHaloIntensity`. The workbench's icon actions use the shared host, and Reset opens Settings' existing confirmation. Timer and Progress use inline preset cards; Progress also contributes its bar controls to Appearance.

On `get_counter_state` or `counter-state-changed`, the host stores the collection and derives the selected numeric session. Count actions send the expected selected ID; native rejects a stale target. A management result updates the same store, while a newer broadcast takes precedence over an older response. Settings uses the collection for the keyed Balances table, including selection and naming. The clock formatter and menu keep consuming the selected session. The optional registry management view is composed at build time into a separate inspector card; Todo's Tasks card continues to use its existing store and editor.

The [instance editor](../instance-editor.js) places one clock row between the above and below rows. [Settings](../../../windows/settings.html) renders the current time in that row. The clock block remains one pointer target: its upper or lower half chooses placement, with an inset edge highlight. Settings reuses its existing visibility-aware ticker and the shared clock formatter.

The Settings page inserts the registered rail member view for each derived layout row. Its label is fitted after Alpine binds the localized name; selection, pair toggling, and saving still follow the existing instance-editor workflow. See the [view workflow](../views/doc/workflow_diagram.md).

The hidden Todo panel subscribes to `todos-changed`, renders its sorted snapshot, reports its size, and is shown only after the native panel has both content dimensions and a clock slot anchor. Todo actions still call the same SQLite-backed store. Settings order determines the panel's vertical anchor; no Todo pointer event starts a clock drag.

For a checkbox click, the panel or Settings chooses complete versus uncomplete from `completed_at_ms`, then [todo-store.js](../todo-store.js) applies the committed snapshot unless a newer event arrived. Settings Delete uses the same store path; its open archive is queried again after a mutation.

The Todo definition contributes one Add action to the existing menu and palette host. The adapter opens the focused editor; create, edit, and complete commands then publish a native task snapshot to each webview. The clock filters rows by enabled state and modifier before layout, while Todo's pure display function handles due range and ordering.

## Regression test workflow

```mermaid
sequenceDiagram
    participant Developer
    participant Npm as npm run test:frontend
    participant Node as node --test
    participant Tests as src/addons/tests/*.test.js
    Developer->>Npm: Run frontend tests
    Npm->>Node: Start test discovery
    Node->>Tests: Run shared and per-add-on files
    Tests-->>Node: Assertions and failures
    Node-->>Developer: Combined result
```

The [test folder](../tests/) keeps shared architecture checks separate from built-in behavior checks. Node discovers new `*.test.js` files through the [package script](../../../package.json); tests do not exercise native WebView input or persistence, which remain in the live acceptance backlog.

Localized add-on names continue through the existing model and definitions. Text comes from the [per-language catalogs](../../i18n/locales/doc/architecture.md) through [i18n/index.js](../../i18n/index.js); action routing below is unchanged.

The separate [mouse palette](../../palette/doc/workflow_diagram.md) consumes the same `menuEntries` and `toggleEntries` as the separate clock menu. It fits their current labels to each radial sector, maps the final cursor position to an existing action descriptor, closes its overlay on key release, then dispatches through this folder's host. The palette adds no instance type or native add-on action pathway; the normal controller and native validators still reject stale selections.

The clock menu's Add-on disclosure uses [controller.js](../controller.js) to list every configured member from [layout.js](../layout.js), including disabled members of a pair. Each pair member has its own marked switch, and the palette uses the same entries. A switch sends an explicit target state for one ID through [native-adapter.js](../native-adapter.js) and waits for saved settings. The menu applies the returned snapshot and stays open; a rejected command shows an error without changing the switch. See the [menu sequence diagram](../../doc/workflow_diagram.md#clock-menu-add-on-switches).

## Counter action and display

The adapter sends a fresh action UUID with each Counter command. The native service deduplicates the ID and broadcasts only after commit; the host stores the returned signed snapshot with a local monotonic receipt anchor. Each webview renders between events without a per-second database write.

```mermaid
sequenceDiagram
    participant Menu as Clock menu or Settings
    participant Host as AddonHost
    participant Rust as counter_action
    participant Clock as Clock and preview
    Menu->>Host: Count up, Count down, Stop, or confirmed Reset
    Host->>Rust: Dispatch current enabled Counter action
    Rust-->>Host: Saved CounterSession
    Rust-->>Clock: counter-state-changed
    Clock->>Clock: Format balance; map sign to text and active direction to halo
```

[counter.js](../builtins/counter.js) supplies the three menu actions and pure `H:MM:SS`/`D:HH:MM` formatting selected by `options.format`, with hours as the default for older instances. Its [appearance helper](../builtins/signed-balance-appearance.js) selects blue/red text for a running nonzero balance and lighter shades for a stopped one; it independently reports active count direction and glyph-shadow alpha derived from shared `settings.counter_halo_intensity_percent`. The desktop clock receives this result and resizes its native window when the text grows. The selected Counter inspector edits format through the normal instance option save path; its [Appearance view](../views/counter-appearance.html) edits the app-wide glow field through the same Settings save controller. [layout.js](../layout.js) scales members without moving the appearance onto the pair record. No Counter primary-click role exists. Reset has a Settings-only role and passes confirmation to Rust; an invalid or disabled target is rejected before a native write. The [native workflow](../../../src-tauri/src/addons/doc/workflow_diagram.md) covers shutdown persistence.


Timer and Progress definitions contribute grouped menu entries. The controller asks for named sections, flattens the choices for current-instance revalidation, then the adapter invokes the matching native command. Timer Mode choices remain available in both modes; Timer Set choices exist only in countdown mode. The host updates its reactive Timer session from the command result only if a newer `timer-state-changed` event has not arrived. See the [Timer definition](../builtins/timer.js), [menu](../../menu/menu.js), and [native workflow](../../../src-tauri/src/addons/doc/workflow_diagram.md).

## Region editor selection

The [Region view](../views/region-clock.html) filters indexed city, country, and ID terms from the [Settings picker module](../builtins/region-picker.js) on input. The country terms come from the bundled [IANA map](../builtins/zone-country-codes.js), not saved add-on data. Clicking a result or pressing Enter sends its exact ID to `editAddonOption` in [instance-editor.js](../instance-editor.js), which follows the existing save and preview route. Closing without a choice restores the current display label and makes no settings change. Search state does not enter the host session or serialized add-on options.

## Pair layout and editing

```mermaid
classDiagram
    class AddonInstance {
      id
      kind
      enabled
      placement
      size_percent
    }
    class AddonPair {
      left_id
      right_id
      size_percent
    }
    class LayoutRow {
      id
      placement
      items
      pair
    }
    AddonPair --> AddonInstance : references two IDs
    LayoutRow --> AddonInstance : displays one or two
    LayoutRow --> AddonPair : optional scale
```

[layout.js](../layout.js) derives rows without moving type options or sessions into the pair. [instance-editor.js](../instance-editor.js) updates the flat list and pair metadata together; pointer hit testing uses the Add-ons overview rail’s scroll bounds and member coordinates. Date, Region clock, Timer, and Counter are eligible, while Progress is not. The Rust validator enforces two adjacent eligible members with shared placement, while enabled flags remain independent. The overview keeps member switches and a group control: the group shows on when either member is enabled, and clicking it disables both; when both are off, clicking it enables both. Clicking a member name opens its full-width child page without saving. A lone visible member keeps the pair scale and centers; removing a member removes its pair record.

For the separate menu webview, `menuEntries()` combines enabled action descriptors and optional grouped sections from each compiled definition. Timer supplies Mode and countdown Set choices, while Progress supplies its own preset choices and confirmation metadata. `dispatchMenuChoice()` revalidates the chosen ID, then the native adapter invokes the corresponding Timer or Progress command; Rust atomically saves settings and the affected session. Settings and each clock observe its broadcasts. The registry declares optional preferences and Appearance fragments for the selected inspector and requires one icon path per definition for catalog and rail rendering.

The diagram represents JavaScript objects and their contracts, not inheritance.

```mermaid
classDiagram
    class AddonDefinition {
      kind
      createOptions()
      describe()
      display()
      editor
      actions()
    }
    class AddonController {
      actionsFor()
      menuActions()
      dispatch()
    }
    class AddonHost {
      snapshot
      actionsFor()
      dispatch()
    }
    class AddonState {
      snapshot
      setTimer()
      setProgress()
      start()
      dispatch()
      dispose()
    }
    class NativeAdapter {
      getTimer()
      getProgress()
      action()
      onTimer()
      onProgress()
    }
    AddonHost --> AddonController : owns
    AddonHost --> AddonState : owns
    AddonController --> AddonDefinition : looks up
    AddonController --> AddonState : reads shared snapshot
    AddonState --> NativeAdapter : commands and events
```

[registry.js](../registry.js) supplies definitions. [host.js](../host.js) constructs one Alpine-reactive [state.js](../state.js) snapshot and passes that same object to [controller.js](../controller.js) and the page. The [native adapter](../native-adapter.js) bridges to Rust. Each webview has its own host; Rust owns durable state shared across windows.

```mermaid
sequenceDiagram
    participant UI as Clock or Settings
    participant Host as AddonHost and controller
    participant State as AddonState
    participant Rust as Existing Tauri commands
    UI->>Host: instance ID, action ID, role
    Host->>Host: Check current instance and descriptor
    opt Settings button
        Host->>UI: Flush pending settings save
    end
    Host->>Host: Recheck current instance and descriptor
    Host->>State: Dispatch typed action
    State->>Rust: timer_action or progress_timer_action
    Rust-->>State: Saved session event and command result
    State->>UI: Update shared reactive snapshot
```

An unavailable action fails before native dispatch; Rust checks it again. Session events can arrive before command responses, so [state.js](../state.js) keeps the newer event snapshot. The controller and Alpine templates read the same stable reactive object, so an action label tracks its instance without a separate page copy. Subscription cleanup occurs on Alpine destruction. Settings drafts and display animation histories stay with their respective pages.

## Todo List improvement flow (2026-12-13)

Native `get_todo_snapshot` and `todos-changed` → `todo-store.js` → pure Todo query and graph helpers → bundled views. The store sends project, tag, transfer, reordering, and task commands back to Rust.

## Todo display flow (2026-12-21)

On-top Todo project and sort options -> shared query -> panel rows. The hidden horizon option affects native recurrence generation only. The separate Tasks project and sort choices -> shared query -> active and archive rows.
