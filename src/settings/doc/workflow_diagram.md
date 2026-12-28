# Settings workflows

Todo Settings retention choice → native preview → if expired rows exist, Settings-root confirmation with Cancel, Escape, and backdrop paths → confirmed native save and cleanup → archive refresh. Recurring tab → native series list → pause/resume/remove or future-scoped editor. Remove confirms, hides and deactivates the rule, converts all its occurrences into independent one-time tasks, and publishes a refreshed task snapshot. A resume uses native generation and its existing >20 missed-task Keep/Skip review. Previously stopped rules retain a Delete control. The child-page choice and dialog state are transient; `todo.db` stores retention and series state. See [native workflow](../../../src-tauri/src/addons/doc/workflow_diagram.md).


## Progress names and controls (2026-12-27)

Committing a Daily time name saves it with the range; an unnamed range displays a localized numbered fallback in Controls. Progress wheel edits update seconds on the selected instance before Start, while Start/Pause/Reset use the existing Progress action route.

## Progress Controls and Settings (2026-12-27)

Select Progress → Controls opens with the icon-led mode surface and one percentage beside its buttons → the aligned date, weekday-range, or countdown section. The existing Settings ticker refreshes the percentage through `progressDisplay`, selecting the same one daily range as the clock bar; an unscheduled day and an unstarted countdown show 0%. The date arrow and new icons are visual only. A Daily time field change invokes `updateProgressRangeTimes` and saves a valid range immediately, retaining the editor even if sorting changes its index; an invalid pair remains an unsaved draft until corrected or dismissed. The trash icon removes a range when more than one exists. Date, Add range, weekday, auto-hide, and countdown actions keep their save handlers. Choose Settings → Countdown presets appears only for countdown mode, followed by Appearance in every mode. Bar length, thickness, and the on-clock Show percentage option save through existing setters. Returning to Controls does not reset the native countdown session; tab choice is transient.

## Timer visibility preference (2026-12-24)

Timer Settings → Appearance switch → instance option edit → existing preview and debounced native save → clock settings event → all clock displays recalculate Timer visibility. A failed save follows the existing settings readback and rollback route; it does not modify the Timer session.

## Add-on Appearance (2026-12-23)

Any add-on Settings tab → shared Appearance rows → registered add-on rows → existing save handlers. Counter's Today only switch saves `counter_today_only` through the normal queue; `clock-settings-changed` makes the clock display the chart-derived signed day change. Turning it off restores the all-time display. See the [Appearance design guide](../../../doc/design/ADDON_APPEARANCE.md) for row placement.

## Counter Controls and Settings tabs (2026-12-23)

Open Counter → Controls shows the live quote, icon actions, Chart, and Counting balances → select Settings for Behavior and Appearance cards → return to Controls and resize the existing chart. Count up/down/Stop use the current add-on host action route. The separated red Reset icon opens the existing named-balance warning; Confirm sends `counter_action(reset, confirmedReset, expectedSelectedId)` and Cancel sends nothing. Balance Add, Select, Rename, and Delete use the existing `counter_manage` route. The tab choice remains local to Settings.

## Timer Countdown presets card (2026-12-23)

Select Timer Settings in countdown mode → registered Countdown presets card → edit preset list or warning switches → existing Settings save queue. Switching to Stopwatch removes that card while Appearance remains; switching back restores the saved presets and warnings. Preset choices still feed the clock menu and Mouse palette. Progress uses the same countdown-only card pattern. Fold/Expand uses the existing per-instance inspector state without changing native settings.

## Timer and Todo child-page tabs (2026-12-23)

Open Timer or Todo List child page → `addonPageSection` resets to `main` → Timer Controls or Todo Tasks appears. Select Settings → Countdown presets and Appearance appear for Timer in countdown mode, or Appearance alone in stopwatch mode; Todo shows its On-top Display and Appearance cards. Switching back keeps the mounted Timer session and Todo task state. Timer actions still dispatch through the add-on host; Todo controls still use their existing store and settings save paths. The tab choice is local to Settings and does not persist.

## Todo task deletion (2026-12-23)

Task row Delete in the active list or archive → `beginTodoDelete` records the task and trigger → Settings-root overlay opens with Cancel focused → Cancel, Escape, or backdrop closes and restores the trigger → Confirm sends the selected scope through the existing Todo store → the dialog closes and a neighboring row receives focus when available, otherwise Todo search. A failed store call keeps the dialog open and shows the existing Settings error. The overlay stays inside the Settings viewport while the task list and inspector scroll.

Clock background switch or percentage → Settings draft and `save()` → clock preview → native `update_settings` validation and persistence → `clock-settings-changed` to every clock. Todo On-top Display percentage → `editAddonOption` → the same save path → Todo panel reads its instance option. Failed saves use the existing Settings readback and rollback flow.

## Todo search and task spacing (2026-12-20)

Project tabs and the labeled + Project action remain above the combined Search/Sort/Add row. Search keeps its query and tag-suggestion path; Sort keeps its per-project choice and Add opens the focused editor. The dated-task controls are absent. Tasks use the same complete, edit, transfer, delete, archive, and tag actions with larger spacing, while the sidebar scrolls vertically without horizontal overflow.

## Add-ons overview and child pages (2026-12-20)

```mermaid
sequenceDiagram
    participant User
    participant Settings as settingsApp
    participant Editor as instance-editor
    User->>Settings: Open Add-ons overview
    User->>Settings: Open Add catalog
    User->>Editor: Add instance
    Editor-->>Settings: New instance ID
    Settings-->>User: Show icon child and inspector
    User->>Settings: Select Todo Tasks, Recurring, or Settings; or Timer Controls or Settings
    User->>Settings: Return to Add-ons overview
    User->>Editor: Remove instance
    Editor-->>Settings: Updated instance list
    Settings-->>User: Remove sidebar child
```

The overview retains rail ordering, pairing, switches, removal, and the Add catalog. Its centered content scrolls in the full-width rail, placing the scrollbar at the Settings edge; “+ Add” opens the same catalog from the overview heading. `openAddonPage(id)` selects an installed ID and opens its existing inspector. Removing an instance clears its child page if open. Todo Tasks uses the existing store and focused editor; Recurring reads native series and Todo Settings retains On-top Display and Appearance alongside the new retention card. Timer Controls keeps its existing actions and session display; Timer Settings keeps the countdown-only preset card and Appearance. Other add-ons keep their registered inspector cards without new sections.

Native select → shared dropdown trigger and floating choice panel → native `change` → existing Settings handler or model → serialized save when that setting requires one. Region search follows its existing specialized picker flow.

## Numeric slider interaction

```mermaid
sequenceDiagram
    participant User
    participant Range as Native range input
    participant Settings as settingsApp
    participant Store as Existing save queue
    User->>Range: Drag or keyboard step
    Range->>Settings: input event
    Settings->>Settings: Update numeric setting and bubble position
    Settings->>Store: Existing save call
```

The [shared range control](../range-control.css) paints the fill on a rounded native track and reveals its value over the track only during an active drag or keyboard focus. [Motion handling](../range-control.js) changes only the bubble tilt, not the numeric value. Pointer release or focus change hides it; saving and rollback use the existing Settings flow below.

## Todo default and delete choice (2026-12-20)

Select All or a project → saved sort if present, otherwise newest-created → active and archived queries. Open project deletion → shared styled native checkbox → existing completed-task deletion choice.

## Todo Tasks spacing (2026-12-20)

Todo Tasks child page → project navigation → Search/Sort/Add group → page-scrolling result rows → archive and tag actions. Search, sort, and Todo store calls retain their existing paths.

## Todo inspector spacing (2026-12-20)

Todo management and options fragments → 4px-based section and control spacing → Tasks and Settings tabs using the existing Settings save flow. The On-top Display card stays inside Settings.

## Todo display card (2026-12-13)

Open Todo Settings → choose the on-top project, sort, or background percentage → existing `editAddonOption` save path. Opening Tasks still uses its independent project filter.

## Todo management dialog flow (2026-12-13)

Named project first click → select; second click → edit popup → save or confirm deletion. Tags button → global or project-scoped catalog → search, create, rename, delete, or apply `#tag` to task search. All manual reorder → reorder only the task's project group.

## Todo project creation flow (2026-12-13)

Project + → modal name/color fields → existing Todo store project create → select new project → restore focus. All Todo selects keep their existing Alpine state through the shared floating menu.

## Todo UI refinement (2026-12-13)

Enter a search term or `#tag` → open/refresh archive → query all projects → render active and archived matches. Open transfer → focus destination → choose project and connected-task option → move through Todo store → restore focus. Tab cycles within the dialog.

Timer Controls uses the existing selected add-on, host snapshot, save queue, and mode reset confirmation. Its flat main page keeps the registered fragment, which sends icon actions through `runAddonAction`. Before Start and after Reset, clicking a wheel center opens a transient text draft; Enter or blur commits a valid value through `timerChange`, and Escape discards it. During a run, Pause, and completion, the live face replaces the wheel. The visible-window ticker updates its SVG progress ring, while hidden Settings does not run a separate Timer interval. The reset dialog's “Don't show again” switch and both Settings preset card switches save through the existing preferences.

## Add-on inspector folding

```mermaid
sequenceDiagram
    participant User
    participant Card as Add-ons inspector card
    participant App as settingsApp
    participant Store as Settings localStorage
    User->>Card: Activate section heading
    Card->>App: toggleInspectorSection(instance ID, section key)
    App->>Store: Write folded keys for each instance
    App-->>Card: Update expanded, hidden, and inert state
    Card-->>User: Slide body open or closed
```

[settings-inspector.js](../settings-inspector.js) restores only known section keys, so a new instance starts with every section open. The state belongs to the Settings WebView; folding never calls `update_settings` or changes a native add-on. [addons.html](../../../windows/settings/addons.html) keeps folded bodies mounted, and [settings-workspace.css](../settings-workspace.css) removes motion under reduced-motion preference. After native settings load or a committed settings event, Settings discards state for removed instance IDs. A failed localStorage write leaves the current Settings session usable.

The heading's icon-only Expand all and Fold all buttons call `setAllInspectorSections` with the visible section keys for the selected add-on. [settings-inspector.js](../settings-inspector.js) applies that choice in one state update and one localStorage write; sections of other instances keep their remembered state. Individual headings still toggle independently afterward.

Vite inserts the five [Settings panel fragments](../../../windows/settings/README.md) into one entry before add-on view composition. At runtime, tab selection shows a panel inside the same Alpine component; it does not navigate to another WebView or fetch markup.

Counter AFK edits in the separate Behavior card, including the 1–60-minute grace duration and Continue on return switch, use the queued Settings save and readback route. Reset to defaults sets the AFK switch on, idle threshold to 60 minutes, grace duration to five minutes, and Continue on return on, then queues the same save. It remains available while AFK is off. The card keeps only control labels. Native settings, notice, and Counter collection events refresh the page; it does not track input. The inbox interpolates the current saved duration and return choice for an active question.

When Alpine constructs Settings, it spreads notification methods without reading inbox state. Its attention-count getter is created with the component itself, after `notifications` is defined. Native list reads still start in `initNotifications`, after the ordinary settings load; a failed list read reports an error without preventing the Clock tab from rendering.

The Todo helper is composed after the base Settings object is created. `composeSettingsMethods` copies methods and getter descriptors without invoking them; Alpine later reads the getters against the initialized component. This prevents an early `todoSort` read from throwing before `x-cloak` is removed.

The Notifications page lists records by delivery time without read-state groups. The bell badge is shown only outside that page for unread or required but unacknowledged records. Acknowledge marks a record acknowledged and read, and closes a matching active popup. Delete removes a non-Timer record alone; deleting a Timer record also cancels all unacknowledged Timer snoozes, then closes any popup whose row was removed. Clear all asks for confirmation, then invokes one native command that removes all records and pending snoozes, closes any active popup, and refreshes the inbox. The inbox has no separate Mark read action, pending symbol, or pulse animation.


Selecting Counter creates its Controls workbench with Chart beside Counting balances. The chart requests selected-balance history, offers only 1D for fewer than two days of recorded runs, progressively exposes longer ranges, and fits the selected x window and y values. Chart drag and wheel gestures navigate the timestamp scale; dragging the right scale changes vertical zoom until double-click or Fit restores auto-fit. Fit also restores the selected time range. The one-choice average selector is restored from WebView localStorage; Auto uses the former adaptive window and fixed 10/50/200-day periods become available as history grows. Their values use history before the displayed range. The quote shows current signed balance in white, and today's change and percentage in green or red based on the balance at local midnight; a zero baseline with nonzero change has no percentage. Cursor movement draws a vertical line and shows time, balance, and selected average. Counter state events refresh history, while a running session updates its last plotted point and quote once per second. A confirmed Reset or balance selection uses the existing native paths and causes a fresh read. Leaving Counter destroys the canvas and timer.

Changing Mouse palette key saves Ctrl, Alt, or Shift. The former None choice is absent; an older empty value displays a disabled “Choose a key” placeholder and must be replaced before enabling. If `palette_enabled` is false, the Shortcuts row shows a translated off-state hint; the user enables the feature through General's existing switch. The titlebar's presentation comes from [the shared stylesheet](../../ui/window-titlebar.css), while Settings still handles its window actions.

Replay tutorial in General calls `saveController.flush()` and then `open_tutorial` only after that flush succeeds. The guide reads committed settings and follows subsequent `clock-settings-changed` events; it never advances on Settings' local draft preview. See [tutorial workflow](../../tutorial/doc/workflow_diagram.md).

Changing Immediate, Brief hold, or Near clock updates `settings.shortcuts.interaction_activation_mode`, previews the draft, and uses the existing serialized `update_settings` save. The selector stays visible when Ctrl, Alt, or Shift is selected; its label and choices stand alone without explanatory text. The saved mode applies to whichever modifier is chosen. Failed saves follow the normal native readback and rollback. The editor-focus and proximity rules are handled by [native input](../../../src-tauri/src/input/doc/workflow_diagram.md), not by Settings key handlers.

Counter's icon-only + button and row × use the existing add and confirmed delete paths. The + retains the translated action name for accessibility and hover. The × shares hover and focus styling with the Add-ons rail, while a disabled Default × stays subdued. Clicking the name or nearby pencil still starts inline editing.

The Counting balances side of Controls presents its heading and Add above the table without a helper paragraph. Add, Select, and inline name editing follow their existing native and focus paths.

The Counter Controls workbench presents Count up, Count down, and Stop as accessible icon buttons using the shared host dispatcher. Its smaller separated red Reset icon opens the selected-balance confirmation. Display format stays in Appearance with Direction glow on the Settings tab. Format still saves through the instance option route, and glow still uses the app-wide Settings save method.

In the Counting balances table, selecting or adding a row stops the running one through native `counter_manage`, then updates the clock through `counter-state-changed`. Clicking a name opens an inline draft; Save or Enter sends a rename, while Cancel or Escape discards it. Other balance actions wait until that editor closes. Delete asks for confirmation and cannot target Default. Reset remains on Controls: its confirmation names the selected balance and supplies its captured ID to `counter_action`; a changed selection rejects the request. Failed settings-save recovery reads the full Counter collection before restoring the visible settings draft. The selected running row ticks from the host's monotonic session anchor; the table shows an explicit sign while the clock keeps its numeric display treatment.

The inspector checks the selected definition for an optional management view. Counter includes its balance fragment inside the Controls workbench; Todo puts its management fragment on Tasks. Appearance remains a Settings card for both. Counter's balance actions use the existing host; Todo uses its existing store and editor. Other add-ons retain their registered card layout.

The Counter table uses fixed percentage columns without horizontal scrolling. Header, name, balance, status, and action labels use the existing measured text fitter when their cell narrows; full values remain in tooltips or accessible labels. The inline name input keeps its normal size and accepts the full saved name. No table width or font size is persisted.

The sidebar tab labels use the same fitting directive as Add-ons names. Static translation updates each label span and tab title through [i18n](../../i18n/doc/workflow_diagram.md); the label mutation triggers width measurement. Native Settings resizing at 64:35 also refits the labels and lets the existing page panels scroll. [Windows geometry](../../../src-tauri/src/windows/doc/workflow_diagram.md) owns the ratio. Keyboard tab navigation still uses the same button and panel IDs.

The rail label fitter observes each label's text and parent width. A language change updates Alpine's text binding, which triggers remeasurement; a resized rail or font load does the same. It restores the preferred font size when the full name fits and otherwise decreases size to its floor, leaving the full name in the button or heading tooltip. Moving Split into the Shared size row changes neither the pair toggle nor split commands.

The category and nested action blocks keep the existing shortcut dispatch. Interaction selects still call `setInteractionModifier` and `setPaletteKey`; each visible System shortcut action still calls the same enable, record, clear, and conflict methods. [settings-shortcuts.js](../settings-shortcuts.js) filters action metadata by saved add-on kind before the shared row template renders. Adding Timer reveals both Timer rows; switching it off keeps the rows visible with disabled controls, and removing it removes the rows. The two action groups remain inside one category card, with the same gap between neighboring action blocks when both are present. One grid row aligns the name, middle binding or selector, and right-side System controls. Clock rows retain their save and native-command paths.

In Add-ons, clicking a rail name or its sidebar child opens that instance’s existing registered inspector. The rail’s Add button opens the existing catalog in the same main area; adding selects the new child page. Removing an instance clears its pair metadata and sidebar child. The rail still supports reorder, combine, swap, split, switches, and the live clock boundary through the existing handlers. Todo Tasks reads the Todo store while Todo Settings keeps its On-top Display and Appearance cards. Timer Controls keeps the native session actions while Timer Settings shows Countdown presets for countdown and Appearance in both modes. These navigation choices are local UI state; native settings own order, enabled flags, pairs, and options.

Changing the on-top project, sort, background percentage, or modifier-only switch follows the normal `update_settings` preview/save path. Adding or editing a task opens the focused Todo editor. A checkbox calls `complete_todo` or `uncomplete_todo` according to its row state; Delete confirms and calls `delete_todo` for one occurrence. The open archive refreshes after task mutations and at minute changes. Completed rows leave the active list after the three-minute cutoff.

## Clock visibility controls

The transparency slider and two schedule switches edit the Settings draft, broadcast `clock-settings-preview`, and enter the existing debounced `update_settings` queue. Rust validates and saves the three fields, then emits `clock-settings-changed`; each desktop clock reevaluates opacity on its next tick. The Clock tab has no separate preview card. Save failure follows the rollback flow below.

The Settings component composes separate save, event, recovery, and Todo ticker helpers. The diagram describes module relationships; these names are JavaScript functions and Alpine state, not ES classes.

```mermaid
classDiagram
    class settingsApp {
        +init()
        +save()
        +destroy()
    }
    class createSettingsPersistence {
        +schedule(settings)
        +flush()
    }
    class subscribeSettingsEvents {
        +dispose()
    }
    class readAddonSessions {
        +read(invoke, fallback)
    }
    class createSettingsTicker {
        +refresh()
    }
    class createTickerMethods {
        +updateSettingsTime()
    }
    settingsApp --> createSettingsPersistence
    settingsApp --> subscribeSettingsEvents
    settingsApp --> readAddonSessions
    settingsApp --> createSettingsTicker
    settingsApp --> createTickerMethods
```

[settings.js](../settings.js) supplies callbacks to [settings-events.js](../settings-events.js), so event names and registration stay together while page state remains in Alpine. It also supplies native readback to [settings-persistence.js](../settings-persistence.js); [settings-recovery.js](../settings-recovery.js) reads add-on sessions only after a failed write. [settings-ticker.js](../settings-ticker.js) updates Todo completion age and refreshes an open archive at minute changes while Settings is visible.

```mermaid
sequenceDiagram
    participant UI as settingsApp
    participant Save as settings-persistence.js
    participant Rust as Tauri commands
    participant Clock as clock webviews
    UI->>Save: schedule(draft)
    Save->>Clock: clock-settings-preview(draft)
    Save->>Rust: update_settings(draft)
    alt Save succeeds
        Rust-->>UI: saved settings
    else Latest save fails
        Save->>Rust: get_settings
        alt Native settings differ from draft
            UI->>Rust: get_timer_state / get_progress_timer_states / get_counter_state
            UI->>UI: Restore native settings and available sessions
            Save->>Clock: clock-settings-preview(restored)
        end
    end
```

The save queue and revision check prevent an older failed write from replacing a newer draft. Native settings and sessions are durable; local preview and registration state are not. A Settings close flushes pending writes before hiding the window. See the [parent workflow](../../doc/workflow_diagram.md) for clock and tray interactions.

In the Add-ons rail, a member switch saves its own enabled flag through this sequence. The Combined control shows on when either member is enabled; clicking it sets both flags off, and clicking it again sets both on. The desktop clock filters disabled members, then [layout.js](../../addons/layout.js) keeps the pair scale on the lone visible member. The group control has no separate saved field or previous-mix memory.

Counter Reset uses a separate modal: Cancel closes it without a command; Confirm sends `counter_action(reset, confirmedReset, expectedSelectedId)` through the add-on host. Its localized warning names the selected balance whose history will be deleted. Rust remains authoritative for the transaction. The [native workflow](../../../src-tauri/src/addons/doc/workflow_diagram.md) describes the database deletion.
Clicking the sidebar bell selects the inbox without changing the four keyboard tabs. `settings-notifications.js` subscribes to `notifications-changed` before its first list read and reloads the native list after card actions. The gear opens the notification settings panel. Its selects and number input use the Clock row layout; its force and always-read switches toggle the same Boolean fields previously represented by checkboxes. All preference edits enter the normal serialized `update_settings` queue. Test first flushes that queue, then asks Rust to publish one Timer sample. Inbox read, acknowledge, and delete actions use native commands, so all display copies see the same result.

## Todo List improvement flow (2026-12-13)

Project tabs and task controls → `settings-todo.js` → shared Todo store → Rust transaction → snapshot event. The visible Settings ticker ages recent completions and refreshes the open archive.

## Todo display flow (2026-12-21)

Selected Todo tab and sort -> query of active and archived tasks; old manual-sort preference resolves to newest-created.

## Todo Tasks visual flow (2026-12-21)

Todo Tasks tab -> Settings-scoped list surface -> main and supporting text hierarchy -> active and archive rows. Task actions and native storage paths are unchanged.

## Todo display correction flow (2026-12-21)

Todo Tasks row -> title column -> optional metadata -> Details; checkbox and actions occupy separate grid columns.

## Todo description flow (2026-12-21)

Todo Tasks Details -> description text wraps inside Settings before other task metadata.

## Compact Details presentation (2026-12-21)

Expanded Todo task -> description paragraph -> compact Created/priority line -> optional completed time and tags.
