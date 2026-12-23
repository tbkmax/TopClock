# Bundled view backlog

- [ ] Live-check the Counter workbench at default and minimum Settings widths in all four languages. Confirm chart resize after tab switching, table column fit and inline editing, icon tooltips and keyboard names, and the smaller red Reset confirmation.

- [ ] Live-check the Timer preset and warning card on the Settings tab in all four languages at minimum and default window widths. Confirm focus, add/remove limits, both warning switches, fold/reopen behavior, and its disappearance in stopwatch mode; Progress Details must still open as a dialog.

- [ ] Check that active and archived Todo row Delete buttons open the [Settings-root dialog](../../../settings/doc/backlog.md), including after list scrolling and with long translated task names. Confirm Cancel returns focus to the correct row when it still exists.

- [ ] **Title:** Check the Todo transparency slider in Settings. **Problem or opportunity:** Bundled templates and unit tests do not verify its live layout or accessible value. **Desired outcome:** The slider updates only the following Todo panel's background. **Scope:** [Todo inspector](../todo.html) and [panel view](../clock-todo.html). **Acceptance criteria:** Check keyboard and pointer changes from 0% to 100%, a legacy instance without the field, restart, narrow Settings width, four languages, and task text readability. **Dependencies and risks:** Needs a native Settings window and a Todo instance. **Verification:** `npm run tauri:dev`. **Priority:** Medium before release.

## Combined Todo toolbar live check

- **Title:** Check the combined search toolbar at native window widths.
- **Problem or opportunity:** Search, Sort, and Add share one row and must wrap cleanly on narrow monitors.
- **Desired outcome:** All three controls and + Project remain readable and keyboard reachable without obscuring tag suggestions.
- **Scope:** [Todo management view](../todo-management.html) and [Settings style](../../../settings/settings-workspace.css).
- **Acceptance criteria:** Check each project tab, translated + Project and sort values, tag suggestions, Add, hover, focus, and minimum width.
- **Dependencies and risks:** The floating dropdown must still position inside the Settings window.
- **Verification:** Inspect in `npm run tauri:dev` in all four languages.
- **Priority:** Medium because the layout changes task discovery.

## Todo task-page readability

- **Title:** Verify Todo rows on the full-width child page.
- **Problem or opportunity:** Browser layout tests cannot establish WebView readability, focus, or popup placement at the minimum native width.
- **Desired outcome:** Titles remain legible while task controls and metadata stay available.
- **Scope:** [Todo management fragment](../todo-management.html) and [Settings workspace style](../../../settings/settings-workspace.css).
- **Acceptance criteria:** Check long titles, All and named-project chips, dated and undated rows, row actions, archive, search, transfer and delete dialogs, and four languages at minimum width.
- **Dependencies and risks:** Use disposable Todo records for complete and delete checks.
- **Verification:** Run in `npm run tauri:dev` with keyboard and pointer input.
- **Priority:** High because title readability is the reason for this layout change.


- [ ] Check Counter average disabled choices and compact chart toolbar, plus Date, Progress, and Todo dropdown placement in the native Settings inspector.

- [ ] In native Settings, check the Counter and Progress slider bubbles at their minimum and maximum values, with pointer and keyboard input, reduced motion, narrow layouts, and all supported languages. Verify add-on values persist after reopening.

- [ ] Confirm the Todo on-top project and sort controls fit without clipping in all four languages.
- [ ] Check project chips in All and global search, their absence while browsing one named project, and due dates after dismissing dialogs.

- [ ] In native Settings, check two-click project editing, deletion warning, all-project tag search, and task search from a tag. Confirm No project tasks remain visible under All.

- [ ] Check project selection and second-click editing, + Project, the task Add control, full sort labels, and the Tags button at the narrowest Settings width in each language.

## Todo UI live acceptance

- [ ] Live-check long clock-panel and Settings task titles, archive search, popup controls, and icon names at narrow widths in all four languages.

Live-check the flat Timer Controls page at the smallest Settings size in all four languages. Swipe between modes, edit each wheel by drag, mouse wheel, buttons, direct typing, and keyboard, then Start, Pause, Reset, and switch modes with an active session. Verify focus, click-to-type tooltip, invalid-entry rollback, icon names, smooth ring rendering, mutually exclusive setup/live states, and reduced-motion behavior. Check the countdown-only preset and warning card on Settings separately.

- [ ] **Live-check Counter AFK controls:** In the separate card, toggle AFK and Continue on return, save idle values 1 and 240 and grace values 1 and 60, switch add-ons, and restart. Check Reset to defaults with AFK both on and off, and confirm the last visible row has no bottom divider. Confirm the compact labels, switch style, validation, format, glow, and paired row behavior. Priority: medium because wrong saves change AFK behavior.

Live-check the Counter Chart's live quote and signed daily change at local midnight, positive/negative colors, toolbar wrapping, horizontal range control scrolling, Auto and fixed average selector, plot cursor readout, chart drag/wheel behavior, right-axis drag and double-click reset, running pulse, conditional loading text, and translated labels at the smallest Settings window. Confirm chart teardown and remembered average term when selecting another add-on and returning.

Live-check Counter's Display format and Direction glow together in the bottom Appearance card, including both format choices, 0/50/100% glow, and keyboard access at the minimum Settings width. Confirm Controls still contains Count up/down, Stop, and Reset.

Check the square Counter + button with pointer, keyboard, tooltip, and screen reader in all four languages at the minimum Settings width.

Live-check the Counter table's plus button, adjacent pencil, and × controls with short and long names in all four languages. Confirm Default's × is disabled, nondefault × opens the named confirmation, and keyboard focus shows the same removal treatment as the Add-ons rail.

At minimum Settings width, verify Add stays above the Counter table and its name, Select, and Delete controls remain clear without the removed hint.

Check the grouped Counter actions, Reset button, format selector, and Direction glow slider in Appearance at the minimum Settings width and in all four languages. Confirm the actions wrap without clipping, the slider saves and remains keyboard accessible, and Reset still opens the selected-balance confirmation.

Check the Counter balance table, inline name Save/Cancel editor, Select/Add/Delete controls, and Reset dialog at minimum Settings size with long names and all four languages. Confirm no horizontal scrollbar appears, full clipped labels remain in tooltips and accessible names, focus returns to the name button after saving or canceling, Default's Delete button is disabled, signed running values update, and the clock never shows a balance name. Check Todo's Tasks card, including archive actions, after selecting another add-on and returning.

Check one-line rail member names after switching languages and resizing Settings. Confirm the full-name tooltip and accessible button name remain available if a future translation reaches the font-size floor; see the [Settings live acceptance](../../../settings/doc/backlog.md#wide-workspace-live-acceptance).

## Side panel visual acceptance

Check long task names, expanded details, remainder link, scroll, and reduced-motion rendering near every screen edge.

## Todo live acceptance

- Inspect Todo inspector fitting, keyboard focus, archive disclosure and deletion, and the per-add-on rail switch and Remove button in the fixed Settings window and on a smaller monitor.

Check the three paired-card controls in live Settings at 760 × 600: both member switches must remain clickable and keyboard accessible, and the Combined thumb must show on when either member is on with no middle position. Check either lone member in the desktop clock at small and large shared sizes. The [combined add-on checklist](../../../doc/backlog.md#combined-add-on-live-acceptance) owns the full Windows acceptance.

The static-key conversion is complete. Existing live Settings checks below still need to confirm newly inserted fragments and language switching in WebView2.

Check the Counter buttons, Reset dialog focus and Escape dismissal, spoken signed state, and menu fit in the fixed Settings and native clock windows. Inspect Counter Appearance from the selected inspector, including when paired. Drag Direction glow through 0%, default 50%, and 100%, then revisit Appearance to verify the saved value. Compare the default glyph glow with the clock's Ctrl glow and check that it remains on Counter alone in both pair positions and stays legible on light and dark backgrounds. Check both format choices in all supported languages, including 100 and 1,000 hours and clock window resizing in the [frontend Counter checklist](../../../doc/backlog.md#counter-live-windows-acceptance).

Recheck the built clock at 50% and 100% to confirm the higher-specificity motion rule visibly overrides `.addon-line` in the live WebView; inspect both the standalone Counter and both pair positions.

Compare the tightened 4px/8px Counter glow against the supplied screenshot in the live desktop clock at small text sizes. Confirm it remains close to the glyphs without merging into the signed text color.


Check the Timer preset card and mode confirmation with mouse, keyboard, all supported languages, and combined add-on cards in the [live Timer checklist](../../../doc/backlog.md#timer-menu-live-windows-acceptance). The bundled fragment composition check passes; a running WebView is still needed for focus and layout acceptance.

Check the Region search list with country, city, and ID queries; keyboard selection and dismissal; localized country labels; no-match text; and single/paired rail layout in the running fixed Settings window. Confirm a selected zone persists after reopening; see the [frontend dashboard checklist](../../../doc/backlog.md#add-on-dashboard-live-verification).

Check paired rail rows, selecting either member into the inspector, shared controls, drag cues, translated labels, and narrow-window wrapping in the [frontend combined add-on acceptance](../../../doc/backlog.md#combined-add-on-live-acceptance).

The earlier catalog Add/Details alignment and Progress dialog layout passed a native 760 × 650 WebView visual check before this redesign. Verify the new selected-inspector Details action, translated labels, keyboard focus, and an empty preset list in the broader acceptance pass.


Verify that the selected Progress inspector's Details action opens the preset dialog at the minimum Settings window size and in every supported language. This is part of the [frontend preset live acceptance](../../../doc/backlog.md#progress-preset-menu-live-acceptance).

## Native WebView layout check

- **Title:** Inspect all extracted views in the running clock and Settings window.
- **Problem or opportunity:** Vite and unit tests verify composition, but they cannot prove Alpine scope, focus, or pixel layout in WebView2.
- **Desired outcome:** Date, Region clock, Timer, and Progress controls render and update in both stacks and the selected inspector without clipped content or duplicate IDs.
- **Scope:** [clock-row.html](../clock-row.html), [settings-row.html](../settings-row.html), the registered Settings type fragments, and [the Vite helper](../../build-fragments.js).
- **Acceptance criteria:** Check zero and 16 instances, every type, above/below placement, selected inspector details, progress week grid, immediate Start/Pause labels, menu geometry, translated labels, and keyboard focus at the minimum Settings size. Confirm development and production builds show the same controls.
- **Dependencies and risks:** Requires an interactive Windows WebView2 session and disposable settings. Multiple monitors and mixed DPI broaden the acceptance pass.
- **Verification:** Run `npm run tauri:dev`; compare with a production build where available. Record screenshots and input behavior.
- **Priority:** High before release because build success does not prove Alpine runtime scope.

- [ ] **Todo List live acceptance:** Live-check deletion and transfer controls with completed and recurring tasks in all four languages. The frontend build and automated tests cover static contracts, but cannot prove native WebView behavior.

- [ ] Live-check the task-row gap in a project tab and dropdown rendering with long project names.

- [ ] Live-check Details placement for rows with and without metadata, and with long titles at narrow widths.

- [ ] Live-check multiline descriptions and empty descriptions in active and archived task views.

- [ ] Check the compact Details line with long dates and translated priority labels at minimum Settings width.
