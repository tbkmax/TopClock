# Settings page changelog

### 2026-12-23 - Give Counter a split Controls workbench

- Moved Counter Chart and Counting balances into one Controls page beside each other at full width, stacking them when narrow. Added icon-only count actions and a smaller separated red Reset that retains the existing confirmation. Behavior and Appearance now appear on Counter Settings; native commands and saved fields are unchanged.

### 2026-12-23 - Put Timer presets in Settings

- Moved countdown presets and both Timer reset-warning switches from the Details dialog into a separate foldable Countdown presets card on Timer Settings. The card remains countdown-only, uses a concise empty state without a helper sentence, and Timer Controls no longer shows a Details button. Preset and warning saves, Progress Details, and native Timer actions retain their routes.

### 2026-12-23 - Give Timer and Todo shared child-page tabs

- Timer Controls now occupies the flat first page while preserving its mode selector, duration wheel, live face, actions, and Details. Timer Appearance is on its Settings tab. Todo's second tab is labeled Settings and retains its On-top Display and Appearance cards. Both pages use one transient tab state; native settings and Timer commands are unchanged.

### 2026-12-23 - Keep Todo deletion visible while scrolling

- Task deletion now opens in the same window-level dialog layer as other Todo actions. It stays visible for long lists, retains the recurring-task scope choice, and supports Cancel, Escape, and focus return. No saved setting or Todo command changed.

### 2026-12-23 - Adapt Settings to proportional native resizing

- Settings now uses the existing scrolling panels and responsive widths as its native window resizes at a fixed ratio. No page command or saved setting changed. Live layout checks at the narrowest size and in translated pages remain open.

### 2026-12-23 - Configure clock and Todo backgrounds

- Added an off-by-default clock background switch and transparency slider, plus an independent Todo On-top Display background slider. Existing settings save and rollback behavior remains in use; no user action is required.

### 2026-12-20 - Simplify Todo toolbar and align completion circles

- Replaced the dated-task controls with Sort and Add beside Search, labeled the project action + Project, and aligned completion circles with task titles.

### 2026-12-20 - Align Todo search and widen task spacing

- Placed search, due filter, and Due only on one row while keeping project tabs and the Sort/Add controls.
- Increased task-row spacing to the documented grid and removed the sidebar's horizontal scrollbar.


### 2026-12-20 - Give installed add-ons their own pages

- Kept the existing Add-ons rail and catalog on a full-width overview and added icon-led sidebar children for configured instances.
- Opened each existing inspector from its rail row or sidebar child; separated Todo Tasks from On-top display and widened its task list.


### 2026-12-20 - Use shared dropdowns in Settings

- Replaced the visible native select menus with the shared floating dropdown presentation across Settings. Existing selection and save handlers remain in place; Region search is unchanged.

### 2026-12-20 - Round slider tracks and align control spacing

- Rounded the filled and unfilled track ends on every Settings slider. Set the control target to 48px and aligned label, related control, and Combined rail action gaps to the spacing guide while retaining clear card insets.

### 2026-12-20 - Show slider values during interaction

- Clock and Add-ons sliders now show their values over the track while dragging or using the keyboard, then hide them at rest. A shared dark-and-yellow control gives the value room inside its card and respects reduced motion. Existing settings values and save behavior are unchanged.

### 2026-12-20 - Update Todo defaults and deletion choice

- Made newest-created the sort fallback in All and project views, preserving explicit saved choices, and matched the delete-project checkbox to the editor.

### 2026-12-20 - Separate Todo Tasks groups

- Replaced the uniform Tasks gap with larger, relationship-based spacing between navigation, search, filters, results, and archive actions.

### 2026-12-20 - Align Todo inspector spacing

- Regularized Todo section, task row, Add control, and horizon spacing in Settings while preserving the inset focus outline.

### 2026-12-13 - Keep Todo weeks focus visible

- Inset the Todo options control so its yellow focus outline is not clipped by the inspector reveal body.

### 2026-12-13 - Centralize Todo management dialogs

- Moved project edit/delete and tag management to Settings-root dialogs, preserved the No project group under All, and allowed per-project manual reorder from All.

### 2026-12-13 - Move project creation into a dialog

- Added a Settings-root project creation dialog and preserved focus on open and close. Todo selectors use the shared floating menu while retaining native select values.

### 2026-12-13 - Refine Todo list UI

- Added Settings-root Todo transfer dialog and focus handling; added opt-in readable wrapping and global Todo search/archive flow.

### 2026-12-13 - Restore Settings startup after Todo integration

- Composed Todo methods by property descriptor so computed getters wait for initialized Settings state. This fixes the blank Settings window caused by an early `todoSort` exception and adds a regression test for the entry point.

### 2026-12-13 - Improve Todo List

- `settings-todo.js` owns Todo Settings interactions and pure query selection. Each project has a persisted sort choice in webview local storage; manual order itself persists in SQLite. Project deletion defaults to retaining completed tasks under No project, and transfer defaults to moving connected tasks.

### 2026-12-12 - Enter Timer duration directly

- Added a transient, focused input for each Timer wheel center value so larger durations can be entered without repeated clicks. The existing save queue persists only validated seconds.

### 2026-12-12 - Refine Timer control states and dialogs

- The countdown wheel and live face now alternate instead of stacking. Details is countdown-only, and the mode reset dialog uses the shared switch style for “Don't show again.” The native Timer action and Settings save routes remain in use.

### 2026-12-12 - Show Timer Controls in the inspector

- The Timer card now uses the definition's Controls title, live countdown face, and icon actions in its registered fragment. The shared text action row still serves other add-ons and keeps Timer Details accessible.

### 2026-12-12 - Add inspector bulk fold controls

- Added icon-only Expand all and Fold all buttons at the top right of each selected add-on inspector. Both use the existing per-instance remembered state and slide animation; no native setting changes are required.

### 2026-12-12 - Fold Add-ons inspector sections

- Chart, management, Controls or Settings, Behavior, and Appearance sections now slide open and closed independently. Each add-on instance remembers its folded sections when Settings reopens; new instances start fully open. No native settings migration or user action is required.

### 2026-12-12 - Reset Away detection preferences

- Reused the AFK draft defaults for the card reset action and removed the final setting-row divider.

### 2026-12-12 - Remove AFK helper text

- The Counter Behavior card now contains only labeled controls; longer guidance moved to the Counter feature guide.

### 2026-12-12 - Separate Counter AFK settings

- Added a Behavior card using DESIGN.md setting rows and switches, including the default-on return choice. The inbox now explains the active choice.

### 2026-12-12 - Edit the Counter response window

- Counter Appearance now saves the grace duration beside idle minutes; the inbox renders its translated value.

### 2026-12-12 - Edit Counter AFK and label its alerts

- Added AFK controls and a translated Counter inbox source. No operator action is required.

### 2026-12-11 - Center bell and clear notification inbox

- Centered the sidebar bell and removed its top divider. Added a translated Clear all action with confirmation; the native command clears full history and queued snoozes rather than only the loaded cards.

### 2026-12-11 - Match notification preferences to Clock controls

- Reused Clock category cards, divided horizontal rows, selects, and accessible switch buttons for Notifications preferences. Kept the existing preference fields and save behavior.

### 2026-12-11 - Explain Timer Delete scope

- The Timer card's Delete icon now names its broad effect in the accessible label and tooltip: it cancels all Timer snoozes. Inbox cards remain static while the floating popup pulses.

### 2026-12-11 - Enlarge and simplify notification inbox

- Enlarged notification text and action targets, removed read/unread groups and symbols within the page, and left only Acknowledge and Delete on each record. The sidebar badge remains outside the page; Acknowledge marks the record read while Delete removes it.

### 2026-12-11 - Restore Settings startup after notification inbox

- Moved notification list getters onto the Settings Alpine component so spreading the notification method module no longer evaluates them before component state exists. The Clock panel and sidebar controls now initialize normally; a focused frontend test covers this construction path.


### 2026-12-07 - Add live Counter quote and cursor

- The Chart card now offers Auto plus fixed 10/50/200-day choices, shows current balance and local-midnight change/percentage, and draws a vertical cursor with time-aligned balance and average values.

### 2026-12-07 - Choose one fixed Counter average

- Replaced the moving-average on/off button with one compact Off/Short/Middle/Long selector. Its fixed windows calculate from full history independently of the visible time range.

### 2026-12-07 - Remember and animate Counter Chart interaction

- Remembered moving-average visibility outside saved Settings, enabled right-scale dragging and double-click auto-fit, and added a pulse at the running endpoint.

### 2026-12-07 - Put a live Chart above Counter Balances

- Added a reusable optional inspector card for Counter history with range, moving-average, and Fit controls. It reads the existing SQLite runs through a new read-only command and does not change Settings persistence or Counter actions.

### 2026-12-07 - Remove redundant Mouse palette None choice

- The palette key selector now offers only Ctrl, Alt, and Shift. A disabled placeholder lets older profiles with an empty key choose a valid binding; General remains the on/off control.

### 2026-12-07 - Clarify disabled palette and share titlebar style

- Show an off-state hint beside Mouse palette key and import the shared titlebar stylesheet. Key selection and the separate General enable switch keep their existing save behavior.

### 2026-12-07 - Replay the live tutorial from General

- Added a translated Replay tutorial control. Pending Settings edits finish saving before the guide opens; failed saves keep the current Settings view and error path. No operator action is required.

### 2026-12-07 - Choose interaction activation in Shortcuts

- Added three activation choices to the Interaction card for Ctrl, Alt, and Shift. Immediate is the default; Brief hold activates at once near the clock and after 250 ms elsewhere. The visible selector uses concise names without explanatory subtext or timing text. The choice saves through the existing Settings queue.

### 2026-12-04 - Put Appearance last for every add-on

- The selected inspector now places Appearance below the management and Settings cards. Counter Display format moved beside Direction glow in Appearance; Counter Controls keeps its count and Reset buttons. Saved values and commands are unchanged.

### 2026-12-04 - Reduce Counter Add to an icon

- The Balances toolbar now shows only a square + control; its translated accessible name and tooltip retain the full action text.

### 2026-12-04 - Match Counter balance controls to the Add-ons rail

- Styled Add counting balance with a plus, changed row Delete to the rail's × treatment, and placed the pencil immediately after each name. Confirmation and the edit workflow are unchanged.

### 2026-12-04 - Simplify the Counter Balances toolbar

- Removed the helper paragraph and kept Add aligned above the table at all Settings widths. No balance action or saved setting changed.

### 2026-12-04 - Show Counter glow directly in Appearance

- The selected Counter's Appearance card now contains Direction glow. Counter's Details button and modal were removed; the slider still saves the same app-wide setting.

### 2026-12-04 - Group Counter controls

- Renamed the Counter options card heading to Controls, grouped its three count actions, and placed Details and Reset together as lower-emphasis utilities. Reset retains its confirmation; no Counter data or settings format changed.

### 2026-12-03 - Fit Counter balances within the card

- The balance table now keeps its columns inside the Settings card at narrow widths. Long read-only labels shrink to a readable floor and expose their full text on hover or to assistive technology; the name editor retains the full value. No operator action is required.

### 2026-12-03 - Separate add-on content from options

- The selected Counter inspector now shows a balance table in its own card, and Todo shows active and archived tasks in a Tasks card. Appearance and ordinary options remain in their shared cards. No settings migration or operator action is required.

### 2026-12-03 - Manage named Counter balances

- Added selected-balance naming and add/select/delete actions to the Counter inspector. Reset now targets the balance selected when confirmation opened. Settings recovery reads the collection payload.

### 2026-12-01 - Show a live clock in the Add-ons rail

- Replaced the Add-ons rail's word-only clock divider and above/below headings with a clock showing current time. Empty placement cards were removed after review; the clock edge highlights the chosen side during drag, and its accessible name includes the time. The desktop clock and saved settings are unchanged. No operator action is required.

### 2026-12-01 - Fit translated sidebar tabs

- Gave sidebar labels more room between the glyph and arrow, then applied the existing bounded text fitter to all four tab names. Labels stay on one line, and full translations remain in tab tooltips if a future language reaches the font-size floor. Tab navigation and update badge behavior are unchanged.

### 2026-12-01 - Fit translated Add-ons names

- Widened the Add-ons rail, moved Split beside Shared size, and added a reusable measured font-size directive for member and Combined labels. Names stay on one line and only shrink when needed; unusually long future translations stop at a readable floor with the full name in a tooltip. The pair and member switches retain their shared alignment.

### 2026-12-01 - Align Add-ons switches

- The Appearance modifier switch now shares the option controls' left label and right switch edges. Combined and member rail switches share column widths, including the Split and Remove action slots. Add-on state and save behavior are unchanged.

### 2026-12-01 - Follow added add-ons in Shortcuts

- Timer shortcut rows now appear only while Timer is in the Add-ons list, regardless of its switch state. The enable-Timer helper sentence is removed; while Timer is off, its controls remain disabled and native shortcuts inactive. The shared action metadata supports filtering later add-on shortcut rows by kind.

### 2026-12-01 - Regularize shortcut and Clock row spacing

- Shortcut card columns move from the 32px to the 24px spacing step. A shared gap makes the space between Quit TopClock and Timer Start / Stop match the other neighboring shortcut cards.
- Clock Time, Appearance, and Visibility rows now have 16px vertical padding so their controls sit farther from divider lines. Saved settings and actions are unchanged.

### 2026-12-01 - Put shortcut controls on one row

- Interaction and System shortcut cards now use one horizontal alignment: name at left, selector or key combination in the middle, and System switches and actions at right. Narrow layouts can wrap without changing shortcut behavior or saved bindings.

### 2026-11-30 - Align shortcut keys in the middle

- Each System shortcut now shows its key combination in a middle column beside the name, away from the Change/Clear buttons. Its switch and buttons remain on a separate lower line; shortcut behavior and saved bindings are unchanged.

### 2026-11-30 - Separate add-on fields and shorten the pair slider

- Add-on Settings fields now follow one vertical layout across types. Progress mode, bar controls, percentage, and date fields have clearer gaps between related groups; the selected inspector's Text size slider also uses its intended width.
- The Combined add-ons Shared size slider no longer stretches across its entire rail card. Its saved range and drag behavior are unchanged.

### 2026-11-30 - Give Add-ons and Shortcuts more room

- The selected Add-on inspector now groups shared appearance controls and each kind's settings in separate padded cards. The long divider rules around those controls are gone, and fields, sliders, and action buttons have more vertical space. The Add-ons rail is wider, with fuller rows and larger gaps while retaining its order, drag handles, switches, pair controls, and Add action.
- Interaction and System shortcuts retain their category cards; each shortcut now has its own filled inner block with space between its title and controls. Existing commands, saved fields, and shortcut behavior are unchanged.

### 2026-11-30 - Separate preference categories into cards

- Clock, Shortcuts, and General categories now have distinct dark surfaces, borders, and more inner spacing. Interaction and System shortcuts are separate cards; action rows have more room and a divider between app and Timer controls. Existing controls and persistence behavior are unchanged.

### 2026-11-29 - Use the fixed width across preference pages

- Clock, Shortcuts, and General now use roomier groups with restrained yellow, blue, and green section markers. Clock and General use two columns. Redundant gray descriptions and the Clock preview card are gone; desktop clock draft updates remain immediate. The Settings ticker now only refreshes Todo age and archive state. Saved fields and native commands are unchanged.

### 2026-11-29 - Give Add-ons a roomier fixed workspace

- Settings keeps its 1280 × 700 configured size without user resizing. Add opens a two-column, icon-led catalog in the middle pane; each rail member now has Remove beside larger drag, selection, and switch targets. Paired controls and vertical spacing are less compressed. Existing add-on settings and actions are unchanged.

### 2026-11-29 - Open add-on details beside layout

- Enlarged the resizable Settings workspace and moved each add-on's existing editor to a selected middle inspector. The right rail keeps add, order, pair, and visibility controls; the separate Add-ons preview is gone. Clock, Shortcuts, and General retain their controls with readable content widths. No saved setting changes or migration are needed.

### 2026-11-25 - Refine Todo Settings

- Added undo and confirmed single-task deletion to active and archived Todo rows. The archive now toggles closed, the week field matches other dark numeric inputs, and the modifier-only control uses the shared switch appearance.

### 2026-11-25 - Add Todo List

- Added Todo Settings controls and a per-add-on modifier-only switch. Todo content uses native SQLite commands and events, while appearance preferences continue through the existing settings save path.

### Changed

#### 2026-11-19 - Add Clock visibility controls

- Added baseline transparency, hourly display, and optional half-hour display controls to the Clock tab. The preview shows the chosen baseline transparency; the desktop schedule does not blank the styling preview. Existing save and failed-save recovery paths are reused.

#### 2026-11-19 - Warn before destructive Counter Reset

- The existing confirmation modal now states that Reset deletes the saved balance and all Counter history. Cancel and Confirm controls are unchanged; no settings migration is needed.

#### 2026-11-17 - Use two states for the Combined control

- A pair with one enabled member now shows the Combined switch as on. Clicking it turns both off, and clicking it again turns both on. The two member switches remain independent and no saved field changes.

#### 2026-11-17 - Add independent combined-member switches

- The Add-ons card now shows three controls for a pair: two member switches and a Combined control. The latter turns both off when both are on, and both on otherwise. Mixed state is visible, and the preview keeps the one visible member centered at the pair's shared scale. No settings migration is needed.

#### 2026-11-17 - Group Settings code and explicit native hooks

- Created this folder and its `doc/` folder, moved the Settings page modules here, and separated native event registration, failed-save session readback, and preview rendering from the page coordinator. The Settings page still uses the same commands, saved fields, and preview behavior. No operator action is required.
### 2026-12-11 - Replace sidebar status with notification inbox

- Added the bell entry, unread and read cards, a compact add-on badge, icon state actions, a settings panel, and a Timer test action. Preference changes use the existing saved Settings flow; history is read from native storage.

### 2026-12-12 - Split Settings panel source

- Notifications, Clock, Add-ons, Shortcuts, and General now have separate source fragments compiled into one Settings page. Runtime tab behavior and saved preferences are unchanged; no user action is required.

### 2026-12-21 - Todo display choices

- Removed manual ordering controls and added project sort to Todo Tasks.

### 2026-12-21 - Soften Todo Tasks text

- Applied the approved dark Todo list surface and neutral text hierarchy inside Settings, including active, archived, and completed rows.

### 2026-12-21 - Correct Todo display

- Closed the remaining title-to-Details gap in project tabs by moving the disclosure into the title column.

### 2026-12-21 - Show Todo descriptions

- Preserved description line breaks in Todo Tasks Details.

### 2026-12-21 - Use compact Todo Details

- Applied the selected no-divider Details layout inside Settings Todo Tasks.
