# Bundled view changelog

### 2026-12-23 - Combine Counter controls in a workbench

- Replaced the separate Chart view with a registered Counter Controls workbench. It places the live quote and icon actions over Chart and Counting balances, reusing the existing balance table fragment and Reset confirmation. The red Reset target is smaller and separated from count actions.

### 2026-12-23 - Show Timer presets and warnings in Settings

- Replaced Timer's Details dialog fragment with an inline countdown-only Countdown presets card. It has no helper sentence and a concise empty state; the Controls wheel, live face, and actions remain in place. Progress retains its Details dialog.

### 2026-12-23 - Open Todo deletion from either list in Settings

- Active and archived task buttons now open the window-level warning and preserve their row as the Cancel focus target. The task delete action and recurrence choices are unchanged.

### 2026-12-23 - Bind Todo background percentage

- Added a Todo On-top Display slider and applied its saved percentage to the panel background. Existing task controls and the notification popup retain their appearance.

### 2026-12-20 - Put Todo sorting beside search

- Removed the due controls from Todo Tasks, placed Sort and Add beside Search, and labeled the project action + Project.

### 2026-12-20 - Group Todo search controls

- Combined search, due-period filter, and Due only in a single responsive toolbar while retaining the project tabs, Sort, and Add.


### 2026-12-20 - Make Todo titles easier to scan

- Removed task-title shrinking in Settings, hid repeated project chips within a selected project, and omitted undated labels. The Todo task page now uses the full inspector width.


### 2026-12-20 - Share add-on dropdown presentation

- Counter, Date, Progress, and Todo Settings selects now use the shared floating menu while retaining their existing values and handlers.

### 2026-12-20 - Reduce persistent slider numbers

- Counter and Progress options now show the numeric value only while their slider is being edited. Labels stay visible, and the saved ranges and add-on behavior remain unchanged.

### 2026-12-13 - Explain Todo horizon

- Added concise helper text under the weeks control to describe recurring task preparation and zero-week visibility.
- Kept the project chip visible before due metadata in active and archived task rows when switching project tabs or closing dialogs.

### 2026-12-13 - Move project and tag editing into dialogs

- Removed the No project tab and inline project/tag controls. A selected project opens editing on a second click, and Tags opens its own management dialog.

### 2026-12-13 - Compact Todo controls

- Moved Add project into a + beside No Project, moved Add Todo beside sort, removed the search hint, and replaced Todo select presentation with floating menus.

### 2026-12-13 - Refine Todo list UI

- Reworked Todo list markup for one search field, tag suggestions, compact metadata/actions, full titles, and a popup transfer flow.

### 2026-12-13 - Improve Todo List

- `todo-management.html` provides project tabs, warnings for project/task deletion, transfer, search, filters, sort, tags, timestamps, and archive. `clock-todo.html` keeps a compact list and puts project and timestamps in details. `todo.html` retains the week horizon control.

### 2026-12-12 - Type Timer wheel values

- Clicking a wheel's center number now opens an inline numeric field, with Enter to save and Escape to cancel. The compact setup view and existing gesture controls remain.

### 2026-12-12 - Separate countdown setup and live states

- The countdown now shows either editable wheels or the smooth live ring, according to its reset state. The secondary action uses a Reset icon in both modes, Details appears only for countdown, and the warning controls in Details and the reset dialog use Settings switches.

### 2026-12-12 - Replace Timer fields with Controls

- Replaced the mode select and minute-only input with icon mode choices, three rolling number wheels, a Settings-only countdown face, and icon-only timer actions. Presets remain in Details; the menu and Mouse palette are unchanged.

### 2026-12-12 - Refine Away detection card

- Removed the bottom divider from the last visible setting row and added an always-visible Reset to defaults button.

### 2026-12-12 - Keep AFK card focused on controls

- Removed the two gray descriptions and the longer hint from the separate card. The feature guide now carries those details.

### 2026-12-12 - Move AFK settings into their own card

- Moved idle and grace controls out of Appearance, used the shared switch style, and added a default-on Continue on return choice.

### 2026-12-12 - Edit Counter grace minutes

- Added the response-window input next to the existing idle threshold and made the hint follow its value.

### 2026-12-12 - Add Counter AFK controls

- Added the AFK switch, timeout input, and false-positive explanation. No operator action is required.

### 2026-12-07 - Add quote and cursor values to Counter Chart

- The chart now shows a white live balance, color-coded today change and percentage, a vertical cursor line, and a time-aligned balance and moving-average readout. The selector adds Auto and uses explicit 10/50/200-day labels.

### 2026-12-07 - Select one Counter average term

- Replaced the on/off button with a compact Off/Short/Middle/Long selector. Periods without enough history cannot be newly selected; the visible UI omits their day counts.

### 2026-12-07 - Remove the chart gesture caption

- Removed the gray gesture text below the Counter Chart while retaining loading and error feedback.

### 2026-12-07 - Add a live marker and draggable scale

- The Counter Chart fragment now provides a right-axis drag surface and a pulse on the running endpoint; its average toggle is remembered by the chart controller.

### 2026-12-07 - Add Counter Chart controls

- Added a Counter-only Chart fragment with available time ranges, moving-average and Fit buttons, a resizable plot, and loading/error text. It appears above Balances in the shared inspector.

### 2026-12-04 - Move Counter format into Appearance

- Display format now appears beside Direction glow in Counter Appearance. The empty Counter Settings fragment was removed; its saved option and action behavior are unchanged.

### 2026-12-04 - Show only the plus for Counter Add

- Removed the visible Add counting balance text from the toolbar button. The translated action name remains in its accessible label and tooltip.

### 2026-12-04 - Align Counter table controls with Add-ons

- Added a plus glyph to Add counting balance, changed the row Delete control to the Add-ons × style, and kept the pencil beside its balance name. Delete confirmation and accessible target names remain in place.

### 2026-12-04 - Remove Counter balance hint

- Removed the explanatory sentence above the balance table. Add and the table controls remain in place.

### 2026-12-04 - Put Counter glow in Appearance

- Moved Direction glow from Counter Details into its Appearance card and removed the Counter Details fragment. The same app-wide setting and save method remain in use.

### 2026-12-04 - Simplify Counter controls

- Removed the redundant counting hint from the Counter view and placed Reset with the inspector utility actions. The display-format choice and action behavior remain the same.

### 2026-12-03 - Keep the balance table in view

- The Counter table no longer needs horizontal scrolling at narrow Settings widths. Long names, values, and translated labels fit or visually clip while their full text remains available. No operator action is required.

### 2026-12-03 - Add management cards for balances and tasks

- Counter balances now appear in an editable table with Select and Delete per row. Todo's task list and archive moved into a separate Tasks card. Shared settings controls and native data paths are unchanged; no operator action is required.

### 2026-12-03 - Manage Counter balances in the inspector

- Added selection, rename, Add, and confirmed Delete controls to the Counter fragment. The format selector applies to all balances and Reset still has its own confirmation.

### 2026-12-03 - Add Counter format control

- The selected Counter inspector now offers hours/minutes/seconds or days/hours/minutes. Choosing a format changes the clock text without resetting the balance; Reset keeps its confirmation.


### 2026-12-01 - Fit localized rail member names

- The shared Settings rail member marks its name for bounded automatic font sizing. Full names remain in the existing button tooltip and accessibility text when a later translation is too long for the rail.

### 2026-11-29 - Add icon and removal controls to rail members

- Each configured row now shows its registered vector icon and a labeled Remove button beside larger drag and switch targets. The Add catalog moved to the wider middle pane, leaving the rail to manage configured rows. No saved view data changed.

### 2026-11-29 - Select rail rows for one inspector

- Compact Settings rows now select a single middle editor while keeping member switches and drag handles in the right rail. Timer and Progress use the inspector's shared Details action instead of duplicate fragment buttons. The former Add-ons preview fragment and extra Todo horizon hint were removed; the desktop clock and Todo panel retain their displays. No saved data changes.

### 2026-11-28 - Compose Todo into a side panel

- The Todo fragment now supports the dedicated panel page and uses its glass surface for both modifier-only and persistent display. Long lists scroll inside screen bounds.

### 2026-11-25 - Revise Todo controls

- Added undo and per-task Delete to Settings and archive, made the archive disclosure close on a second click, and replaced the native modifier checkbox with the shared switch treatment. The clock list no longer shows a heading or scrollbar.

### 2026-11-25 - Add Todo List

- Added standalone Todo clock and Settings fragments, a preview summary, and a shared modifier-only switch on every add-on card. Runtime task text remains bound as text.

### 2026-11-17 - Keep the Combined group switch binary

- The paired Settings card now shows Combined on whenever either member is enabled, with no middle thumb position. Each member still has its own switch; the clock and preview row fragments are unchanged.

### 2026-11-17 - Show both member switches in a combined card

- Both Settings member panels now expose their own enable switch beside the Combined control. The group control shows a mixed state when only one member is on. The clock and preview fragments still render visible members through the shared row layout.

### 2026-11-17 - Key static fragment labels

- Date, Region, and settings-row fragments now identify static translations explicitly, so English copy edits do not redirect their localized labels. No saved add-on data changes.

### 2026-11-17 - Tighten Counter glow around text

- Counter's clock and preview classes now use 4px/8px blur distances, bringing the colored glow closer to the smaller digits. The shared Ctrl-held clock keeps its 10px/20px distances.

### 2026-11-17 - Keep Counter glow visible in built views

- The clock and preview Counter selectors now outrank the base clock text shadow, and their glow uses lighter blue/red shades. The previous selector lost to `.addon-line` in the production CSS, hiding the glow at every intensity.

### 2026-11-17 - Add Counter glow slider

- Counter's shared Details modal now has a Direction glow slider from 0% to 100%, opened only from the Add Add-on catalog. The clock and Settings preview apply the selected app-wide text glow on Counter's own glyphs, including in combined rows; older settings default to 50%.

### 2026-11-17 - Glow Counter text for active direction

- The clock row and Settings preview now show a blue or red Counter glyph glow while it counts up or down. It uses the clock's Ctrl shadow opacities at default intensity with a tighter blur, stays on Counter's member when paired, and disappears on Stop.

### 2026-11-12 - Add Counter controls and reset confirmation

- The Settings Counter editor shows a Reset button with a confirmation dialog; its clock row uses signed-state color and a spoken label. The clock menu shows Count up, Count down, and Stop, without Reset.

## Latest update

### 2026-11-10 - Add Timer preset details

- The Timer editor opens a countdown preset Details dialog and permits mode selection while running. The Settings confirmation and menu disclosures let users reset through a deliberate choice; static fragments and text bindings remain in use.

### 2026-11-09 - Show countries in Region results

- Region results now show city and localized country above the exact zone ID. Country-name queries work without changing the saved IANA ID, and non-Region rows no longer mount the picker.

### 2026-11-09 - Add searchable Region menu

- Replaced the Region clock's full-ID select with a city-search combobox and scrollable results. Pointer and keyboard selection use the existing option editor and preserve saved IANA IDs.

### 2026-11-09 - Share combined-card Edit and fix divider

- A paired card now has one Edit/Done button for both detail panels. Stretching the grid members prevents the center line from ending early when the left editor is taller. Single cards retain their own Edit/Done control.

### 2026-11-09 - Show combined cards and rows

- Settings shows two member editors inside one card with a shared size and switch. The desktop clock and live preview show the members side by side at their retained size ratio. No dynamic HTML or new type fragment was added.
- The Settings card now also presents the two members and their individual editors in left/right columns, with compact controls and a vertical divider.

### 2026-11-08 - Keep Progress Details inside its modal

- The Progress detail fragment has its own content block; the shared footer no longer lays that block out horizontally. Catalog cards place Add left and Details right.

## Earlier updates

### 2026-11-08 - Add a shared Progress Details fragment

- The Progress instance and catalog use Details buttons to open one registered fragment for presets and warning preference. The catalog reserves the detail slot on every card to align Add buttons.


## Added

### 2026-11-07 - Create this folder's documentation

- Added architecture, workflow, changelog, and backlog documents for bundled add-on views.

## Changed

### 2026-11-08 - Link Progress details to shared presets

- Countdown-mode Progress details now expose the same shared preset editor as the Progress catalog card. No per-instance preset data is created.

### 2026-11-08 - Keep view composition with the add-on host

- The Vite fragment helper now lives in the parent `src/addons/` folder. The composed markup and runtime rendering behavior are unchanged; the shared reactive host supplies action labels to these views.

### 2026-11-07 - Compose add-on rows from local fragments

- Shared clock and preview rows plus four type-specific Settings controls now come from local fragments inserted before Alpine starts. The visible add-on order and existing controls remain; no saved data or user action changes. Runtime HTML injection is not used.

### 2026-12-21 - Todo display choices

- Removed Todo manual-order controls, added project sort and on-top project/sort selects, and removed empty metadata space.

### 2026-12-21 - Correct Todo display

- Removed the on-top week field and helper copy; moved Details directly below the task title in Todo Tasks.

### 2026-12-21 - Show Todo descriptions

- Added the saved description to Todo Tasks Details.

### 2026-12-21 - Simplify expanded Todo rows

- Replaced the labelled Details stack with plain description text and a compact Created/priority line, preserving optional completed time and tags.
