# Frontend changelog

### 2026-12-23 - Combine Counter Controls

- Counter now opens a split Controls workbench with Chart and Counting balances together, icon count actions, and a smaller red Reset that still requires confirmation. Behavior and Appearance remain on Settings; saved fields and native commands are unchanged.

### 2026-12-23 - Allow proportional Settings window resizing

- Settings can now resize from its native edges and corners. Existing page breakpoints, scrolling, and text fitting handle the resulting widths; no frontend command or saved field changed. A live WebView layout check remains open.

### 2026-12-13 - Improve Todo List

- The frontend keeps Todo task state in the shared add-on snapshot. Settings, the editor, and the clock panel consume the same native Todo events, while the notification popup and inbox consume shared notice events.

### 2026-12-12 - Group frontend page owners

- Clock, menu, notification, and Todo window modules now live with their page styles. Reused UI helpers have a shared folder. The same eight windows build and no settings migration or user action is required.

### 2026-12-12 - Organize window pages and Settings panels

- Window entries now build from `windows/`, and Settings panels have separate source files. The assembled UI and saved settings behavior remain the same; no user action is required.

### 2026-12-12 - Show detected return before closing

- The Counter question now transforms into a result with a check mark before it disappears. Reduced-motion preference keeps the result readable without movement.

### 2026-12-12 - Refine Counter AFK notification

- Removed internal popup scrolling, made the reveal and edge pulse visible, and added copy for both return choices.

### 2026-12-12 - Follow the saved Counter prompt duration

- The popup countdown and translated text now follow the Counter grace setting, including changes during an open prompt.

### 2026-12-12 - Show Counter AFK question

- Added a five-minute Counter popup and Settings controls. No operator action is required.

### 2026-12-11 - Move pulse to the floating card

- Applied the expanding two-ring pulse to the entire floating notification card rather than its Timer icon. The Settings inbox remains static, and reduced-motion preference disables the card pulse.

### 2026-12-11 - Pulse the notification icon and allow direct actions

- Added a two-ring pulse to the Timer icon, with reduced-motion support, and enabled Snooze and Stop without the interaction modifier. The larger translucent card and slide reveal remain.

### 2026-12-11 - Attach notification surface to clocks

- Replaced the opaque popup card with a larger translucent Todo-style surface and slide transition. Timer actions require the configured interaction key, and the popup no longer has a close button. Notification inbox cards are larger and show only Acknowledge and Delete.

### 2026-12-07 - Add a live quote and chart cursor

- Restored the former adaptive average as Auto, added a current-balance quote and local-midnight change/percentage, and added a vertical chart cursor with synchronized balance and average values. The small daily figures use the design palette's green/red accents.

### 2026-12-07 - Keep Counter averages consistent across ranges

- Replaced the adaptive average with one selectable fixed 10/50/200-day term. The selected line uses full prior history and remains consistent while changing the visible range; a compact selector replaces the toggle without changing native persistence.

### 2026-12-07 - Make the Counter Chart feel live

- Remembered the moving-average display choice outside saved Counter settings, added manual right-scale dragging with auto-fit reset, and pulsed the running endpoint.

### 2026-12-07 - Add a live Counter history chart

- Added a Chart.js graph card above Counter Balances with available time ranges, drag and wheel navigation, Fit, and an optional time-weighted moving average. The clock display, saved settings, and native input behavior are unchanged.

### 2026-12-07 - Share the Settings and guide titlebar style

- Extracted the existing Settings titlebar rules into `window-titlebar.css` so both windows use one maintained style without changing the Settings controls.

### 2026-12-07 - Add live first-run guide

- Bundled a dedicated tutorial page and small action reports from the clock and menu. The guide exercises real controls and can be replayed from General. The normal controls and saved add-ons remain user-owned; no operator action is required.

### 2026-12-07 - Follow native interaction activation state

- The clock no longer locally marks the configured modifier active on keydown before the native mode decision. Clock and Todo panel action guards now name their effective interaction state; the existing event name and click actions remain compatible across Immediate, Brief hold, and Near clock modes.

### 2026-12-04 - Place add-on Appearance last

- Appearance now follows management and Settings for every selected add-on. Counter's Display format moved beside Direction glow in Appearance, with its Controls actions unchanged.

### 2026-12-04 - Show Counter glow in Appearance

- Moved the existing Direction glow slider into the selected Counter's Appearance card and removed Counter Details from the inspector and catalog. The saved setting and clock effect are unchanged.

### 2026-12-03 - Give add-on collections separate cards

- Counter balances now use a table card and Todo tasks use a Tasks card in Settings. Both retain their existing native stores and shared appearance controls; no migration or operator action is required.

### 2026-12-03 - Select named Counter balances

- Settings can manage named balances inside the single Counter add-on. Clock display remains numeric and uses one shared manual format. Native collection events keep WebViews on the selected balance.

### 2026-12-03 - Select Counter display format

- Counter now keeps hours/minutes/seconds by default at every duration, including 100 and 1,000 hours. Its Add-ons inspector can instead show days/hours/minutes. New and older empty Counter options use the hours default; balance and history are unchanged. The existing clock window resize accommodates wider values. Downgrading after selecting days can make an older build reject the Counter option and remove configured add-ons if it saves settings.


### 2026-12-01 - Show a live clock in the Add-ons rail

- The Settings rail now shows the current time without visible above/below headings or empty-side cards. Drag highlighting continues to indicate the chosen side, and the desktop clock remains the full settings display. No operator action is required.

### 2026-12-01 - Fit Settings sidebar names

- Reused the bounded Add-ons text fitter for the four translated Settings tabs and reclaimed space inside each sidebar button. Long labels stay on one line with a full-name tooltip; tab selection is unchanged.

### 2026-12-01 - Fit Add-ons rail names

- Gave the Add-ons rail more name space, moved Split beside Shared size, and fitted translated member and Combined labels to one line with a reusable Settings directive. Very long future names retain their full tooltip at the font-size floor.

### 2026-12-01 - Align Add-ons controls

- The Add-ons inspector places its shared modifier switch on the same control edge as type-specific switches. The Combined rail header and member rows now align their switches through shared column widths. No add-on setting or native contract changed.

### 2026-12-01 - Show shortcuts for added add-ons

- The Shortcuts page now shows Timer bindings only when Timer is added, including when it is switched off. The old enable-Timer prompt is gone; disabled Timer bindings still cannot be edited or used until Timer is enabled. No settings migration is needed.

### 2026-11-30 - Give Settings categories distinct surfaces

- Clock, Shortcuts, and General now show bordered category cards with more spacing between controls. Shortcuts separates Interaction from System shortcuts and gives the app and Timer action rows a divider. No saved data or native behavior changed.

### 2026-11-29 - Redesign wide Settings tabs

- Reorganized Clock, Shortcuts, and General for the fixed Settings width, removed the Clock preview card and helper copy, and added colored group markers. The desktop clock still receives immediate settings drafts; a visibility-aware ticker still ages Todo rows. Added bundled translations for the new Clock group headings.

### 2026-11-29 - Separate Add discovery from layout controls

- Add now opens a two-column icon catalog in the middle pane. The right rail gained per-member Remove, larger control targets, and more space around paired rows. Each bundled add-on must provide a vector icon path; the same icon appears in its rail row. No saved settings or clock display format changed.

### 2026-11-29 - Give Add-ons a selected detail workspace

- Add-ons now shows one selected editor in a wider middle area while its right rail retains ordering, pairing, visibility, and adding. The duplicate desktop-layout preview and its periodic rendering path were removed. Clock, Shortcuts, and General keep their behavior with bounded readable content widths. No serialized setting changes or migration are needed.

### 2026-11-28 - Keep Todo shadow inside its window

- Shared the menu's bounded shadow with Todo, preventing its longer blur from reaching the transparent WebView edge. Made only Todo's detail card opaque charcoal; the outer black glass remains translucent.

### 2026-11-28 - Restore Todo slot placement and task clicks

- The panel surface now accepts pointer input for task details and completion. The clock reports adjacent row edges so the panel stays at its above/below slot when space is clear.

### 2026-11-28 - Render Todo in a following panel

- Added a sixth Vite page for Todo, pre-rendered while hidden and revealed with a dropdown transition after native sizing. The clock reports Todo's configured row slot without including Todo in its own size.
- Clock digit drags now serialize moves and save the final position. Settled unmodified layout moves update the stored window offset; add-on rows cannot start a drag.

### 2026-11-28 - Start clock drags from digits only

- Holding Ctrl and dragging an add-on no longer moves the clock. Dragging the clock digits still repositions it; add-on clicks retain their own actions.

### 2026-11-28 - Keep menu shadows inside their window

- The clock submenu now reserves the same measured paint space as other shadowed popup surfaces, preventing its blurred edge from being cut by the transparent window. No saved setting or action changes; live edge checks remain open.

### 2026-11-25 - Refine Todo clock and editor

- Todo rows can be marked not done again. The clock panel grows with task text, reduces very long names, and replaces excess rows with a Settings link without a scrollbar or heading. The editor form now fits its default window height and styles its scrollbar when extra fields require it.

### 2026-11-25 - Add Todo List

- Added a focused Todo editor page, clock list interactions, and shared modifier-only add-on visibility. Task data is received from native events; existing clock positioning and click-through rules remain.

### 2026-11-19 - Add clock visibility policy

- Clock and add-ons now share baseline transparency and an optional one-minute hourly or half-hourly display schedule. Holding the Interaction Modifier reveals them fully; proximity fade remains available. Menu, palette, native window lifecycle, and click-through are unchanged.

### 2026-11-19 - Explain destructive Counter Reset

- The Settings confirmation now warns in all four supported languages that Reset removes the saved balance and Counter history. The action remains Settings-only and still requires confirmation.

### 2026-11-19 - Keep running Counter display stable across wall-clock changes

- Counter snapshots now get a local monotonic display anchor, and actions carry a unique ID to the native database. The visible format, colors, controls, and click-through behavior remain unchanged. No user action is required.

### 2026-11-17 - Refine Combined control and palette labels

- The Combined control now stays visually on when either paired member is on; clicking it turns both off, and the next click turns both on. The palette uses a short chain mark for paired sector labels and shows the full selected label in a readout bounded by the window, including long Japanese text. Saved settings and native input behavior are unchanged.

### 2026-11-17 - Switch combined add-ons independently

- Settings now offers one switch per paired member and a Combined control that turns both on or off. The clock menu and mouse palette list the members separately with a Combined mark. A lone visible member stays centered at the pair's shared size. Existing settings files need no migration; live Windows verification remains open.

### 2026-11-17 - Discover frontend tests automatically

- The frontend test command now runs Node's test discovery, including eight focused add-on files and future `*.test.js` files. The tests retain their original assertions; production behavior is unchanged.

### 2026-11-17 - Organize Settings and key static translations

- Created `src/settings/doc/` and `src/i18n/doc/` with the required folder documentation. Settings page files now share a folder, with native event hooks and failed-save session readback in focused modules. Bundled translations live apart from localization logic, and static markup uses explicit translation keys. Saved settings, command names, and the four page entry points remain compatible; no user action is required.

### 2026-11-17 - Bring Counter glow closer to the glyphs

- Counter now uses 4px/8px blur instead of 10px/20px while retaining the saved intensity and lighter direction colors. The shared rule still leaves the clock's Ctrl glow at 10px/20px.

### 2026-11-17 - Restore visible Counter text glow

- The Counter glow now wins over the base clock text shadow in production CSS and uses lighter blue/red tones. The previous glow rule was loaded before `.addon-line`, which hid it even at 100%. The clock's Ctrl glow and saved intensity setting are unchanged.

### 2026-11-17 - Add a Counter direction glow control

- Counter Details now offers an app-wide 0–100% Direction glow slider, accessible only from the Add Add-on catalog. Older settings use a 50% default, matching the clock's Ctrl text-glow brightness; 0% hides the colored glow. The clock and preview update from the same saved preference without changing Counter timing or click-through behavior.

### 2026-11-17 - Add a subtle Counter direction hint

- While Counter runs, the desktop clock and Settings preview show a blue glyph glow for counting up or red for counting down, independently of the balance's text color. It shares the clock's Ctrl text-shadow treatment; Stop removes it, and a combined row keeps it on Counter alone. No settings migration or user action is needed.

### 2026-11-16 - Place the mouse palette with global controls

- Moved the palette page and model to `src/palette/`; the menu still shares its choice model, and General and Shortcuts still own the controls. No saved settings change is required.

### 2026-11-16 - Fit palette names and close Settings from the palette

- Palette sector labels now scale to available space, preserving combined names such as Date+Counter. Selecting Settings while it is already visible calls its existing close method, including the pending-save flush; selecting it while hidden or minimized opens it.

### 2026-11-16 - Make palette release dismiss immediately

- The mouse palette page hides before awaiting a selected command, and the center hint now fits inside its circle. A failed command can briefly reopen the overlay with an error. The native monitor also hides on release and cancels on mouse clicks or Escape.

### 2026-11-16 - Add the mouse palette page

- General can enable an off-by-default mouse palette, while Shortcuts selects Alt, Ctrl, Shift, or None. Holding the key shows paged radial menu choices around the cursor; release runs a final choice, and center/outside release cancels. The palette reuses existing add-on actions, switches, and confirmation panel, so add-on state and settings files keep their prior behavior. Existing installations require no action.

### 2026-11-13 - Translate the Counter catalog description

- The Add Add-on catalog now shows a Counter description in English, Simplified Chinese, Traditional Chinese, and Japanese instead of the raw `addons.counterDescription` key. A catalog-wide translation check covers all registered add-on descriptions.

### 2026-11-13 - Show lighter Counter colors when stopped

- Positive balances now appear blue while running and light blue after Stop; negative balances remain red while running and become light red after Stop. The clock and Settings preview share the same colors. Zero still uses the configured text color, and saved Counter state is unchanged.

### 2026-11-12 - Reveal expanded menu rows after native resize

- Add-on, Timer, and Progress disclosure rows now wait for the menu window to finish resizing before fading in. Reduced-motion settings skip the fade. No new dependency or saved settings change is required.

### 2026-11-12 - Point Add-on disclosure down and hide resize scrollbar flash

- The Add-on disclosure now uses a downward arrow when collapsed. Expanding or changing a menu section clips overflow until the native menu finishes resizing, so a temporary scrollbar does not flash; scrolling returns when the final menu is taller than the display.

### 2026-11-12 - Keep second-level menu controls open

- The clock menu now expands **Add-on >** beneath the existing controls and shows the same switch styling as Settings for configured add-ons. Combined members share one switch. Mode, Set, and these switches keep the menu open after use; first-level actions still close it. No settings migration is required.

### 2026-11-12 - Show the full Add-ons catalog

- The Add add-on section now grows with all registered cards. The Settings page handles any vertical overflow, so the catalog no longer needs its own scrollbar. The two-column cards and add actions are unchanged.

### 2026-11-12 - Keep Counter minutes in day display

- Counter now shows `D:HH:MM` from 100 hours onward, retaining minutes after the format transition. Below 100 hours it still shows `H:MM:SS`, with hours naturally growing to two digits.

### 2026-11-12 - Show Counter seconds and permit pairing

- Counter now shows seconds in its hours/minutes format and can share a row with Date, Region clock, or Timer. At 100 hours it still switches to days/hours. The existing pair switch and scale apply without combining the members' timers or settings; no data migration is required.


### 2026-11-12 - Show a signed Counter add-on

- Counter can increase or decrease a saved time balance. The clock menu offers Count up, Count down, and Stop, while Settings asks before Reset. Positive and negative values use the design colors without a minus sign; the display switches to days and hours at 100 hours. Existing timers are unchanged, and older settings default to no Counter.

## Latest update

### 2026-11-12 - Restore Progress preset clicks in the clock menu

- Progress countdown times under Set are clickable again after the Timer submenu change. The Timer's selected Mode choice remains disabled. No settings migration or user action is required.

### 2026-11-10 - Control Timer from the clock menu

- Enabled Timer Start/Pause, Reset, Mode, and countdown Set controls in the clock menu. Mode changes can reset a running session after confirmation; Timer presets have their own Settings Details editor and warning preference. Settings and clocks refresh from native events. Older settings files receive default Timer presets without user action; an older build discards those new fields if it saves settings.

### 2026-11-09 - Search Region clocks by country

- Region search now covers country names and ISO country codes across the bundled IANA zone map, including `Japan`, `China`, and `Taiwan`; English and the selected Settings language both work. Results show city, country, and the IANA ID. Search data is local, and saved zone IDs do not change.

### 2026-11-09 - Search Region clocks by city

- Region clock editors now filter time zones while typing, so `taipei` finds `Asia/Taipei`. Arrow keys, Enter, Escape, and pointer selection work in the bounded results list. Saved zone IDs and the existing preview/save flow are unchanged.

### 2026-11-09 - Repair combined add-on editor layout

- A combined card now uses one Edit/Done button to show both member editors. The center divider stretches to the bottom of the taller editor, so opening either side leaves a continuous separator. No settings migration or user action is required.

### 2026-11-09 - Combine two add-ons in one row

- Date, Region clock and Timer cards can be paired, swapped, split, moved and switched together. Each member keeps its editor and size; a shared size scales the pair in the desktop clock and Settings preview. Progress bars remain separate. Existing add-ons need no migration.
- The combined Settings card places its two member panels left and right, matching the desktop layout. Horizontal drag targeting supports swapping the panels without accidental splits from short movements.

### 2026-11-09 - Size the clock menu to its actions

- Settings/Quit and other action-only menus now shrink to their visible labels and enabled shortcut badges. Progress rows and preset confirmation retain the wider layout; the native menu window follows the measured width. No settings migration or user action is required.

### 2026-11-08 - Repair the Add-ons Details layout

- Scoped modal button-row styling to the action footer, allowed Details content to stack and scroll, and placed catalog Add at the left edge with Details at the right. Native WebView screenshots confirm the repaired modal and card alignment.

## Earlier updates

### 2026-11-08 - Separate the clock menu and add generic Details

- Added a separate menu webview with display-edge fitting. The clock now sizes only to its own content through renamed `clock-layout.js`; menu actions, presets and confirmation live in `menu.js`. Progress names use white text and primary, secondary and preset controls have distinct styles. The Add-ons catalog and instance views use generic Details entry points for the shared Progress editor.


## Changed

### 2026-11-08 - Add Progress countdown clock-menu controls

- Enabled Progress countdown Start/Pause and Reset in compact per-instance menu rows. Set expands editable shared minute presets; selecting one resets and starts that instance, with a confirmation when progress exists and a saved dismissal that can be reversed in Settings. The existing clock anchor and click-through menu state remain in use.

### 2026-11-08 - Consolidate add-on source and reactive state

- Clock and Settings now use one add-on host per webview. Action descriptors, display calculations, and edit rules read the same reactive Timer and Progress sessions, removing duplicate page-side copies. Moved all add-on source, Progress styles, build composition, and add-on tests under `src/addons/`; deleted the old top-level import shims. Existing native commands, events, and saved settings require no migration.

### 2026-11-07 - Separate built-in add-on behavior and views

- Date, Region clock, Timer, and Progress now own their defaults, formatting, Settings rules, and available actions in individual modules. A shared controller routes existing clock, Settings, and menu actions; bundled static fragments compose the clock and Settings rows before Alpine starts. Existing saved options, native commands, and user controls remain compatible. No migration or user action is required.
- Progress calculations now live beside its definition in `addons/builtins/progress-display.js`, with `progress.js` retaining the previous import path.
- Added documentation for the new `addons/`, `addons/builtins/`, and `addons/views/` folders. Frontend tests and Vite build pass; native WebView input and layout checks remain in the backlog.

## Fixed

### 2026-11-08 - Refresh Progress Start/Pause labels

- Settings now reads reactive session fields when building Timer and Progress action labels. Starting or pausing one Progress countdown updates its own button immediately; the native action and saved session behavior are unchanged. A focused Alpine reactivity test covers separate Progress instances and native session events. No migration or user action is required.

### 2026-11-06 - Pause the hidden Settings preview

- Settings uses native window visibility and minimization to suspend its periodic preview, including event-triggered rendering, and resumes immediately on restore. Duplicate visibility notifications share one timer and stale responses cannot restart it. Regression tests cover repeated visibility changes and asynchronous response ordering.
- Verification passed with 24 frontend tests, the Vite production build, and three native WebView2 show/minimize/restore/close cycles. The original 1.0.1 hidden page continued updating; the patched hidden/minimized page held its preview stable and resumed on show. Full Store and prolonged-use acceptance remains in the backlog.

## Added

### 2026-11-06 - Weekday schedules for Progress time ranges

- Each time range can run on one or several weekdays, selected from visible controls in Settings. A range with no selected weekdays runs every day, including existing saved ranges. The clock and preview hide bars on unscheduled days; auto-hide follows the last range scheduled that day. No settings migration is required. Live Windows layout and interaction checks remain open.

### 2026-10-30 - Independent Progress countdown bars

- Each Progress instance can now run a countdown with its own Start/Pause and Reset controls and saved session. The bar fills from empty to full, pulses briefly at completion, and can be toggled by modifier-click on the clock. The numeric Timer is unchanged. Settings preview and desktop use the same progress, while percentages remain optional and off by default. Live Windows interaction verification remains open.

### 2026-10-30 - Repeatable date and daily-time progress bars

- Add-ons now offers multiple Progress instances. Each can show calendar-date progress or separate bars for up to eight daily time ranges, with phase colors, a brief completion pulse, and optional hide one minute after the last daily range. Settings previews the same bars. Existing settings need no migration; live Windows layout and interaction checks remain.

### 2026-10-29 - Check and install Store updates from Settings

- Store-installed builds now show **Check for updates** in General and change it to **Update** when Microsoft Store reports a published package. The action asks the Store to install it, while GitHub builds still only open a release page. No settings migration is required; Store-signed installation and update delivery still need live verification.

### 2026-10-29 - Chinese and Japanese language selection

- General now offers System default, English, Simplified Chinese, Traditional Chinese, and Japanese. Settings and clock menu labels switch immediately, and the Date add-on's short weekday follows the effective language in both preview and desktop clocks. Existing settings default to the Windows UI language. No user action is required.

## Changed

### 2026-11-06 - Show Progress periods in a week grid

- Settings now shows one compact row per time period and a weekday column for each day. Selecting a time row opens its time editor below the grid; day cells save directly. Adding a period chooses an available one-hour slot, and overlapping hours are allowed on separate weekdays. Existing saved periods stay valid. Native WebView layout and interaction checks remain open.

### 2026-10-30 - Drag add-ons around the clock block

- Configured add-ons now have drag handles for ordering. A clock block separates above and below stacks, so dropping across it also changes placement. The handles support Up and Down arrow keys for keyboard ordering. The old Up, Down, and position controls are removed from Edit. Existing add-on settings require no migration; native drag behavior still needs a live Windows check.

### 2026-10-30 - Put configured add-ons first in Settings

- The Add-ons tab now shows compact configured rows first. Each row opens its own settings on demand, while the add catalog and live layout preview use collapsible sections. The catalog scrolls within a limited height as types are added. Saved add-on settings and clock behavior are unchanged; no user action is required. Live Windows layout verification remains open.

### 2026-10-30 - Clarify Progress countdown controls and button contrast

- The Progress Minutes field now saves valid edits while typing when the countdown is stopped, then restores the last valid value on blur if needed. Once started, it stays locked through Pause until finish or Reset; the hint names that countdown instead of the numeric Timer. Primary action buttons keep dark text against their yellow hover background.

### 2026-10-30 - Simplify Progress bars and add size controls

- Progress now shows only bars by default. Each instance can optionally show percentages and can adjust bar length and thickness independently. The default length is slightly shorter; default thickness keeps the previous responsive size. Existing Progress instances use the new defaults without a settings migration. Live Windows layout checks remain.

### 2026-10-29 - Name the update source in General

- The update check and current-version message now identify GitHub Releases or Microsoft Store. Direct builds label their action **View GitHub release** to show that TopClock does not install the portable download. Launching the MSIX staging executable directly remains a direct build; no migration or user action is required.

### 2026-10-29 - Simplify Settings and keyboard navigation

- Settings now groups add-on, shortcut, update, and save behavior into focused JavaScript modules. Shortcut actions share one row template, and arrow keys plus Home and End navigate the four accessible Settings tabs. No operator action is required.

### 2026-10-29 - Group display controls in General

- General now puts display switches in their own section, separate from app behavior controls. Display labels omit the Windows `\\.\` prefix and space the display number for readability; display identities and saved choices are unchanged. No operator action is required.

## Fixed

### 2026-11-06 - Reserve menu shadow space and dismiss outside the clock

- The custom menu now reserves space around its shadow and appears after native resize. Stable layout measurements and a fixed clock inset prevent menu growth from recentering the clock; immediate hiding avoids a clipped closing transition.
- Outside pointer-down, native dismissal and focus-loss events close the menu; transparent padding is hit-tested against the actual menu. Open/close commands are ordered, and menu-item presses no longer start clock dragging.
- Frontend tests, build and mocked-native headless rendering passed. Live Windows cross-app, tray, mixed-DPI and persistence checks remain in the [backlog](backlog.md). No settings migration or user action is required.

### 2026-10-30 - Commit add-on moves after dragging

- The configured add-on card now follows the pointer from its handle and commits the indicated row or clock placement when released inside Settings. This replaces the drag preview that could move without moving the card. Existing settings need no migration; the native Windows gesture still needs a live check.

### 2026-10-29 - Restore clock preview after a failed Settings save

- If the latest Settings command fails, Settings checks the native saved state. A completed write remains accepted even if its event failed; otherwise Settings and every clock return to saved appearance and add-ons, and Settings reloads the native Timer session. No operator action is required.

### 2026-10-29 - Restore unrestricted clock placement

- Removed the display-edge limits added to Ctrl-drag and resize anchoring during multi-display support. Clocks can again be placed flush with or beyond an edge without being pushed back. No operator action is required.

## Added

### 2026-10-29 - Package-aware update and sign-in Settings

- General shows Microsoft Store update delivery for an MSIX process and hides GitHub installer checks and download actions. Direct builds retain their existing GitHub reminder. The sign-in switch reads Windows' current state after a change and reports a user-disabled task. No saved settings migration is required.

### 2026-10-29 - Reset visible clock positions

- Added a Reset positions button at the bottom of the Clock tab. It centers clocks currently shown on connected displays and reports failures in Settings. Displays switched off in General keep their saved positions. No operator action is required.

### 2026-10-29 - Focused frontend tests

- Added `npm run test:frontend` for save ordering and rollback, shortcut conflicts, tab navigation, and time, Timer and number display helpers. No operator action is required.

### 2026-10-29 - Clock on selected displays

- General now lists connected displays with all clocks enabled by default. A new display appears automatically, and each display can be switched off independently. Ctrl-drag moves only that display's clock; appearance, add-ons, and preview changes reach every clock. No operator action is required.

### 2026-10-29 - Open settings files from General

- Added an Open folder button in General that opens the directory containing `settings.json` and reports an error if Explorer cannot start. No operator action is required.

### 2026-10-27 - Update indicator on General tab

- The General sidebar tab now shows a yellow alert badge when an update is available. The badge clears when a successful check finds the installed version current, and the update status is announced to assistive technology. No operator action is required.

### 2026-10-27 - Date weekday and Region label controls

- Added a Date switch to append a smaller English weekday, such as `10-27 (Tue)`, and a Region clock switch to hide or show its name. Existing add-ons keep their previous display until the user changes these options. No operator action is required.

### 2026-10-27 - Built-in add-ons and system-wide shortcut controls

- Added Date, multiple Region clocks, and a Timer with Countdown and Stopwatch modes to the Add-ons dashboard. Users can place, size, enable, remove and reorder instances above or below the clock. The transparent window measures the combined layout and keeps the main clock anchored where monitor bounds allow.
- Added native Timer Start/Pause and Reset actions from the clock, Settings, conditional clock menu and optional shortcuts. Timer progress resumes after restart; a countdown stops at zero with a visible finished state. Mode or duration changes require a paused timer and warn before clearing recorded time, with an optional saved dismissal.
- Added off-by-default switches for each action shortcut and a warning when Windows cannot register an enabled binding. The interaction modifier remains active. Fresh default Quit binding is `Ctrl+Alt+Q`; an older `Ctrl+Q` binding is migrated. Other stored bindings remain saved. No operator action is required.

### 2026-10-26 - Dedicated Shortcuts tab with conflict detection and modifier selection

- Added a dedicated "Shortcuts" tab to the Settings sidebar and panel in [settings.html](../../windows/settings.html) following DESIGN.md dark theme tokens.
- Provided configurable interaction modifier key (`Ctrl`, `Alt`, `Shift`) and hotkeys for core actions (`open_settings`, `quit`).
- Implemented interactive key capture recording, "Clear" unbind functionality ("None"), and "Reset All Shortcuts to Default".
- Added real-time internal shortcut conflict detection flagging duplicate key combinations with warning banners and badges.
- Visually separated TopClock default shortcuts from Add-on shortcuts, enforcing that add-on shortcuts can only be edited when the add-on is active.
- Added toggle switch for Timer add-on in [settings.html](../../windows/settings.html) to control add-on activation state.
- Bound desktop clock keyboard listeners in [main.js](../clock/main.js) and menu badges in [index.html](../../windows/index.html) to dynamically reflect configured shortcuts.

### 2026-10-26 - Settings option in Ctrl + right-click dropdown menu

- Added a "Settings" action to the clock's Ctrl + right-click dropdown menu in [index.html](../../windows/index.html), invoking `open_settings` to display and focus the Settings window.
- Added a subtle hairline divider between Settings and Quit actions in [index.html](../../windows/index.html) and styled `.menu-icon.settings-icon`, `.menu-icon.quit-icon`, and `.menu-divider` in [style.css](../clock/style.css).
- Updated `scheduleResize()` in [main.js](../clock/main.js) to dynamically calculate dropdown menu height using `$refs.dropdownMenu`, ensuring complete visibility of menu items without window clipping.

### 2026-10-25 - Lightweight GitHub Release update reminder

- Added dynamic version indicator to the Settings sidebar and General preferences tab using `getVersion()` from `@tauri-apps/api/app`.
- Switched update mechanism to lightweight GitHub Releases API polling, replacing heavy in-app dropper plugins to eliminate Windows Defender false positives.
- Added an automatic update check toggle switch ("Automatically check for updates") in [settings.html](../../windows/settings.html) that persists via `update_settings`.
- Added "Check for updates" and "Download Update ↗" buttons opening the browser directly in [settings.html](../../windows/settings.html) and [settings.css](../settings/settings.css).
- Set default development fallback version to `0.0.0` in [settings.js](../settings/settings.js) and [settings.html](../../windows/settings.html).

### 2026-10-24 - Project rename to TopClock in UI

- Updated page titles in [index.html](../../windows/index.html) and [settings.html](../../windows/settings.html) to `TopClock` and `TopClock Settings`.
- Updated settings titlebar brand text to `TOPCLOCK / SETTINGS` and description text.

### 2026-10-22 - Larger clock sizes

- Raised the Clock size slider maximum from 60 to 200 pixels, sized the desktop window vertically with the rendered clock, and made the AM/PM label scale with the clock.
- Scaled large text down in the Settings preview and labeled the scaled view. No operator action is required.

### 2026-10-22 - Independent clock animations

- Added separate colon and number change selectors with independent None choices for the desktop clock and live preview.
- Tracked changes to every displayed numeric part so hour and minute changes animate even when seconds are hidden. No operator action is required.

### 2026-10-22 - Clock tab customization

- Added selectable time layouts, optional AM/PM, outline thickness, installed font names and four animation modes to the Clock tab and desktop clock.
- The preview and desktop display share time formatting, and the clock window adjusts to rendered width. Removed network font requests so both pages work offline.
- Existing settings files without the new fields reset to defaults on launch; users can reapply their preferences. No other operator action is required.

## Changed

### 2026-10-27 - Smaller add-on defaults and concise Timer display

- New add-ons start at 30% of the main clock size, and the size control now reaches 10%. Timer rows show only the time value; the selected mode remains visible in Settings. Existing saved sizes remain unchanged. No operator action is required.

## Fixed

### 2026-10-27 - Add-on slider visibility and clock spacing

- Supplied the missing slider progress value so its track is visible, and shortened the gap above the main clock to balance the space below it. No operator action is required.

### 2026-10-25 - Custom pointer dragging and tight window fit

- Replaced native OS titlebar drag (`startDragging`) with direct pointer coordinate dragging via `requestAnimationFrame` in [main.js](../clock/main.js) and [index.html](../../windows/index.html), bypassing Windows caption clamping and Aero Snap so the window can be placed flush at screen edges without bouncing back.
- Removed top padding from `#app` and `.clock-container` in [style.css](../clock/style.css) so clock numerals can be placed flush against the top edge of the display without an artificial gap.
- Tightened window sizing in [main.js](../clock/main.js) to wrap directly around the clock container instead of forcing an oversized transparent box, dynamically expanding height only when the dropdown menu is opened.
- Preserved initial window position on first resize so the clock does not drift to the right on application launch. No operator action is required.

### 2026-10-22 - Hour display padding and spacing

- Show hours without a leading zero in the desktop clock and Settings preview while keeping minutes and seconds at two digits. The desktop clock now keeps single-digit hours beside the colon. No operator action is required.

### 2026-10-22 - Installed font selection

- Replaced the editable font field and short suggestion list with a dropdown of font families reported by Windows. A missing saved font falls back to an installed family. No operator action is required.

### 2026-10-22 - Folder documentation

- Added this folder's architecture, workflow, changelog, and backlog documents for frontend navigation.
- No operator action is required.
### 2026-12-11 - Add notification popup page

- Built a dedicated Timer notification page with Snooze and Stop actions, translated through the shared four-language bundle. The clock, Settings, menu, and palette entry points retain their existing behavior.
