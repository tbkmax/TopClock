# Frontend workflows

## Progress settings and display (2026-12-27)

Settings renames a range or changes the Progress countdown duration, then the existing save and Progress session routes update the selected instance. The clock renders one selected Daily time bar without its Settings name.

## Progress Controls value (2026-12-27)

Select Progress → icon-led Controls mode buttons and live percentage → existing `setProgressMode` or mode-specific editor methods for changes. A calendar arrow clarifies date order, while the Daily time Add, range, and weekday icons preserve the same click targets. Committing a time field saves a valid change immediately; the only editor footer action is Remove. The Settings ticker and host session feed `progressDisplay`; Controls and the clock use the first unfinished scheduled range, the final range after completion, or 0% when no range is scheduled. [Settings](../settings/doc/workflow_diagram.md) owns the layout and [built-ins](../addons/builtins/doc/workflow_diagram.md) own selection.

## Shared language flow

Each page resolves its saved or system language through [i18n/index.js](../i18n/index.js). Static markup and Alpine `t()` lookups read the matching [locale file](../i18n/locales/doc/architecture.md); the tutorial uses the same path for `tutorial.*` messages. The [localization check](../../scripts/check-i18n.mjs) runs before frontend tests or Vite packaging. Native tray language updates follow the [window workflow](../../src-tauri/src/windows/doc/workflow_diagram.md).

## Counter Controls and Settings (2026-12-23)

Counter selection → Controls mounts the combined workbench → chart history reads through the existing command and balance actions dispatch through the add-on host. Settings shows Behavior and Appearance. Switching back to Controls resizes the mounted chart; Reset still requires the selected-balance confirmation before the native reset action.

## Page and helper ownership

```mermaid
classDiagram
    class ClockPage
    class MenuPage
    class NotificationPage
    class TodoPanelAndEditor
    class SharedUI
    ClockPage --> SharedUI : text glow
    MenuPage --> SharedUI : floating surface and switches
    NotificationPage --> SharedUI : floating surface
    TodoPanelAndEditor --> SharedUI : floating surface
```

These names denote the page modules in [clock](../clock/doc/workflow_diagram.md), [menu](../menu/doc/workflow_diagram.md), [notifications](../notifications/doc/workflow_diagram.md), and [Todo UI](../addons/todo-ui/doc/workflow_diagram.md), not new runtime classes. [Shared UI](../ui/doc/workflow_diagram.md) only supplies measurement and styles; native Rust retains window authority. The existing flows below retain their command and event paths.

The [Vite build](../../vite.config.js) reads each `windows/*.html` entry. For Settings it first inserts the five [panel fragments](../../windows/settings/README.md), then resolves add-on view slots, and emits one `dist/windows/settings.html` page. Tauri loads that assembled page; tab changes remain within the single `settingsApp` Alpine scope.

Native edge resizing keeps the Settings window at 64:35 through the [Windows sizing path](../../src-tauri/src/windows/doc/workflow_diagram.md). Existing page width breakpoints, panel scrolling, and label fitting respond to the changed WebView bounds; no frontend resize command or saved window size is added.

A native Counter notice arrives through `notification-show`. The popup derives remaining time from notice creation time and saved grace minutes; a Settings change updates the open countdown and return-choice copy. On timely return, `notification-resolved` swaps the question for an animated result before the popup hides. The default choice keeps the run without a new Counter event; a committed Stop arrives through the existing add-on event.

Each notification WebView loads the active notice from Rust if it missed its first show event, then reveals a translucent card with the Todo-style slide transition. The entire floating card emits a subtle expanding border pulse adapted from [this CodePen animation](https://codepen.io/llecouey/pen/YwLZBK); reduced-motion preference stops it. Snooze and Stop accept ordinary clicks, and the popup has no close button. Settings shows the same records in one chronological list with Acknowledge and Delete, without an animation.

The selected Counter's Controls workbench reads existing runs through `get_counter_chart` when opened or after a Counter state event. Range controls set the timestamp window; chart dragging pans, the wheel zooms, right-scale dragging adjusts the vertical range, and Fit restores the selected time window and vertical auto-scale. Double-clicking the right scale restores only vertical auto-fit. The running endpoint is replaced in memory once per second from the host's monotonic Counter session and has a visible pulse. A white quote shows current signed balance; smaller green/red figures show change and percentage since local midnight and update each running second. A vertical line follows the cursor, with balance and selected average at its timestamp. The selector chooses Off, the former range-adaptive Auto, or fixed 10/50/200-day periods. Fixed lines start only after a complete period; calculations include history before the visible range. The choice is remembered in WebView localStorage, defaulting Off when unset. See [the add-on workflow](../addons/doc/workflow_diagram.md).

Settings and tutorial import [window-titlebar.css](../ui/window-titlebar.css). Their page components handle drag, minimize, and close requests through their own Tauri window lifecycle; the shared stylesheet only renders those controls.

The [tutorial workflow](../tutorial/doc/workflow_diagram.md) consumes successful clock/menu/palette action signals and committed Settings events. It does not alter the normal action paths or clock click-through.

The native monitor publishes effective interaction state to the clock and Todo panel through `ctrl-state`. Both pages use it for action guards, modifier-only content, and active styling; they do not start their own hold timer. Choosing an activation mode in Settings previews and saves through the normal path for the selected key, while [native input](../../src-tauri/src/input/doc/workflow_diagram.md) decides when activation begins and ends. Todo editor keyboard input remains in its focused WebView when the pointer is away from the clock.

Selecting Counter composes Display format and Direction glow into the bottom Appearance card. Format uses the existing instance option save path; glow uses the Settings save queue and broadcasts the same draft to clock views. Selecting another add-on removes those Counter-specific controls from view. Counter no longer opens a Details modal.

Settings manages Counter balances through the add-on host in the Controls workbench's table. Native collection broadcasts update both Settings and clock WebViews, and the clock displays only the selected numeric session. Todo's Tasks page uses its existing store and editor. The [Settings workflow](../settings/doc/workflow_diagram.md) covers selection, naming, and confirmation.

When the Settings language or sidebar width changes, the existing text fitter remeasures the four tab labels. It affects only font size; selecting a tab still follows the [Settings tab workflow](../settings/doc/workflow_diagram.md).

When the Add-ons rail width, font, or language changes, the Settings label fitter measures the Combined and member names again. A name that fits returns to its preferred size; a longer name shrinks to a readable floor and keeps its full tooltip. Pair and member actions continue through their existing handlers.

In the Add-ons workspace, the Appearance and type-specific switches share a right control edge; the Combined and member switches share rail column widths. These CSS rules change only placement. Each switch still follows its existing [Settings save workflow](../settings/doc/workflow_diagram.md).

In Settings, choosing a category card changes no state. Each contained Clock and General control uses its prior save or native-command flow. [settings-shortcuts.js](../settings/settings-shortcuts.js) derives visible System shortcut rows from the saved add-on kinds: adding Timer shows its rows, switching it off leaves them visible but unavailable, and removing it hides them. Interaction selects and visible System rows still dispatch through the same shortcut methods; the app and Timer actions are separated visually inside the latter card. See the [Settings workflow](../settings/doc/workflow_diagram.md).

Clock position drag begins on the digits element in [index.html](../../windows/index.html); add-on rows do not start that drag. [main.js](../clock/main.js) serializes pointer moves and saves the final position after release. Settled layout changes save their native window offset only after the modifier is up. Native position persistence is described in the [display workflow](../../src-tauri/src/displays/doc/workflow_diagram.md).

## Floating surface measurement

```mermaid
sequenceDiagram
    participant Menu as menu.js
    participant Helper as floating-surface.js
    participant CSS as menu host padding
    participant Native as show_clock_menu
    Menu->>Helper: Surface element and host element
    Helper->>CSS: Read computed padding on all four sides
    Helper-->>Menu: Content size plus paint inset
    Menu->>Native: Request bounds for the complete painted surface
```

The host's padding is reserved inside the transparent native window for the popup shadow. [floating-surface.css](../ui/floating-surface.css) owns a shared 18px inset and a 12px shadow that fits within it; both menu and Todo use that recipe. [menu.js](../menu/menu.js) and [addon-panel.js](../addons/todo-ui/addon-panel.js) measure their resulting computed host padding. The native windows still clamp oversized requests to their displays. Todo's expanded detail uses a solid charcoal fill so desktop brightness cannot show through its text area.

After a Todo snapshot changes, [addon-panel.js](../addons/todo-ui/addon-panel.js) updates its hidden surface and reports its content plus shadow inset to `set_addon_panel_size`. The clock reports Todo's configured slot center and the bounding add-on rows. The native panel follows its clock, occupies that slot when clear, and moves beside the clock only when the slot or screen edge blocks it. A show event triggers the dropdown reveal after the content has rendered. With the modifier held, the panel surface accepts clicks: the checkbox dispatches complete or uncomplete, and the task-name button opens details.

Todo quick-add goes from the clock menu or mouse palette to the focused editor, then `create_todo` commits in SQLite and broadcasts `todos-changed`. Panel and Settings webviews update their local task snapshots. Holding the Interaction Modifier enables panel input; releasing it restores native click-through and hides a modifier-only panel.

## Clock content visibility

```mermaid
sequenceDiagram
    participant Tick as Clock tick
    participant App as main.js
    participant Policy as clockContentOpacity
    participant Container as Clock container
    Tick->>App: Local time every 200 ms
    App->>Policy: Settings, time, proximity, modifier
    Policy-->>App: Content opacity
    App->>Container: Apply opacity to digits and add-ons
```

The 200 ms clock tick updates the local minute used by the pure policy. Modifier reveal takes priority, then the optional one-minute schedule, then baseline transparency and proximity fade. The separate menu and palette windows do not use this opacity; see [native input workflow](../../src-tauri/src/input/doc/workflow_diagram.md) for their input monitoring.

The Settings Counter Reset modal warns that Confirm clears the balance and history. Cancel sends no action. On Confirm, the existing add-on host sends the Reset command; the native database deletes all Counter event and run rows before broadcasting the zeroed state.

The running Counter display uses a local monotonic receipt anchor attached when [state.js](../addons/state.js) receives a native snapshot. [counter.js](../addons/builtins/counter.js) advances that snapshot between native events; the native database remains authoritative for Stop and direction changes. The frontend sends a UUID with each Counter action so a retried action can be deduplicated.

The [add-on test workflow](../addons/doc/workflow_diagram.md#regression-test-workflow) describes Node's discovery of shared and per-add-on regression files. `npm run test:frontend` is still the frontend check; native interactive acceptance remains separate.

The [Settings workflow](../settings/doc/workflow_diagram.md) shows the native event subscription and failed-save readback helpers. The [localization workflow](../i18n/doc/workflow_diagram.md) shows explicit markup keys for static text and attributes, including Alpine template clones. Vite now bundles eight page entry points, including the tutorial; existing command and event contracts remain available.

## Mouse palette selection

```mermaid
sequenceDiagram
    participant User
    participant Native as palette.rs
    participant Palette as palette.js
    participant Model as palette-model.js
    participant Host as addons/controller.js
    User->>Native: Hold configured modifier and move mouse
    Native-->>Palette: palette-open and palette-move with physical cursor position
    Palette->>Model: Build current menu tree and hit-test up to three rings
    User->>Native: Release modifier
    Native-->>Palette: palette-release with final cursor position
    Native->>Native: Hide overlay immediately
    Palette->>Palette: Hide before awaiting action
    alt Final sector is a valid action
        Palette->>Host: Revalidate and dispatch action or choice
        Host-->>Palette: Native command result
    else Settings sector
        Palette->>Native: Toggle Settings visibility
        Native-->>Palette: Request normal Settings close if already visible
    else Center, outside, or incomplete branch
        Palette->>Palette: Cancel selection
    end
    opt Action fails
        Palette->>Palette: Briefly show error, then hide
    end
```

[palette.rs](../../src-tauri/src/input/palette.rs) owns key polling and the click-through window. [palette-model.js](../palette/palette-model.js) reads the same add-on menu descriptors as [menu.js](../menu/menu.js), with six entries per first-ring page, and fits text to sector width. The palette-specific Settings command opens a hidden or minimized window or requests the Settings page's normal save-and-close flow; Quit uses its existing command. A confirmation-required choice opens the existing menu confirmation panel before dispatch; native commands retain final validation and persistence. No palette state is saved beyond its enabled flag and chosen key.

## Clock menu add-on switches

```mermaid
sequenceDiagram
    participant User
    participant Menu as menu.js
    participant Host as addons/controller.js
    participant Rust as config/commands.rs
    User->>Menu: Expand Add-on and select a switch
    Menu->>Host: setEnabled(instance ID, new state)
    Host->>Rust: set_addon_enabled(id, enabled)
    alt Save succeeds
        Rust-->>Menu: Saved ClockSettings
        Rust-->>Menu: clock-settings-changed
        Menu-->>User: Update switches; keep menu open
    else Save fails or instance vanished
        Rust-->>Menu: Error
        Menu-->>User: Show error; keep previous state
    end
```

The disclosure is below the existing add-on action rows in [menu.html](../../windows/menu.html). [controller.js](../addons/controller.js) derives a separate, Combined-marked switch for each paired member; Rust changes only the selected ID. Settings owns the group control that changes both flags in one ordinary settings save. Mode and Set choices also stay open on success, while first-level actions still close the menu. [menu.js](../menu/menu.js) marks newly expanded rows as visually pending before Alpine reveals them. They still take their final layout space, so `show_clock_menu` receives the correct dimensions. After that native resize completes, the current request clears the pending state and [menu.css](../menu/menu.css) fades the rows in. A later resize request supersedes an earlier completion. Overflow stays clipped during resizing and returns to scrolling when needed. The [native workflow](../../src-tauri/src/doc/workflow_diagram.md) owns validation, persistence, and session reconciliation.

Counter uses the shared add-on display and action pipeline. [menu.js](../menu/menu.js) renders three actions from the Counter definition; [settings.js](../settings/settings.js) saves the selected inspector's format option, saves the app-wide Direction glow percentage in Appearance, and opens a separate confirmation dialog for Reset. [main.js](../clock/main.js) reads the signed `counterSession` snapshot and [appearance result](../addons/builtins/signed-balance-appearance.js), while [the native workflow](../../src-tauri/src/addons/doc/workflow_diagram.md) owns saving and stopping on quit. No primary-click action is registered for Counter. The chosen `H:MM:SS` or `D:HH:MM` format remains fixed as the balance grows; the measured clock window expands with longer text. Stop changes the displayed text to a lighter shade of the same sign and removes the direction glow. The glow follows count up or down independently of sign and scales from 0% (off) to 100%, with 50% retaining the clock Ctrl shadow opacities and a tighter Counter blur. Its session and visual hint remain on Counter when [layout.js](../addons/layout.js) places it beside Date, Region clock, or Timer.

Both pages load [text-glow.css](../ui/text-glow.css) before their page stylesheet in the production build. Its Counter selectors include the display class and motion class, so they outrank the later base `.addon-line` shadow. The same rules use lighter blue/red glow colors and 4px/8px blur in both Counter views; the Ctrl clock keeps its yellow color and 10px/20px blur.

## Timer menu mode and preset

An enabled Timer contributes Start/Pause, Reset, and a Mode disclosure. Countdown adds a Set disclosure using Timer's own saved preset list. A running or elapsed Timer opens the inline confirmation before a mode switch or preset restart unless that operation's warning is dismissed. The menu choice button in [menu.html](../../windows/menu.html) converts the optional `selected` value to a boolean before binding `disabled`, so Progress presets without that field still receive clicks. The menu rechecks its current choice before calling `timer_set_mode` or `timer_set_preset`; Rust revalidates and emits settings and Timer session events after one save. Settings observes those events, and its mode selector uses the same native mode command. The Timer Settings card edits presets and warning preferences through the normal settings save flow. See [Timer definition](../addons/builtins/timer.js) and [native transaction](../../src-tauri/src/addons/doc/workflow_diagram.md).

## Region time zone search

```mermaid
sequenceDiagram
    participant User
    participant Picker as Region Alpine picker
    participant Editor as editAddonOption
    participant Save as Settings save controller
    User->>Picker: Type city, country, or time zone
    Picker-->>User: Show matching city, country, and zone ID
    User->>Picker: Click result or press Enter
    Picker->>Editor: Select exact IANA zone ID
    Editor->>Save: Save updated add-on options
```

[region-clock.html](../addons/views/region-clock.html) keeps the query and active result local to each editor. [region-picker.js](../addons/builtins/region-picker.js) indexes zone IDs and country names from the bundled [IANA map](../addons/builtins/zone-country-codes.js); changing Settings language rebuilds the visible names. Escape or leaving the field restores the selected label without writing. The normal Settings save controller handles persistence and preview updates after selection.

## Combined add-on layout

```mermaid
sequenceDiagram
    participant User
    participant Settings as settings.js
    participant Layout as addons/layout.js
    participant Rust as update_settings
    participant Clock as main.js
    User->>Settings: Drag eligible instance onto another
    Settings->>Layout: Combine flat instances and pair IDs
    Settings->>Rust: Save addons and addon_pairs
    Rust-->>Clock: clock-settings-changed
    Clock->>Layout: Derive side-by-side display row
```

The [instance editor](../addons/instance-editor.js) also swaps members, moves a whole pair, splits a dragged member, and sets both enabled flags from the Combined control. Pointer targeting measures both axes inside the right rail; a short movement within one member does not split it. The paired rail card has independent member switches, a group switch, shared size, and Split. Clicking a member label selects its one middle editor without saving. [settings.html](../../windows/settings.html) and [index.html](../../windows/index.html) derive the same grouping for management and desktop display. If only one member is enabled, the shared scale still applies and the desktop row centers it. Rust validates adjacency, placement, and eligible kinds without requiring matching enabled flags; see the [native add-on workflow](../../src-tauri/src/addons/doc/workflow_diagram.md). The diagram omits the existing debounced settings preview event and save rollback, which still apply.

The Settings clock boundary shows current time without empty-side cards. Pointer targeting still uses the upper or lower half to choose placement; the clock edge gives visual feedback. The displayed time comes from the existing Settings ticker and shared formatter, with no save path.

## Progress Settings cards

Progress opens on Controls with direct mode buttons, one live percentage, date/range/countdown editors, and countdown actions. Settings shows a countdown-only Countdown presets card before Appearance; the preset chips, input, and warning preference use the existing save queue. The Appearance card contains the bar length, thickness, and separate on-clock percentage controls. The add-on Details button and dialog are gone. The rail Add button opens the icon-led catalog in the middle; each card shows the description key built in [settings.html](../../windows/settings.html). Adding closes the catalog and selects the new instance. The rail Remove action deletes the chosen instance through the existing save path. [The translator](../i18n/index.js) resolves add-on labels in English, Simplified Chinese, Traditional Chinese, and Japanese.

## Progress menu preset

The clock menu filters enabled Progress countdowns and reads their Start/Pause labels from the shared add-on host. Set expands the shared preset list within the selected row. A preset with recorded progress opens an inline confirmation unless the warning was dismissed; the native command checks again before it changes the saved duration and session together. A successful command broadcasts both `clock-settings-changed` and `progress-timer-states-changed`, so every clock and Settings refreshes its duration and action label. The selected countdown uses the Settings Countdown presets card; edits use the ordinary Settings save controller. Its warning checkbox can re-enable a previously dismissed confirmation.

## Settings Todo ticker lifetime

```mermaid
sequenceDiagram
    participant UI as settings.js
    participant Ticker as settings-ticker.js
    participant Native as Tauri window
    UI->>Ticker: refresh on init, focus, resize, hide or minimize
    Ticker->>Native: isVisible and isMinimized
    Native-->>Ticker: Window state
    alt Latest request and visible/restored
        Ticker->>UI: Start one interval and update Todo age immediately
    else Latest request and hidden/minimized
        Ticker->>Ticker: Clear interval
    end
```

[settings-ticker.js](../settings/settings-ticker.js) rejects obsolete visibility responses. Todo events keep the component's state current while the ticker is paused. Clock appearance changes still broadcast drafts directly to the desktop clock.

## Menu layout and dismissal

```mermaid
sequenceDiagram
    participant User
    participant Clock as clockApp
    participant Native as menu_window.rs
    participant Menu as menu.js
    User->>Clock: Ctrl-right-click
    Clock->>Native: open_clock_menu(client coordinates)
    Native->>Menu: clock-menu-open with screen anchor
    Menu->>Menu: Render actions and measure compact or Progress surface
    Menu->>Native: show_clock_menu(request ID, size)
    Native->>Native: Fit only menu window inside nearest display
    User->>Native: Outside press or foreground change
    Native->>Menu: dismiss-menu
    Menu->>Native: close_clock_menu(request ID)
```

[main.js](../clock/main.js) keeps the clock window sized to its own content and does not clamp its saved position. [menu.css](../menu/menu.css) lets an action-only menu fit its labels and shortcut badges, while Timer and Progress groups and confirmation use the wider layout. [menu.js](../menu/menu.js) measures the surface width plus shadow space before asking Rust to position the window; it handles section expansion, confirmation, Escape, and action dispatch through the add-on host. The menu window scrolls when its content exceeds a display. The 30 ms native pointer observer can miss very short nonactivating clicks; see the [native workflow](../../src-tauri/src/doc/workflow_diagram.md).

## Progress add-on settings and display

```mermaid
sequenceDiagram
    participant User
    participant Settings as settingsApp
    participant Progress as progress-display.js
    participant Rust as update_settings
    participant Clocks as clockApp windows
    User->>Settings: Add Progress, choose mode and valid dates, ranges, or duration
    Settings->>Clocks: clock-settings-preview
    Settings->>Rust: update_settings with ordered add-on instances
    alt Valid and saved
        Rust->>Clocks: clock-settings-changed
        Clocks->>Progress: Recalculate each enabled instance every tick
    else Invalid or save failed
        Rust-->>Settings: Error
        Settings->>Clocks: Broadcast persisted settings
    end
```

[Progress definition](../addons/builtins/progress.js) rejects invalid edits before `save()` and saves per-instance percentage, length, and thickness choices. The week grid displays each range as a row with seven day cells; selecting a row opens its time editor. Each committed valid time change saves immediately, while an invalid pair remains an unsaved draft until corrected or dismissed. Each range can select several weekdays; Every day clears its optional `days` array. The editor prevents removing the last day, rejects overlap on a shared day, and sorts valid time edits by start time. [Progress calculations](../addons/builtins/progress-display.js) filters ranges against the local weekday, then selects one current clock bar and calculates the final auto-hide time. A day with no matching ranges hides the instance. A valid Minutes edit before the first Start or after finish or Reset saves on input; blur restores the last valid value if entry is incomplete. The field stays locked through Pause and restart because the native session records whether it has started. [native add-on validators](../../src-tauri/src/addons/doc/architecture.md) validates the final saved shape, including optional appearance fields for compatibility. The one Daily time bar is caption-free and optional auto-hide applies one minute after the last range scheduled for the current day finishes. Countdown mode reads each instance's durable native session, fills one bar from empty to full, and pulses on completion. Settings Start/Pause and Reset, or modifier-click on that clock bar, invoke `progress_timer_action(id, action)`; `progress-timer-states-changed` refreshes both views. The numeric Timer uses its own session and controls. The desktop clock uses the calculation, responsive dimensions, and [progress.css](../addons/builtins/progress.css). The diagram omits CSS animation frames and the existing 200 ms clock tick.

For Settings action labels, a native session event or command result updates the add-on host's single reactive snapshot. The controller reads that same snapshot while producing each row's action descriptors; Alpine redraws the changed Start/Pause text. The clock and Settings pages do not mirror session fields.

## Language selection and Date weekday

```mermaid
sequenceDiagram
    participant Windows
    participant Rust
    participant Settings as settingsApp
    participant Clocks as clockApp windows
    Windows->>Rust: Preferred UI languages
    Settings->>Rust: get_system_locale and get_settings
    Rust-->>Settings: UI locale and saved language preference
    Settings->>Settings: Resolve system or explicit language
    Settings->>Clocks: clock-settings-preview after language change
    Settings->>Rust: update_settings with language
    Rust->>Clocks: clock-settings-changed
    Clocks->>Clocks: Reformat Date weekday and menu labels
```

[i18n.js](../i18n/index.js) supplies bundled translations and `Intl.DateTimeFormat` weekdays to both pages. The language preference is durable in `settings.json`; the detected Windows UI language is read at startup and is not saved. Rust updates the tray label after a successful language change. Unsupported Windows languages resolve to English.

The General tab's Settings files button calls `open_settings_folder`; Rust opens the app config directory in Explorer. Failures appear in the Settings error toast, and this action does not change saved settings.

General calls `is_packaged` before starting any update check. If true, [settings-updates.js](../settings/settings-updates.js) calls the native Store check on button press and changes the button to **Update** when a published package is available. That action asks Windows Store to install the update, with cancellation and failure reported in Settings. If false, the GitHub reminder opens a release page; TopClock never installs that download. The sign-in switch invokes the same native command names on both channels; [startup.rs](../../src-tauri/src/platform/startup.rs) chooses Windows StartupTask or the Run key, and Settings refreshes the reported state after changing it.

```mermaid
sequenceDiagram
    participant User
    participant Settings as settingsApp
    participant Rust as store_updates.rs
    participant Store as Microsoft Store
    User->>Settings: Check Microsoft Store (packaged build)
    Settings->>Rust: check_store_updates
    Rust->>Store: Query available package updates
    Store-->>Settings: Available or current
    alt Update available
        Settings->>User: Show Update button
        User->>Settings: Update
        Settings->>Rust: install_store_update
        Rust->>Store: Request download and install
        Store->>User: Permission dialog
        Store-->>Settings: Completed, canceled, or failed
    end
```

The Store publishes updates only after a separate Partner Center submission and certification. This diagram describes the Store-installed MSIX path; an unpackaged process, including a direct launch from `release-assets/msix-stage-tbkmax.TopClock`, uses the GitHub browser path.

Every clock window runs `clockApp` with the same persisted appearance and add-ons. `settingsApp` broadcasts a preview to all windows, while `get_displays` and `set_display_enabled` control which display windows are present. The General tab renders these switches in a separate display section, and `displayLabel()` strips the Windows device prefix for visible and accessible names without changing the display ID sent to Rust. Rust owns per-display position persistence; Ctrl-drag and resize anchoring can place a clock beyond display edges.

Both UI components are Alpine component objects. This diagram shows their relationship to the native command boundary.

```mermaid
classDiagram
    class clockApp {
      settings
      parts
      renderedAddons
      timerSession
      progressTimerSessions
      isCtrlHeld
      isNear
      updateClock()
      addonClick()
      toggleFormat()
      runAddonMenuAction()
      scheduleResize()
      openSettings()
      quitApp()
    }
    class settingsApp {
      settings
      todoNowMs
      progressTimerSessions
      saveController
      addAddon()
      moveAddon()
      timerChange()
      progressCountdownDurationLocked()
      save()
      selectTab()
      onTabKeydown()
      startRecording()
      stopRecording()
      clearShortcut()
      resetAllShortcuts()
      openSettingsFolder()
      toggleDisplay()
      displayLabel()
      resetClockPositions()
      getConflict()
    }
    class SettingsPersistence {
      schedule()
      flush()
      setCommitted()
    }
    class TauriCommands {
      get_settings()
      get_timer_state()
      get_progress_timer_states()
      get_font_families()
      update_settings()
      timer_action()
      progress_timer_action()
      get_displays()
      reset_clock_positions()
      set_display_enabled()
      set_startup_enabled()
      open_settings_folder()
      check_store_updates()
      install_store_update()
      open_settings()
      quit()
    }
    clockApp --> TauriCommands : invoke
    settingsApp --> TauriCommands : invoke
    settingsApp --> SettingsPersistence : owns save controller
    class AddonInstance {
      id
      kind
      enabled
      placement
      size_percent
      options
    }
    clockApp --> AddonInstance : renders ordered instances
    settingsApp --> AddonInstance : edits instances
```

The add-on controller and state subscriptions are described in [their workflow](../addons/doc/workflow_diagram.md). These names map to [main.js](../clock/main.js), [settings.js](../settings/settings.js), and the command registrations in [lib.rs](../../src-tauri/src/lib.rs). Settings delegates add-on actions to [the shared controller](../addons/controller.js), shortcut actions to [settings-shortcuts.js](../settings/settings-shortcuts.js), update checks to [settings-updates.js](../settings/settings-updates.js), and save ordering to [settings-persistence.js](../settings/settings-persistence.js). The clock UI calls the shared `timeParts` function in [time-format.js](../clock/time-format.js), which leaves hours unpadded and keeps minutes and seconds at two digits, then `markChangedNumbers` in [clock-animations.js](../clock/clock-animations.js). The tracker compares each displayed hour, minute and second with its previous value. [style.css](../clock/style.css) sizes clock segments to their text, keeping a one-digit hour beside the colon. CSS applies the chosen number effect to changed parts and the chosen colon effect to separators independently. `TauriCommands` represents the command interface; `SettingsPersistence` represents the object returned by `createSettingsPersistence`, rather than a source class.

```mermaid
sequenceDiagram
    participant User
    participant Settings as settingsApp
    participant Clocks as all clockApp instances
    participant Rust
    User->>Settings: Choose colon or number animation
    Settings->>Clocks: clock-settings-preview
    Settings->>Settings: Debounce and queue save
    Settings->>Rust: update_settings
    alt Saved
        Rust->>Clocks: clock-settings-changed
    else Command error
        Rust-->>Settings: Error
        Settings->>Rust: Read persisted settings
        alt Persisted settings match draft
            Settings->>Settings: Treat draft as saved
        else Persisted settings differ
            Settings->>Rust: Read Timer session
            Settings->>Settings: Restore native state or last committed fallback
            Settings->>Clocks: clock-settings-preview with restored settings
        end
    end
```

On initialization, `settingsApp` calls `get_font_families` before enabling the font select; [fonts.rs](../../src-tauri/src/platform/fonts.rs) reads the Windows font table. The sequence above follows [settings-persistence.js](../settings/settings-persistence.js) after a control changes. The save controller snapshots each draft, debounces it, and serializes writes. It rolls back only when the latest draft fails, so an earlier failed write cannot erase a newer draft. `clockApp` applies preview and saved settings in [main.js](../clock/main.js), measures the clock group and resizes only the clock window. After the first resize, it adjusts the window position to preserve the main clock's top and right screen coordinates without clamping to monitor bounds. The native side owns durability; see [Rust workflow](../../src-tauri/src/doc/workflow_diagram.md).

The Settings navigation in [settings.html](../../windows/settings.html) exposes four tab buttons and four mounted panels. [settings-tabs.js](../settings/settings-tabs.js) maps Arrow, Home, and End keys to the next selected tab; the selected tab receives focus and its panel remains available to keyboard users. The Shortcuts tab draws the core and Timer actions from one metadata list in [settings-shortcuts.js](../settings/settings-shortcuts.js).

The Clock tab's Reset positions button calls `resetClockPositions()` in [settings.js](../settings/settings.js), which invokes `reset_clock_positions`. Rust centers each visible window on its display and saves display-relative coordinates. A hidden display keeps its prior position; command errors appear in the Settings error toast. See the [native display workflow](../../src-tauri/src/doc/workflow_diagram.md).


```mermaid
sequenceDiagram
    participant User
    participant Settings as settingsApp
    participant Rust as Rust commands
    participant Clock as clockApp
    User->>Settings: Add or reorder an add-on
    Settings->>Clock: clock-settings-preview
    Settings->>Rust: update_settings
    alt Valid and saved
        Rust->>Clock: clock-settings-changed
        Clock->>Clock: Rebuild stacks and preserve main clock anchor
    else Invalid or write failure
        Rust-->>Settings: Error
    end
    User->>Clock: Modifier-click Timer
    Clock->>Rust: timer_action(toggle)
    Rust->>Clock: timer-state-changed
```

The [Add-ons tab](../../windows/settings.html) places configured rows around a clock boundary in the right rail. A pointer drag begins on a row grip after a movement threshold; pointer capture keeps the gesture active until it commits an order, pair, or placement change. Clicking a row label selects its editor in the middle pane. Add opens an icon catalog there, and each rail row has a Remove action. Selection and catalog visibility are local UI state. The [clock](../../windows/index.html) reserves distinct rows above and below its main display; Timer actions and running Progress remain native state.

In the [General tab](../../windows/settings.html), the direct-build check compares the latest GitHub tag with the installed version. The packaged check uses Store availability instead. The General sidebar badge and its accessible label follow `updateAvailable`; the action is **View GitHub release ↗** for a browser release page or **Update** for a Store installation. The check button and current-version message name the active source. A successful current-version result hides the badge; a failed check leaves any earlier available state intact.
Timer completion enters the native notification service after the session is saved. Settings reads `list_notifications`, then updates after `notifications-changed`. Popup pages receive `notification-show` and read the current ID on first load, so a late WebView does not miss its payload. The same ID reaches every active display; only the first valid action changes native state. See the [native notification workflow](../../src-tauri/src/doc/workflow_diagram.md).

## Todo List improvement flow (2026-12-13)

Todo commands commit in Rust → `todos-changed` updates each webview → Settings and clock derive their own visible rows. Overdue and missed-batch notices use the existing notification event path.
