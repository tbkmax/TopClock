# Bundled view composition

Todo tab selection → shared management fragment shows Tasks or Recurring. A Recurring icon calls Settings' series handler; Pause becomes Resume after a successful pause, and Delete remains available on previously stopped rows. Delete confirms before removing the series rule and resetting its existing tasks to one-time. Edit opens the existing focused editor with future scope. Todo Settings → registered retention fragment → preview and optional confirmation in the Settings root → native save. The views bind text and actions only; [Settings](../../../settings/doc/workflow_diagram.md) and [native Todo](../../../../src-tauri/src/addons/doc/workflow_diagram.md) own behavior.


## Progress names and controls (2026-12-27)

Rename commits through `renameProgressRange`, preserving optional saved names and a localized fallback in Controls. The Progress duration wheel calls Progress editor methods and native Progress actions; it never dispatches Timer controls. The clock bar remains name-free.

## Progress Controls selection (2026-12-27)

Icon-led mode button → `setProgressMode` → existing Settings save. The [built-in display](../../builtins/doc/workflow_diagram.md) computes one live percentage and matching clock bar from the ticker and session; the mode surface keeps the value to the right of the buttons. The calendar fields and arrow express start-to-end direction without changing date validation. Daily time's Add action, named range row, weekday buttons, and auto-hide switch retain their edit methods. A committed start or end time calls `updateProgressRangeTimes` immediately, keeps the editor open at the range's new sorted index, and keeps an invalid pair as an unsaved draft until corrected or dismissed. The right-aligned trash icon calls `removeProgressRange`; Save and Cancel buttons are absent. Progress's own wheel, ring, and Start/Pause and Reset actions appear for countdown. The Controls percentage is independent of the Appearance switch that shows a percentage on the clock bar.

## Timer Appearance visibility switch (2026-12-24)

Timer Settings → Appearance card → registered `timer-appearance.html` visibility switch → `editAddonOption(addon, 'show_after_start', boolean)` → ordinary Settings save. When on, a second row edits `hide_finished_after_30_seconds` through that same path. The clock receives both options and filters the Timer definition's `hidden` result before row layout; the Settings Controls face remains visible for Start and Reset.

## Appearance row composition (2026-12-23)

Shared Modifier only and Text size rows → registered add-on rows. Counter contributes Display format, on-top Today only, and Direction glow. The Today only switch saves `settings.counter_today_only` through Settings, then the clock settings event updates the on-top display. The chart and balance table keep their data.

## Counter workbench composition (2026-12-23)

Counter Controls → registered `settingsViewKey` inserts `counter-workbench.html` → its allowlisted management slot inserts `counter-management.html` beside the chart → existing Counter state and chart controller update the quote, plot, and table. Icon Count up/down/Stop dispatch through the add-on host; the smaller red Reset opens Settings' existing confirmation. Settings tab hides the workbench and shows Behavior and Appearance; returning to Controls resizes the mounted chart.

## Timer preferences in the Settings tab (2026-12-23)

Timer countdown selection → optional preferences slot inserts `timer-preferences.html` into the Settings card → preset add/remove and warning switches call their existing Settings methods. Stopwatch selection removes the card; Progress uses `progress-preferences.html` in the same countdown-only card slot.

## Todo task delete trigger (2026-12-23)

Active or archive row Delete → `beginTodoDelete(task, event)` in Settings → Settings-root warning → existing Todo store command after confirmation. The row passes its button as the focus-return target on cancellation; [Settings workflow](../../../settings/doc/workflow_diagram.md#todo-task-deletion-2026-12-23) owns the overlay and scope choice.

Todo slider input → `editAddonOption(addon, 'background_transparency_percent', value)` → existing Settings save → Todo panel receives settings → `clock-todo.html` updates `--glass-surface-alpha`. The HTML fragments own only controls and bindings; validation belongs to the built-in definition and Rust registry.

## Todo toolbar interaction (2026-12-20)

Project tab → existing project selection; + Project → project editor. Search input → global query and tag suggestions. Sort dropdown → existing per-project sort. Add → focused Todo editor. The view composes these controls without changing their native task mutation handlers.

## Todo task page presentation (2026-12-20)

Todo Tasks reads the existing store and filters, then renders a wrapped title first. All and global search show each task's project, while a named project omits that repeated chip when browsing; undated tasks omit the empty due label. Add, edit, complete, transfer, delete, archive, project, and tag actions keep their prior handlers. The Settings page chooses Tasks or On-top display before showing the registered Todo fragments.

Settings add-on select → shared floating options → native `change` → the fragment's existing Settings method or local chart state. The dropdown owns presentation and focus only.

The Add-on range fragments send the same input values to Settings methods as before. Their shared [visual interaction](../../../settings/doc/workflow_diagram.md#numeric-slider-interaction) reveals a value over the track while dragging or using keyboard focus, then hides it; the bubble does not write settings.

## Todo display setting (2026-12-25)

Saved on-top project ID → project options arrive from the Todo store → shared dropdown restores the matching native selection without saving → user changes Show tasks from → existing Settings option save → on-top panel filters tasks. The Tasks tab retains its own independent project filter. The saved recurrence horizon is not a panel display limit and has no visible control here.

Todo task row → project name and color from the current snapshot → visible chip before due metadata, independent of selected tab and dialog state.

## Project and tag dialog flow (2026-12-13)

Select project → browse its tasks; select it again → edit name/color or start confirmed deletion. Tags button → search, create, rename, delete, or search tasks by tag in the Settings-root dialog.

## Compact Todo control flow (2026-12-13)

Project + → Settings-root creation dialog. Filter/sort trigger → floating options → existing Todo filter/sort state. Task + → focused Todo editor.

## Todo UI refinement (2026-12-13)

Settings Todo view → global search and `#tag` suggestions → matching task rows. Transfer icon → the Settings-root dialog → destination and connected-task choice. Clock Todo view → sized title → wrap when it reaches the readable floor.

Vite inserts `timer.html` in the existing Settings type slot. The view calls Timer editor methods for a horizontal mode swipe or icon selection and for wheel buttons, arrow keys, mouse-wheel input, vertical drag, and direct center-value entry. A click or Enter/Space focuses the input; Enter or blur validates and saves one duration part, and Escape restores the displayed value. It shows wheels only when the shared Timer session has never started or was reset; otherwise its live face reads the native snapshot through Settings. Icon actions use `runAddonAction`. The Timer preferences card is visible only in countdown mode and edits presets and warning preferences with accessible switches.

The Counter Behavior fragment binds AFK fields from `settings`, saves through `save()`, and hides timing and response controls while AFK stop is off. Its switches bind the enabled flag and Continue on return choice. The final visible setting row omits its bottom divider. Reset to defaults remains available when AFK stop is off and calls the Settings reset method to restore all four AFK fields through the same save route. The fragment has no small explanatory copy; [the feature guide](../../../../doc/feature/COUNTER_AFK.md) covers the resulting behavior. Vite uses the optional Behavior inspector slot. Counter Appearance keeps format and glow only.

Settings composes Counter's `settings-types` workbench on Controls. The view instantiates the local Alpine chart controller and observes Counter collection changes; switching add-ons destroys it. Range buttons, the single average selector, Fit, and right-axis pointer gestures call chart controller methods. Auto retains the former adaptive window; fixed options show their day counts. The chosen term is stored in WebView localStorage; unavailable fixed terms stay disabled until enough history exists. The right axis and running marker are positioned from Chart.js layout. Pointer movement on the canvas positions a readout with time, balance, and the selected average; the quote above the split area updates during a running session. Loading text appears only while the separate read-only chart query is pending. Native state still arrives through the existing host.

The Counter + button keeps `manageCounter('add')`; its translated action name remains available to assistive technology and on hover. The row × still calls `deleteCounter(profile)`, which asks for confirmation before the native delete; Default's × is disabled. Clicking a name or its adjacent pencil opens the existing inline editor, preserving focus and Save/Cancel behavior.

The Counter management fragment renders Add above the table without the former helper sentence. Selecting, renaming, and switching balances still use the same controls and native management route.

In Counter's Appearance card on Settings, Display format saves through the existing instance option route and Direction glow uses the existing app-wide Settings save method. The Controls workbench's icon buttons dispatch Count up, Count down, and Stop through the host, while Reset opens its existing confirmation. Removing Counter Details and the old hint does not affect those actions.

The Counter management fragment shows the collection in a keyed table. Select, Add, explicit Save name, and confirmed Delete invoke `counter_manage` through Settings; a native event refreshes the collection. Clicking a name opens its inline draft; Cancel or Escape discards it, and other balance actions wait until the editor closes. The selected running value uses the host's monotonic receipt anchor, while other rows show saved balances. The shared format control appears in Counter Appearance and saves through the ordinary settings route. Reset remains a separate confirmation for the selected balance.

The table allocates fixed columns inside its card. The Settings text fitter remeasures labels when a translation, value, or cell width changes; it shrinks to a 10px floor and then leaves full text in the DOM and tooltip if the visible label must clip. The editable input does not shrink or truncate its saved value.

For an add-on with `managementViewKey`, Settings inserts its registered local management fragment in a shared content card. Counter renders Balances and Todo renders Tasks; the latter calls the existing Todo store and focused editor for add, edit, complete, undo, delete, and archive. Other add-ons have no content card. The build-time composer rejects unknown fragment slots.

Alpine inserts each rail member fragment and binds its localized name as text. The Settings fit-text directive measures that span after insertion and on later translation or rail-width changes. Clicking the surrounding button still selects the same add-on ID.

Vite also inserts `clock-todo.html` into the dedicated panel page. Alpine renders the task snapshot while the native panel is hidden; a size report and clock slot anchor precede the show event. The reveal transition affects paint only, so it cannot change clock geometry.

The build-time fragment composer selects Todo's clock and Settings views from the fixed registry. At runtime Alpine receives text-bound task snapshots; each checkbox dispatches complete or undo, while detail/edit controls open the focused editor. The Settings archive disclosure queries completed occurrences and can close without changing task state. Delete acts on the selected occurrence after confirmation. Other add-on fragments remain conditionally rendered.

The build still inserts allowlisted fragments before runtime. On insertion, [i18n/index.js](../../../i18n/index.js) observes new elements and translates their explicit static keys; Alpine updates reactive labels separately. The view selection flow below is unchanged.

Counter follows the existing static fragment flow below. [counter-appearance.html](../counter-appearance.html) offers `H:MM:SS` or `D:HH:MM` as a saved instance option and places Direction glow in the bottom Appearance card; both use their existing Settings save paths. Settings keeps Reset in a separate confirmation modal and only its confirmed button dispatches the reset action. [clock-row.html](../clock-row.html) shows the semantic text color, accessible signed state, and motion glow returned by the definition. The existing clock container measurement resizes the native window when either format gains digits. Either position in a pair keeps the chosen intensity while the neighboring add-on stays uncolored. The menu uses the three action descriptors and has no Reset entry.

The production build loads the shared glow CSS before the clock page's base CSS. The Counter motion selectors include each clock row's class, so the later `.addon-line` text shadow does not cover the colored glow.

The Counter classes also set blur-distance variables to 4px and 8px. The common shadow rule uses those values in the desktop clock, while its 10px and 20px fallbacks retain the Ctrl-held clock treatment.


The Timer Controls fragment calls `timerChange('mode', value)` even while the session runs; Settings asks for confirmation when needed and sends the choice through the host. The allowlisted Timer preferences card changes only the Timer preset list and both Timer warning preferences through the ordinary Settings save controller. The menu disclosures are rendered in [menu.html](../../../../windows/menu.html) from each compiled add-on's sections, with one expanded section at a time.

The [Region editor fragment](../region-clock.html) mounts only when its parent `addon` is a Region clock. It creates one local `regionZonePicker`, receives shared country/city/ID records from Settings, and displays city/country labels plus exact IDs. Focus opens the list, typing filters it, and a pointer or Enter commits a selected ID through the parent Settings method. Escape, Tab, or blur closes the list and restores the selected label. A Settings language change updates the records; search state is never serialized.

The [rail member fragment](../settings-row.html) has one root for each configured instance, including pair members. Clicking its icon-and-name button opens that instance’s full-width Settings child page; Remove calls the existing deletion path and clears its pair metadata. A grip still reorders, swaps, combines, or splits through [instance-editor.js](../../instance-editor.js). Pair and member switches, shared scale, and Split remain in the Add-ons overview rail. Navigation state is local and is not saved.

Selecting Progress opens its existing controls on the Controls tab. Switching to Settings shows `progress-preferences.html` only in countdown mode and `progress-appearance.html` in every mode. The preset list, warning, and bar controls use their existing Settings save methods; neither view invokes a native action or opens an add-on Details dialog.

These are static HTML fragments and a build process, so a class diagram would imply runtime objects that do not exist. The sequence below shows the actual ownership boundary.

```mermaid
sequenceDiagram
    participant Vite as Vite transformIndexHtml
    participant Registry as addon registry
    participant Files as Local view files
    participant Page as index.html or settings.html
    participant Alpine as Alpine startup
    Vite->>Registry: Read registered view keys
    Vite->>Files: Resolve allowlisted row and type fragments
    alt Missing or unknown slot
        Vite-->>Vite: Fail composition
    else All fragments present
        Vite->>Page: Insert static markup
        Page->>Alpine: Initialize composed templates
    end
```

The [add-on build helper](../../build-fragments.js) performs the lookup. [clock-row.html](../clock-row.html) renders the common display shape from the type modules. [settings-row.html](../settings-row.html) renders selectable rail members, while registered Settings type fragments render in the selected inspector. Runtime data never becomes markup during this flow.

## Todo List improvement flow (2026-12-13)

Settings project and task controls → `settings-todo.js` → `todo-store.js` → native commands. Clock rows use the same snapshot but show only compact markers until a task is opened.

## Todo display flow (2026-12-21)

Tasks Sort selects newest, due, priority, or project; project tabs hide their redundant label and empty metadata line. On-top selects save add-on options.

## Todo display correction flow (2026-12-21)

Project tab -> task title -> optional metadata -> Details, all within the same column; the on-top controls save project and sort.

## Todo description flow (2026-12-21)

Open Details on a task -> show its description with line breaks, then timestamps, priority, and tags.

## Compact Details flow (2026-12-21)

Open Details -> optional description -> Created and priority on one wrapping line -> optional completed time and tags.
