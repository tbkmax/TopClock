# Built-in definitions changelog

### 2026-12-23 - Register Counter's split Controls view

- Changed Counter from a separate Chart view to a Controls workbench using the existing Settings view slot. The chart controller resizes after tab return; actions, native history, and saved options are unchanged.

### 2026-12-23 - Move Timer preferences into Settings

- Timer now contributes its countdown-only preset and warning controls to an inline Countdown presets card. The card uses a concise No presets state and no helper sentence. Its timer actions, presets, warnings, and menu transactions keep their existing data paths.

### 2026-12-23 - Fit Todo task warning in Settings

- Removed the warning's card-relative fixed positioning and reused the window-level Todo dialog treatment. Long task names wrap, and a short window can scroll the warning content.

### Added

#### 2026-12-23 - Set Todo panel background transparency

- Added a bounded background percentage for the on-top Todo panel. New and older instances begin at the same 16% transparency as the prior surface; task text, blur, and notifications retain their appearance. No user action is required.

### 2026-12-20 - Size shared dropdowns in add-on cards

- Updated Todo and Counter chart styles to fit the shared trigger in their existing Settings layouts.

### 2026-12-20 - Share Todo checkbox style

- Loaded the editor's checkbox style for the delete-project dialog while keeping its existing behavior.

### 2026-12-20 - Give Todo Tasks room to breathe

- Increased separation between project navigation, query controls, and results; inset task content and enlarged row actions while keeping long titles and the list scrollbar usable.

### 2026-12-20 - Align Todo spacing

- Moved Todo panel, management controls, task rows, and dialogs onto shared 4px and 8px spacing steps; enlarged compact action targets without changing task behavior.

### 2026-12-13 - Name Todo display settings

- Gave the Todo options card an On-top display heading without changing its saved weeks option.

### 2026-12-13 - Style project and tag dialogs

- Added tag management and project edit/delete dialog layouts, including long-name wrapping and project labels for All.

### 2026-12-13 - Fit Todo controls

- Styled fixed right-edge project/task + controls, flexible filter/sort triggers, and the project creation dialog.

### 2026-12-13 - Refine Todo list UI

- Removed Todo title ellipsis, compacted Settings task actions, and styled the global search field and transfer dialog.

### 2026-12-13 - Improve Todo List

- The Todo definition retains the configurable `horizon_weeks` display limit, defaulting to two weeks. Its list keeps overdue and undated tasks visible and marks due urgency; the panel CSS also styles compact project, progress, and dependency cues.

### 2026-12-12 - Accept typed Timer wheel values

- Added validated direct entry for each hour, minute, and second wheel column. Timer display now omits the first field's leading zero, including on the desktop clock; saved seconds and native actions are unchanged.

### 2026-12-12 - Lock Timer wheels until Reset

- Kept the countdown editor hidden after Pause and completion, using the native start flag and an elapsed-session fallback for older saved state. The Settings ring now animates between ticker updates; Timer Details is available only in countdown mode.

### 2026-12-12 - Add Timer wheel and live face behavior

- Added hour, minute, and second wheel calculations and a Settings-only live countdown face. Kept the saved duration in seconds and reused the existing reset, mode, and action paths.

### 2026-12-12 - Register the Counter behavior card

- Counter now declares the reusable Behavior card slot for its AFK preferences; its actions and instance options remain the same.

### 2026-12-07 - Restore Auto and show live chart values

- Added the former adaptive window as Auto beside fixed 10/50/200-day choices. Added a local-midnight daily change and percentage, a live white balance quote, and a cursor evaluator shared with the plotted average. The chart now draws a vertical cursor line and shows the balance and average at the same time.

### 2026-12-07 - Fix Counter average periods across ranges

- Replaced range-dependent windows with full-history, time-weighted 10/50/200-day averages. Sampling follows the visible x range while integration includes earlier history; the series starts only after a complete period. The selected term is stored locally and the former on/off key remains compatible with older builds.

### 2026-12-07 - Hide the chart gesture caption

- Removed the persistent caption under the plot; loading text still appears during a history read.

### 2026-12-07 - Remember and animate Counter Chart controls

- The moving-average toggle now survives Settings restarts through WebView localStorage. Dragging the right scale adjusts the vertical range, double-clicking it restores auto-fit, and a running endpoint pulses. No Counter schema or saved settings field changed.

### 2026-12-07 - Draw Counter run history

- Added a Settings-only Chart.js line and optional moving-average series. Pure helpers map run transitions to a timestamp scale, expose ranges as history grows, and keep the live endpoint replaceable rather than recording a point every second. Saved Counter settings and display formatting are unchanged.

### 2026-12-04 - Register Counter format under Appearance

- Counter's optional Appearance fragment now contains Display format and Direction glow; the definition no longer declares a Settings fragment. Saved format and glow fields are unchanged.

### 2026-12-04 - Move Counter glow out of Details

- Counter now registers an Appearance fragment and has no Details action. Its saved glow intensity and default remain unchanged.

### 2026-12-03 - Declare separate management views

- Counter and Todo now register Balances and Tasks views for the Settings inspector. Their existing runtime data and saved options are unchanged; no operator action is required.

### 2026-12-03 - Keep Counter format selected

- Counter defaults to `H:MM:SS` at every duration and offers `D:HH:MM` as a saved choice. Values at 100 and 1,000 hours no longer switch automatically; older empty options use hours.


### 2026-11-29 - Give every built-in a vector icon

- Date, Region clock, Timer, Progress, Counter, and Todo now declare distinct stroke paths for the Settings catalog and rail. The icon is required by the registry, while add-on options and runtime display behavior are unchanged.

### 2026-11-28 - Bound Todo shadow and solidify details

- Todo now uses the shared menu-sized shadow inside the native paint inset. The expanded detail card is opaque charcoal; the black outer panel keeps its existing transparency.

### 2026-11-25 - Fit Todo text and lists

- Removed the fixed clock Todo width and clock-list scrollbar. Long names shrink toward a readable minimum; Settings number and list controls now use the existing dark styling.

### 2026-11-25 - Add Todo List

- Added the Todo definition, configurable due horizon, task ordering, due colors, and clock/Settings styles. Todo remains standalone and defaults to modifier-only display.

### 2026-11-19 - Use a monotonic Counter display anchor

- Running Counter text now advances from each webview's receipt-time anchor after native snapshots, avoiding a display drift from later wall-clock changes. Stopped values remain exact native results. The format and signed colors are unchanged.

### 2026-11-17 - Use relocated localization functions

- Date, Region clock, and Progress now resolve bundled translations from `src/i18n/`. Display text and saved options remain compatible; no user action is required.

### 2026-11-17 - Make Counter direction glow adjustable

- Counter now reads a shared 0–100% intensity setting, defaulting to 50% for older settings files, and scales the blue/red glyph glow without changing the signed balance or text color. At 50% it uses the clock's Ctrl shadow opacities; zero turns it off. The setting is edited in Counter Details and needs no migration.

### 2026-11-17 - Hint at Counter count direction

- Counter now supplies a running up/down appearance value separately from the balance sign. A blue or red text glow follows the active direction in the clock and preview, even when the balance has the opposite sign. Stop removes it; saved settings and sessions need no migration.

### 2026-11-13 - Distinguish stopped signed balances by color

- Counter uses blue for a running positive balance and red for a running negative balance. Stopping keeps each sign's hue but changes to a lighter shade; zero keeps the configured clock color. A shared pure appearance helper owns the palette for possible reuse by another signed-time add-on. No saved settings change is required.

### 2026-11-12 - Retain minutes in the long Counter format

- At 100 total hours, Counter now displays `D:HH:MM`. The shorter `H:MM:SS` format remains, including two-digit hour values from 10 through 99.

### 2026-11-12 - Show Counter seconds below 100 hours

- Counter now shows `H:MM:SS` while its total hours are below 100. At 100 hours it still switches to `D:HH`; its signed color and saved balance are unchanged.


### 2026-11-12 - Add signed Counter display and actions

- A new Counter shows accrued or spent time in green or rose without a minus sign. It scales from hours and minutes to days and hours at 100 hours, and offers Count up, Count down, and Stop through its menu group. It has no modifier-click action.

## Latest update

### 2026-11-10 - Add Timer modes and independent presets

- Timer now declares Mode and countdown Set choices, its own preset editor, and Start/Pause in the clock menu. Shared preset helpers keep list bounds and confirmation behavior aligned with Progress without sharing saved lists.

### 2026-11-09 - Bundle IANA country associations

- Added a versioned IANA zone-to-country map and indexed localized/English country names alongside cities and IDs. Tests cover country queries and map coverage for every zone reported by the test runtime.

### 2026-11-09 - Add Region city search state

- Added city/full-ID filtering and local keyboard selection state for the Region picker. Selecting a result still stores the exact IANA zone ID; an unselected query is discarded.

### 2026-11-08 - Declare Progress menu choices and Details

- Progress now declares shared preset choices, reset warning metadata, and its details view key alongside its existing action descriptors.


## Added

### 2026-11-07 - Create this folder's documentation

- Added architecture, workflow, changelog, and backlog documents for the four built-in definitions.

## Changed

### 2026-11-08 - Make Progress countdown actions available in the menu

- Progress's existing toggle and reset descriptors now include the clock-menu role. Their per-instance state and Settings controls remain shared through the add-on host.

### 2026-11-08 - Keep Progress styling and session edits with its type

- Moved `progress.css` beside Progress calculations and controls. Timer and Progress editors now reset draft sessions through the single reactive add-on host; the former top-level Progress import shim was removed. Saved options and native action behavior are unchanged.

### 2026-11-07 - Give each add-on its own behavior module

- Defaults, descriptions, display formatting, Settings rules, and available actions now live with their add-on type. The existing options, display values, and saved settings format remain compatible; no user action is required.
- Moved Progress date, range, countdown, and pulse calculations into `progress-display.js`; the prior top-level import path remains a re-export.

### 2026-12-21 - Todo display choices

- Added on-top project and sort options, project-colored markers, and a gray no-project fallback.

### 2026-12-21 - Correct Todo display

- Removed the on-top due-week display limit and its controls; all active tasks can now appear.
