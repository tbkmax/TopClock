# Frontend backlog

- [ ] Live-check the Counter split Controls workbench and Settings tab in Windows at default and minimum widths, including chart resize after tab switches, table action fit, icon keyboard names, and the red Reset warning. Use all four languages and confirm existing native behavior.

The page-folder move is complete. Live Windows checks below still cover click-through, tray/menu actions, modifier interactions, settings persistence, and position restore; automated tests and a Vite build cannot establish those behaviors.

The [Counter view backlog](../addons/views/doc/backlog.md) tracks the Behavior card and changed grace durations; the [native notification backlog](../../src-tauri/src/notifications/doc/backlog.md) tracks popup ordering, fit, and the return-result transition.

Live-check the translucent notification surface at the inset bottom-right of each monitor, in each language. Verify the whole-card pulse and slide reveal, reduced-motion behavior, readable text, ordinary clicks on larger actions, and no close button. Confirm Settings cards remain static. See the [native notification backlog](../../src-tauri/src/notifications/doc/backlog.md) for multi-display and queue checks.

Live-check the Counter Controls workbench in the Windows Settings WebView: split and stacked layouts, Auto and fixed average availability, matching values across ranges and panned views, cursor balance/average readout, local-midnight daily change and percentage, positive/negative colors, Fit at the minimum window width, right-axis drag and double-click auto-fit, remembered term after restart, running pulse and Stop removal, confirmed red Reset, balance selection, translated labels, and sleep or wall-clock changes. Frontend and Rust tests cover data math and history compatibility; they cannot prove native WebView pointer interaction.

Check the shared titlebar in both Settings and the guide in a live WebView, including drag, minimize, close, and focus on a small monitor.

The [tutorial live acceptance](../tutorial/doc/backlog.md#live-guide-acceptance) covers clock drag, menu actions, Settings, tray access, and position restore while the guide is open.

Live-check Ctrl, Alt, and Shift interaction on the desktop clock and Todo panel in all three activation modes. Confirm active styling, modifier-only add-ons, drag, format click, context menu, and task actions follow the native state without a keydown bypass, especially after switching modes while a window is open. See the [native input acceptance](../../src-tauri/src/input/doc/backlog.md#interaction-activation-live-acceptance).

Live-check that Counter Settings includes Appearance with Display format and Direction glow, while Controls keeps its icon actions. Confirm format persists and the clock updates across windows.

Live-check the Counter Balances table and Todo Tasks card in Settings, including selection while running, selected-only Reset, task archive actions, and 100/1,000-hour display growth in both formats. See the [Settings backlog](../settings/doc/backlog.md#add-on-content-cards-live-acceptance) for inspector layout and keyboard checks.

Live WebView2 acceptance should confirm all translated Settings sidebar names stay on one line at default and narrow widths, including the General update badge. See the [Settings backlog](../settings/doc/backlog.md).

Live WebView2 acceptance should confirm Add-ons rail names remain on one line in all supported languages and after resizing, with Split and Shared size still reachable. The [Settings backlog](../settings/doc/backlog.md#wide-workspace-live-acceptance) owns the focused checklist.

The larger Add-ons inspector and drag rail and the card-based Clock, Shortcuts, and General pages require live WebView2 acceptance; see the [Settings backlog](../settings/doc/backlog.md#wide-workspace-live-acceptance). That acceptance includes the live rail clock and its drag-edge highlight, Add-ons switch alignment in the inspector and Combined rail cards, plus absent, disabled, and enabled Timer shortcut rows after add, remove, and reopen. Frontend tests and Vite build cover composition, required icons, shortcut filtering, and selection fallback, not physical pointer capture, native resize geometry, or translated layout.

## Todo shadow and detail contrast acceptance

An isolated Windows dev screenshot confirmed the full shadow and opaque expanded detail card over a bright patterned desktop; the outer black panel remained translucent. Still check bright and dark desktops at screen edges, collapsed and expanded states, and packaged mixed-DPI rendering. The menu shadow uses the same unchanged recipe.

## Todo panel live acceptance

Verify Ctrl reveal and repeated release, task complete/detail/edit, clear-slot placement, side fallback when an adjacent add-on blocks the slot, screen-edge fitting, multi-display DPI, and position restore on a packaged Windows build. Confirm the clock and other add-ons do not resize or move when Todo alone appears. A two-clock dev run verified inline placement, detail expansion, and completion/undo against the isolated Todo database.

## Floating surface live acceptance

- **Title:** Check the menu's full shadow on each display edge.
- **Problem or opportunity:** The shared paint inset is measured in the WebView, but automated builds cannot verify transparent-window compositing or scroll clipping.
- **Desired outcome:** Menu and expanded submenus show their full shadow while staying inside the screen.
- **Scope:** [surface inset](../ui/floating-surface.css), [measurement](../ui/floating-surface.js), [menu](../menu/menu.js), and [native menu fitting](../../src-tauri/src/windows/menu_window.rs).
- **Acceptance criteria:** Open and expand the menu at all display edges, with short and long add-on names and enough rows to scroll. Confirm pointer access, focus, click-through, and clock position remain correct on standard and mixed DPI displays. Confirm dragging an add-on does not move the clock, while dragging the digits does.
- **Dependencies and risks:** Needs physical Windows/WebView checks; a display too small for the entire menu uses the existing scroll behavior.
- **Verification:** Run `npm run tauri:dev` with a disposable profile and repeat in a packaged build.
- **Priority:** Medium because clipping is visual but the sizing path also affects interaction bounds.

## Todo live acceptance

- Live Windows acceptance remains: check Todo modifier reveal and dropdown transition, complete/undo checkbox and detail-card clicks, quick-add focus from menu and palette, long names and panel scroll, unchanged clock bounds, position restore, and a second display with a disposable profile.

## Clock visibility live acceptance

- [ ] **Title:** Verify Clock visibility in running Windows builds.
  **Problem or opportunity:** Automated policy tests and the Vite build cannot show real WebView opacity, native input interaction, or a real minute boundary.
  **Desired outcome:** The clock and add-ons follow the saved schedule and transparency without interrupting access to controls.
  **Scope:** [Clock](../clock/main.js), [Settings](../../windows/settings.html), [visibility policy](../clock/clock-visibility.js), and [native configuration](../../src-tauri/src/config/doc/architecture.md).
  **Acceptance criteria:** Check 0%, partial, and 100% baseline transparency; proximity fade; full modifier reveal; a whole minute at :00 and optional :30; multi-display consistency; menu, palette, tray, drag, click-through, persistence, failed-save recovery, and position restore. Verify the desktop clock reflects drafts while editing and a rejected percentage retains the previous settings.
  **Dependencies and risks:** Use a disposable settings profile for destructive persistence checks. Preserve the native click-through rule and existing display preferences.
  **Verification:** Run `npm run tauri:dev`, observe both minute boundaries, restart, and repeat the relevant controls in an installed package.
  **Priority:** High before release because hidden content and input behavior interact in a live Windows WebView.

- [ ] In the live Windows Settings modal, verify Counter Reset's longer warning fits in all four languages and that Cancel preserves history while Confirm clears it and refreshes clock/preview across displays. Native and frontend automated checks pass; visual and cross-window behavior remain unverified.

- [ ] **Check Counter database display live:** In a disposable Windows profile, compare desktop clocks during Count up/down, Stop, restart, direction switch, and an OS clock adjustment. Verify every clock webview advances smoothly and the accepted Stop does not jump visibly. Include tray/menu, Ctrl interactions, position restore, and a second display. Automated formatter tests cover the monotonic anchor; real WebView timing and sleep behavior remain to be checked.

The add-on test split and automatic frontend test discovery are complete. Existing live Windows checks remain necessary; the file reorganization adds no new product behavior.

The 2026-11-17 Settings and localization refactor is implemented. Its native Windows and language-switching behavior still needs the live checks below; frontend tests and a Vite build cover module imports, translation key contracts, and save/event helpers.

## Mouse palette live Windows acceptance

- **Title:** Verify mouse palette input and radial selection on desktop displays.
- **Problem or opportunity:** Build and unit checks cannot prove nonactivating WebView focus, physical modifier release timing, or sector readability near monitor edges.
- **Desired outcome:** Hold the selected key, move across root, outer, and third rings, and release to run exactly one current action or cancel without intercepting desktop clicks.
- **Scope:** [palette page](../palette/palette.js), [palette model](../palette/palette-model.js), [native monitor](../../src-tauri/src/input/palette.rs), Settings, the clock menu, and second-display windows.
- **Acceptance criteria:** Test one Alt release running a selected action and a center release closing the palette; click elsewhere, Escape, and Alt-Tab while it is open. Check separate chain-marked Date and Counter sectors and their full Combined readout, plus long Japanese labels; the readout must wrap inside the palette window at top and bottom. Then select Settings twice to open and save-close it; verify a minimized Settings window restores. Test Ctrl interaction, each alternative key, None/off, switching the Interaction Modifier, pagination with many add-ons, Counter choices, Timer/Progress Mode and Set confirmation/cancellation, independent paired switches, Quit, stale actions, click-through, normal menu, tray, persistence, Ctrl drag, and position restore. Repeat near each screen edge and on mixed-DPI displays.
- **Dependencies and risks:** Use a disposable settings profile and an interactive Windows desktop. The user chose a cursor-centered circle that may clip at display edges; test center cancellation and retry from farther inward. Native modifier keys still affect the foreground application.
- **Verification:** Run `npm run tauri:dev` and record observed results. A packaged build must include `palette.html` and permit its Tauri calls.
- **Priority:** High before release because this feature depends on OS input and WebView focus behavior.

## Add-on menu live verification

- **Title:** Verify expanded switches and persistent second-level menu choices in Windows.
- **Problem or opportunity:** Automated tests and the Vite build do not prove WebView focus, physical clicks, or native menu sizing.
- **Desired outcome:** Every added instance appears under **Add-on >**, paired members have separate Combined-marked switches, and Mode/Set choices remain usable without reopening the menu.
- **Scope:** [menu](../menu/menu.js), [add-on controller](../addons/controller.js), and [native settings command](../../src-tauri/src/config/commands.rs).
- **Acceptance criteria:** Check enabled and disabled instances, two same-kind Progress instances, a pair, Timer and Counter session behavior on disable, successful and failed saves, confirmation, Escape, outside click, click-through restoration, Settings and tray actions, Ctrl drag, position restore, and a second display. First-level actions should still close the menu. Expand Add-on, Timer Mode/Set, and Progress Set to confirm no temporary scrollbar or pre-resize row flash appears; check the 120 ms reveal, reduced-motion behavior, and scrolling when many entries exceed the display height.
- **Dependencies and risks:** Requires an interactive Windows WebView and a disposable settings profile. A simultaneous pending full Settings write may still replace a menu toggle; the normal debounce is 80 ms, and this task does not alter the broader whole-settings save contract.
- **Verification:** Run `npm run tauri:dev` and record the observed results before release.
- **Priority:** High before release because input and cross-window synchronization are user-visible.

## Counter live Windows acceptance

- **Title:** Verify Counter controls, color, and persistence in the running desktop app.
- **Problem and desired outcome:** Automated formatter and native session tests cannot prove WebView menu layout, input behavior, or shutdown persistence. Counter should show the same signed balance in every desktop clock, and stop at the saved value when TopClock quits.
- **Scope:** [Counter definition](../addons/builtins/counter.js), [shared views](../addons/views/doc/architecture.md), [Settings](../settings/settings.js), [menu](../menu/menu.js), and [native session](../../src-tauri/src/addons/counter.rs).
- **Acceptance criteria:** In a disposable settings profile, Count up, Count down, and Stop from the submenu; verify blue/red running and light blue/red stopped text in the desktop clock on light and dark backgrounds, with zero using the configured text color; verify the blue/red glyph glow follows active up/down direction independently of sign and disappears on Stop. In the selected Counter's Appearance card, drag the shared Direction glow setting from 0% through the 50% default to 100%, compare 50% with the clock's Ctrl glow, save and reopen Settings, and restart to check persistence. Confirm Counter Details is absent from the inspector and catalog. An older settings file without the field should show 50%; a Counter-aware older build should retain the instance when it ignores the shared field. Reverse through zero; confirm and cancel Reset only in Settings; remove and re-add a running Counter without losing elapsed time; quit while Counter is absent and re-add after restart to check its stopped saved balance; quit by menu, tray, and shortcut; check per-second `H:MM:SS` updates through 100 and 1,000 hours, manually select `D:HH:MM` with minutes retained, restart to verify the saved choice, and confirm older empty options default to hours and the native window grows with wider text, screen reader label, and existing Timer/Progress independence. Pair Counter with Date, Region clock, and Timer in both left/right positions; check the glow stays on Counter text alone and the shared switch and size do not change its balance. Check click-through, Ctrl drag, position restore, and a second display.
- **Dependencies and risks:** Requires a live Windows WebView and preferably two displays. Confirm the 4px/8px Counter glow is close to the glyphs yet visible at 50% and 100% in both desktop clock and preview after CSS bundling, including against light backgrounds. A pre-Counter binary cannot retain an unknown Counter instance if it saves the newer settings file.
- **Verification:** Run `npm run tauri:dev` with disposable data and inspect each path. Record outcomes before release.
- **Priority:** High before release because shutdown and native input are user-visible and cannot be established by unit tests.


## Timer menu live Windows acceptance

- **Problem and desired outcome:** Automated tests cover Timer menu choice routing and native validation, but physical menu and cross-window behavior need a Windows session. Confirm Mode and Set disclosures, immediate running-mode reset after confirmation, “don't show again,” countdown preset restart, and Start/Pause/Reset in both modes.
- **Scope and acceptance:** Check clock Ctrl-right-click, Settings Timer selector and Details editor, tray Settings/Quit, global Timer shortcuts, and a second display. Settings and all clocks should show the saved mode, duration, and session after each action; Progress presets and other sessions should not change. Dismissal must restore click-through, and Ctrl drag plus clock position restore must still work.
- **Failure and compatibility:** With a disposable settings profile, test cancellation, a stale choice, an unwritable settings file, restart persistence, and loading an older settings file without Timer preset fields. Failed saves must leave the prior session and settings visible and recover on retry.
- **Verification and priority:** Run `npm run tauri:dev` on an interactive Windows desktop and record outcomes before release. This is high priority because native window focus, physical input, and persistence cannot be proven by unit tests alone.

The Details modal and catalog button alignment were visually checked in a 760 × 650 native Settings WebView. Check translated labels and keyboard traversal in the broader Settings acceptance pass.

## Separate menu live acceptance

- Verify physical Ctrl-right-click, outside presses, Escape, Alt-Tab, tray actions, settings persistence and position restore with the menu at each display edge and on mixed-DPI displays. Check that Settings/Quit shrinks, enabled shortcut badges and translated labels can widen it, and a Progress row or confirmation uses the full width without clipping. An isolated Windows WebView smoke check confirmed a right-edge menu fits, expansion and warning resize, the clock coordinates stay fixed, and Details opens; physical pointer and multi-display checks remain.


## Progress preset menu live acceptance

- Verify two enabled countdown rows and a disabled/date-mode Progress in the native clock menu. Exercise Start/Pause, Reset, each preset, confirmation and dismissal, an empty preset list, and reopening the warning in Settings. Confirm both preset editor entry buttons, language layouts, menu resizing, click-through after close, tray actions, persistence, and position restore. Check a second display, mixed DPI, and a clock near screen edges; the separate menu should fit its display. Automated tests and Vite build do not establish native pointer or window behavior.
- An isolated Windows WebView smoke check passed for two countdown rows, both dialog entry buttons, menu resize, per-ID preset restart, Settings label synchronization, confirmation dismissal, and re-enabling the warning. It used programmatic WebView interaction; physical mouse, tray, multiple displays, and restart checks remain open.
- The 2026-11-12 frontend fix converts the optional choice selection state to a boolean before disabling buttons. A local browser reproduction confirmed the previously disabled Progress time buttons become enabled and receive clicks. Confirm physical clicks in the native menu during this acceptance pass.

## Memory failure release acceptance

- **Problem and outcome** — Partner Center reported uncategorized memory failures for 1.0.0.0. The hidden preview timer has been corrected, while the production failure cause remains open.
- **Scope and acceptance** — Run the [memory sampler](../../scripts/Measure-TopClockMemory.ps1) for at least an hour per scenario with one/two displays, Settings closed/open, and representative add-ons. Compare baseline and patched builds under the same conditions and investigate sustained private-memory growth or process exits.
- **Dependencies and verification** — Use a Store-installed candidate for package-specific behavior. Include minimize/restore, tray opening, Ctrl interactions, timer completion, display reconnects, persisted settings and positions. Short standalone tests supplement this coverage.
- **Priority** — High before claiming the Store-reported memory failures are resolved.

## Context menu live Windows acceptance

- **Problem and desired outcome:** Automated layout and mocked-native browser checks pass, but the actual WebView must show an unclipped shadow and dismiss on outside input without leaving click-through disabled or shifting saved positions.
- **Scope:** [main.js](../clock/main.js), [clock-layout.js](../clock/clock-layout.js), [style.css](../clock/style.css), [index.html](../../windows/index.html), and [interaction.rs](../../src-tauri/src/input/interaction.rs).
- **Acceptance criteria:** Complete the [five-step native checklist](../../doc/report/CONTEXT_MENU_FIX.md#residual-risks-and-verification), including menu actions, tray, all mouse buttons, modifier hold/release, Escape, Alt-Tab, settings persistence and restart, and mixed-DPI/negative-origin displays. Distinguish off-screen placement from WebView clipping.
- **Dependencies and risks:** Requires an interactive Windows desktop; 30 ms polling can miss short nonactivating clicks and samples pointer location after the exact press. The enlarged menu surface and native resize timing need live checks. Physical display-edge fitting remains a separate limitation.
- **Verification:** Run `npm run tauri:dev`; record results against the report. Browser rendering alone cannot verify Windows input delivery.
- **Priority:** High before release because this change touches input and window geometry.

## Add-on dashboard live verification

- **Title:** Check the compact Add-ons tab in the running Settings window.
- **Problem or opportunity:** The redesigned Alpine markup and Vite build have not been checked in the native WebView at the fixed 760 × 650 window size.
- **Desired outcome:** Configured add-ons are reachable immediately, drag ordering and placement work across the clock block, and catalog, detail, and preview disclosures stay usable with many instances and translated labels.
- **Scope:** [settings.html](../../windows/settings.html), [instance-editor.js](../addons/instance-editor.js), [bundled views](../addons/views/doc/architecture.md), [settings.css](../settings/settings.css), and [i18n.js](../i18n/index.js).
- **Acceptance criteria:** With zero, one, and 16 instances, the first view exposes the configured list; Add scrolls to a catalog that opens and closes and shows all five types without an inner scrollbar, with localized names and descriptions instead of raw translation keys; adding an item returns to the list; each Edit button controls only its own details. A dragged card visibly follows the pointer, shows a drop indicator, and settles before or after another row, across the clock block, or into an empty stack when released; releasing outside cancels the move. The main clock and preview match the saved order after reopening. Arrow keys on a focused handle make the same moves. Enable switches and Timer actions still work; the preview opens and updates; keyboard focus and labels remain usable in all supported languages. In a Region editor, search `taipei`, `Taiwan`, `Japan`, and `China`, choose a result by pointer and Enter, and test arrow keys and Escape. Switch Settings language and verify localized country labels while English search still works. Confirm the preview and saved selection after reopening, and check the bounded list in single and paired cards.
- **Dependencies and risks:** Requires a running Windows Tauri session. Use a disposable settings file when filling the list.
- **Verification:** Run `npm run tauri:dev` and exercise the Add-ons tab at the default Settings size and with keyboard navigation.
- **Priority:** Medium because automated frontend checks and build do not render the native WebView.

## Progress add-on live verification

- **Title:** Verify Progress bars in the running Windows clock and Settings.
- **Problem or opportunity:** Frontend tests, Vite build, and native validation tests pass, but the Tauri clock and Settings UI have not been exercised interactively after the new controls and bars were added.
- **Desired outcome:** Multiple independent date, daily-time, and countdown instances render, save, restore, and resize cleanly without affecting other add-ons or clock input behavior.
- **Scope:** [Progress calculations](../addons/builtins/progress-display.js), [Progress styles](../addons/builtins/progress.css), [Progress definition](../addons/builtins/progress.js), [shared host](../addons/host.js), [bundled views](../addons/views/doc/architecture.md), [settings.html](../../windows/settings.html), and [index.html](../../windows/index.html).
- **Acceptance criteria:** Add and edit several Progress instances; switch modes while retaining prior values; reject invalid times and overlapping ranges on a shared weekday while accepting overlap on different weekdays without losing saved values. Confirm bars have no visible captions, percentages start off and can be switched on per instance, and length and thickness sliders affect only the selected instance on the desktop clock. Check an older Progress configuration without the new fields. Confirm the week grid remains usable with eight ranges at the default Settings window size, time-row editing and removal, one-day and multi-day selections, Every day reset, legacy ranges with no weekday field, no bars on unscheduled days, the final scheduled range's auto-hide time, and the next scheduled day's reset. Confirm every scheduled range's fill and pulse. Start, pause, reset, finish, and restart two independent Progress countdowns while the numeric Timer runs; verify modifier-click targets only its bar and saved state survives restart. Verify Minutes saves before Start, stays locked through Pause and restart, then becomes editable after finish or Reset; check the running hint and Start hover contrast. Check tray actions, modifier drag/click-through, settings persistence, and position restore with above and below stacks.
- **Dependencies and risks:** Requires a running Tauri Windows desktop. Large stacks can exceed a small display; see the add-on layout item below. Daylight-saving transitions can skip or repeat local wall-clock times and need explicit observation.
- **Verification:** Run `npm run tauri:dev` with a disposable settings file and inspect the listed flows around short test ranges, then restart. Check a small display or reduced resolution and a second display if available.
- **Regression status:** An Alpine reactivity test now verifies immediate Start/Pause descriptor updates for independent Progress countdowns after a command and a native event. Confirm the visible Settings button text in the live WebView during this acceptance pass.
- **Priority:** High before treating the UI as fully verified because the browser-only preview cannot initialize Tauri APIs.

## Language layout and live package check

- **Title:** Verify translated Settings and weekday display in running direct and MSIX builds.
- **Problem or opportunity:** Automated locale tests and the Vite build cannot show clipping, installed font fallback, or packaged Windows language selection.
- **Desired outcome:** All four explicit languages and System default remain readable in Settings, the clock menu, Date preview, and desktop clocks.
- **Scope:** [i18n.js](../i18n/index.js), [settings.html](../../windows/settings.html), [index.html](../../windows/index.html), and the native locale command in [locale.rs](../../src-tauri/src/platform/locale.rs).
- **Acceptance criteria:** On Chinese and Japanese Windows UI languages, a new or `system` preference shows the corresponding short weekday; explicit choice overrides Windows; Settings and menu text fit without clipping; a restart keeps the choice.
- **Dependencies and risks:** Requires Windows installations with those UI languages and a signed MSIX for the package check. Preserve click-through and existing numeric time layouts.
- **Verification:** Run `npm run tauri:dev`, exercise all language choices and Date weekday on the clock and preview, then repeat System default and restart checks in an installed MSIX.
- **Priority:** High before claiming packaged localization is visually verified.

TODO 4's Settings files button and multiple-display controls are implemented. Manual verification on two or more physical displays remains; see the item below.

## Packaged General-tab verification

- **Title:** Check General from an installed MSIX.
- **Problem or opportunity:** Frontend tests and build confirm the code paths, but a packaged webview has not been exercised interactively.
- **Desired outcome:** Store users can check for and install a published Store update inside Settings without seeing a GitHub download prompt, and the sign-in switch reflects Windows Startup settings.
- **Scope:** [settings.html](../../windows/settings.html), [settings.js](../settings/settings.js), and [settings-updates.js](../settings/settings-updates.js).
- **Acceptance criteria:** A first Store version shows Check Microsoft Store and no GitHub request; after a higher-version private submission is published, the button becomes Update, the Store permission dialog appears, and the update installs. Cancellation or failure keeps a retry action. Windows disabling startup is reflected and reported; direct builds identify GitHub Releases and only open the release page.
- **Dependencies and risks:** Requires signed MSIX installation; keep the direct build behavior intact.
- **Verification:** Open General in both installed MSIX and direct builds, test two increasing private Store versions, and check Windows Startup settings changes.
- **Priority:** High before Store submission.

## Multi-display interaction verification

- **Title:** Exercise clock controls on mixed-DPI displays and after display reconnection.
- **Problem or opportunity:** The current development session exposes one physical display, so independent drag, hot-plug, and click-through were not observed live on multiple monitors.
- **Desired outcome:** Each clock keeps its own unrestricted position; shared appearance, add-ons, Timer, and menu actions stay synchronized.
- **Scope:** [main.js](../clock/main.js), [settings.js](../settings/settings.js), and the native display manager in [display module](../../src-tauri/src/displays/mod.rs).
- **Acceptance criteria:** Move a secondary clock without moving the primary; change an add-on or style and see every clock update; unplug and reconnect a display and recover its position and visibility choice. General keeps each switch paired with the correct display label after reconnection and shows no Windows device prefix.
- **Dependencies and risks:** Include different scale factors and display order changes; preserve click-through and tray access if all displays are unchecked. The Clock tab now resets visible clocks to their display centers; a display switched off in General keeps its saved position.
- **Verification:** Run `npm run tauri:dev` with two physical monitors and exercise each case.
- **Priority:** High for the new display feature.

Use this file for unfinished work specific to [`src/`](../). Add actionable items with a problem, desired outcome, scope, acceptance criteria, risks, verification, and priority, following [the template](../../templates/doc/backlog.md).

Settings save rollback, shared shortcut rows, keyboard tab navigation, and focused frontend tests are implemented. The add-on refactor has focused routing and composition tests; live Windows interaction checks remain in the multi-display item above, the [add-on host backlog](../addons/doc/backlog.md), the [view backlog](../addons/views/doc/backlog.md), and the [native smoke verification backlog](../../src-tauri/src/doc/backlog.md).

## Settings window live verification

- **Title:** Check tab navigation and save recovery in the running Settings window.
- **Problem or opportunity:** The frontend tests and Vite build pass, but the Alpine template and Tauri window were not exercised interactively after the refactor.
- **Desired outcome:** Settings remains operable by pointer and keyboard, and a failed write never leaves a clock showing an unsaved preview.
- **Scope:** [settings.html](../../windows/settings.html), [settings.js](../settings/settings.js), [settings-persistence.js](../settings/settings-persistence.js), [settings-shortcuts.js](../settings/settings-shortcuts.js), and the clock preview in [main.js](../clock/main.js).
- **Acceptance criteria:** Arrow, Home, End, and Tab navigation reach the intended tab and panel; all four shortcut rows can be enabled, recorded, cleared, and show conflicts; a Settings change appears on every clock and persists after reopening; a simulated write failure restores native settings and Timer state in Settings and every clock.
- **Dependencies and risks:** Requires a live Tauri Windows session and a controlled way to cause a settings write failure without harming the user's settings file.
- **Verification:** Run `npm run tauri:dev`, exercise the controls, and use a temporary test configuration for the failure case.
- **Priority:** Medium because the automated checks cover logic and compilation, while native webview behavior remains to be observed.

TODO 2's Ctrl + right-click dropdown menu item for opening the Settings window and TODO 7's dedicated Shortcuts tab with conflict detection are complete. TODO 3's time format, installed font selection, outline, independent colon and number animation controls, and larger clock size range are complete. Hour padding and spacing are fixed: hours show without a leading zero beside the colon while minutes and seconds stay at two digits. See the [repository backlog](../../doc/backlog.md) for other proposals; verify each against current code before taking it on.

## Add-on layout verification

- **Title:** Constrain unusually tall add-on stacks to the visible monitor.
- **Problem or opportunity:** The stack prevents rows from overlapping, but many large region clocks can make the window taller than a small display.
- **Desired outcome:** Users can still see and control every enabled add-on on a small monitor.
- **Scope:** [main.js](../clock/main.js), [style.css](../clock/style.css), and the Add-ons dashboard in [settings.html](../../windows/settings.html).
- **Acceptance criteria:** With 16 allowed instances and the largest clock size, the main clock remains reachable, rows do not overlap, and Settings explains any automatic size reduction or limit.
- **Dependencies and risks:** Preserve the clock anchor and native click-through while fitting content; do not silently remove an add-on or reintroduce position clamping. See the [edge-spacing report](../../doc/report/fix3_top_space_and_bounce_back.md).
- **Verification:** Test small and mixed-DPI monitors with above and below stacks, including the balanced gap around the main clock, dragging, menu opening and position restore.
- **Priority:** Medium because dense custom layouts can clip on small displays even though normal rows never overlap.

## Combined add-on live acceptance

- **Title:** Verify pair drag and display behavior in Windows WebView2.
- **Problem or opportunity:** Unit tests and the Vite build cannot prove pointer capture, card hit zones, Alpine scopes, or clock resize after grouping.
- **Desired outcome:** Two eligible add-ons combine, swap, split, and move across the clock; their switches work independently, while the Combined control sets both on or off. One visible member stays centered at the pair's shared scale.
- **Scope:** [Settings](../../windows/settings.html), [clock](../../windows/index.html), [layout helper](../addons/layout.js), and native settings persistence.
- **Acceptance criteria:** Confirm both paired member switches and the selected inspector editor remain usable at 760 × 600. Toggle each member separately; Combined must show on with either member on, click to turn both off, then click again to turn both on without restoring the former mix. Check the desktop clock with either member alone, both, and neither; the lone member should be centered at shared scale. Verify separate marked menu and palette switches, session reconciliation, and save failure. Then exercise mouse and keyboard movement, Progress rejection, auto-hidden items, multiple displays, Ctrl interactions, tray menu, restart, position restore, and an older build opening then saving a mixed pair file. A pre-change build may dissolve the pair but should retain both flat instances.
- **Dependencies and risks:** Use a disposable settings profile for the downgrade check. Preserve click-through and timer sessions.
- **Verification:** Run `npm run tauri:dev` on Windows, compare selected Settings controls with the desktop clock, and restart after saving.
- **Priority:** High before release because this layout and drag behavior depends on native WebView input.
Live-check Timer notifications on one and multiple displays with the clock near the screen bottom, Settings open, and Ctrl interaction. Verify that two simultaneous popup copies share one action, and that tray, click-through, and saved clock positions still work. The native and frontend builds do not prove WebView2 focus or transparent popup rendering.

After the page-path migration, live-check the clock, Settings panels, menu, palette, Todo editor and panel, tutorial, and notification popup in a running Windows build. Exercise tray actions, modifier interactions, settings persistence, and position restore; the build and frontend tests cannot prove WebView loading or native focus behavior.

- [ ] **Todo List live acceptance:** Verify the clock, Settings, tray, Ctrl interaction, saved settings, and position restore in a running Windows build. The frontend build and automated tests cover static contracts, but cannot prove native WebView behavior.
