# Settings page backlog

- [ ] Live-check Counter Controls and Settings in the Windows WebView at default and minimum widths in all four languages. Check chart resizing after tab switches, average and range state, selection and inline rename, Add/Delete, keyboard names and focus on icon actions, disabled Counter, and the smaller red Reset confirmation and Cancel path. Confirm tray opening, Ctrl interactions, settings persistence, and position restore.

- [ ] **Timer and Todo tab live acceptance:** In the Windows Settings WebView, switch Timer between Controls and Settings before Start, while running, while paused, and after Reset. Check the mode warning and countdown-only Countdown presets card, including presets, both switches, folding, the concise empty state, and the absence of a Details button on Controls; then reopen Timer and confirm Controls is selected. Check Todo Tasks and Settings, including task actions, project scope, sort, background percentage, and Appearance. Repeat at the minimum Settings width and in all four languages; confirm no tab clips controls. Check tray opening, Ctrl interactions, settings persistence, and position restore in the same session. The frontend build and tests cannot prove native WebView behavior.

- [ ] **Title:** Check the Todo task deletion overlay in Windows. **Problem or opportunity:** A frontend build cannot prove viewport placement and focus behavior in WebView2. **Desired outcome:** The warning remains visible after scrolling a long active list or archive. **Scope:** [Settings dialog](../../../windows/settings.html), [Todo methods](../settings-todo.js), and [Todo view](../../addons/views/todo-management.html). **Acceptance criteria:** At minimum and default Settings sizes, test Cancel, backdrop, Escape, Tab loop, successful deletion, failed deletion, and recurring-task scopes from active and archived rows; repeat with long names in all four languages and confirm the clock, tray, Ctrl interactions, settings persistence, and position restore. **Dependencies and risks:** Use disposable tasks in a native session. **Verification:** `npm run tauri:dev`. **Priority:** High because the prior warning could appear outside the visible viewport.

- [ ] **Title:** Verify background controls in live Settings. **Problem or opportunity:** The build does not prove slider layout, preview delivery, or failed-save recovery in WebView2. **Desired outcome:** Both percentages and the clock switch save, restore, and update the correct window. **Scope:** [Clock tab](../../../windows/settings/clock.html), [Todo fragment](../../addons/views/todo.html), and [Settings persistence](../settings-persistence.js). **Acceptance criteria:** Check 0%, 16%, and 100% in all four languages, restart, paired add-ons, disabled Todo, Ctrl behavior, tray actions, and a controlled failed save. **Dependencies and risks:** Use a disposable native profile. **Verification:** `npm run tauri:dev`. **Priority:** High because the controls cross the Settings/native boundary.

## Todo toolbar and sidebar live acceptance

- **Title:** Check Todo toolbar fit and sidebar scrolling in the native Settings window.
- **Problem or opportunity:** Frontend checks cannot prove WebView layout at the minimum window width or with long translated names.
- **Desired outcome:** Search, Sort, Add, and + Project stay reachable, task rows breathe with completion circles beside their titles, and the sidebar shows only vertical scrolling.
- **Scope:** [Todo view](../../addons/views/todo-management.html), [workspace style](../settings-workspace.css), and [sidebar](../../../windows/settings.html).
- **Acceptance criteria:** Keep project tabs, verify the combined Search/Sort/Add row, + Project, task actions, focus rings, wrapped titles, circle alignment, and no horizontal sidebar scrollbar across four languages and minimum width.
- **Dependencies and risks:** Use disposable tasks for completion and deletion checks; preserve existing saved settings.
- **Verification:** Inspect with `npm run tauri:dev` and repeat after reopening Settings.
- **Priority:** High because the prior layout obscured task titles and caused unwanted navigation scrolling.

## Add-on navigation live acceptance

- **Title:** Verify the Add-ons overview and child pages in Windows.
- **Problem or opportunity:** The frontend build and tests cannot prove WebView layout, focus, or native persistence after moving inspectors.
- **Desired outcome:** The overview keeps its existing rail behavior, and installed child pages open reliably with readable content.
- **Scope:** [Settings markup](../../../windows/settings.html), [Add-ons panel](../../../windows/settings/addons.html), and [workspace style](../settings-workspace.css).
- **Acceptance criteria:** Check ordering, Combined controls, catalog, add/remove, off instances in the tree, Todo Tasks/On-top display, all other inspector controls, narrow width, four languages, keyboard focus, tray, Ctrl behavior, persistence, and position restore.
- **Dependencies and risks:** Run with a disposable Settings profile; native settings and pointer behavior must remain compatible.
- **Verification:** Use `npm run tauri:dev`, reopen Settings, then repeat the flows above.
- **Priority:** High because this changes the main path for editing every add-on.


- [ ] Live-check all Settings dropdowns in English, Chinese, and Japanese at narrow width, including font family, shortcut save rejection, notification force-disabled states, and persistence after reopening.

- [ ] Live-check all eight sliders in the native Settings WebView at minimum width and in all four languages: both track ends stay rounded, labels and focus rings remain clear of card edges, the value bubble stays inside each track at both endpoints, pointer release and keyboard blur hide it, and saved values survive reopening. Check Clock, selected Add-on Appearance, Progress, Counter, and the Combined rail; verify desktop clock, tray, Ctrl interactions, settings persistence, and position restore remain intact.

- [ ] In native Settings, verify new projects default to Newest created, saved sorts persist, and the delete-project checkbox shows checked and keyboard-focus states.

- [ ] Live-check the Tasks group spacing and row action reachability in the native Settings window, including narrow and translated layouts.

- [ ] Live-check Todo task rows, Add button, project strip, and On-top Display card at minimum Settings width after the spacing update.

- [ ] Check the Todo weeks input focus outline and number spinner at the minimum Settings width in the native WebView.

- [ ] Check modal focus and return, project deletion with completed tasks kept or removed, tag operations across projects, and No project manual reorder in the running WebView.

- [ ] Live-check project creation and transfer modal focus, outside/Escape dismissal, and floating dropdown position near the Settings window edge.

## Todo UI live acceptance

- [ ] Live-check transfer dialog focus, Escape/backdrop dismissal, archive results, and long titles in the running Settings WebView.

Live-check Timer Controls in the native Settings window, including countdown and stopwatch swipe, wheel editing by click-to-type and gesture only before Start or after Reset, Enter/Escape/blur behavior, a smooth live ring during Run/Pause/Finish, reset confirmation and its switch, the countdown-only preset and warning card on Settings, cross-window timer state updates, save/reopen persistence, and fit at narrow widths. Check the clock, tray, Ctrl interactions, and position restore while the Timer runs; the frontend build does not cover native input or window geometry.

Live-check inspector folding in the Windows Settings WebView: use pointer and keyboard on each section and on the two icon-only Expand all and Fold all buttons in the top-right heading. Switch between two instances of one kind, reopen Settings, and confirm each instance keeps its own fold state after individual and bulk changes. Check translated accessible names and hover titles, the slide animation and reduced-motion behavior, Counter chart sizing and live updates after reopening, Todo Tasks and Counter Balances controls, all four languages, and the smallest fitted window. The state helper test covers storage and instance isolation; the frontend build does not prove WebView animation or chart layout.

Live-check all five assembled Settings panels after the page move, including translation, Add-ons registered views, keyboard tabs, save/reopen behavior, and the native window controls. The frontend assembly test and production build do not exercise WebView focus or persistence.

The [Counter view backlog](../../addons/views/doc/backlog.md) covers the compact Behavior card, return choice, reset action, and persistence of idle and grace minutes; the [native notification backlog](../../../src-tauri/src/notifications/doc/backlog.md) covers popup delivery and return feedback.

Live-check Counter Chart beside Counting balances in the resizable Windows Settings window: Auto and fixed average gating, matching values across ranges and after panning, cursor line and readout, local-midnight quote rollover, positive/negative colors and zero-baseline percent, chart drag/wheel navigation, right-scale drag and double-click reset, Fit after panning, y-axis auto-scale, remembered average term after app restart, running pulse, Stop, confirmed Reset, selection between named balances, and reopening Settings. Exercise all supported languages and the smallest monitor-fitted width; confirm the stacked layout and Settings cards remain reachable.

Check an older profile with an empty Mouse palette key: Shortcuts should prompt for a key, General should keep the palette off until a distinct key is chosen, and selecting a key alone should not silently toggle the feature.

Verify the Mouse palette off-state hint follows the General switch and remains readable in all four languages. Confirm Settings titlebar drag, minimize, and close still work after the shared style extraction.

Check General's Replay tutorial button after a pending edit and a failed save, including keyboard access and all four languages. The [tutorial backlog](../../tutorial/doc/backlog.md) owns the full live guide checklist.

Live-check the Interaction activation select at the minimum Settings size in all four languages. Verify its short labels fit without the removed gray subtext, it remains visible for Ctrl, Alt, and Shift, keyboard selection works, every mode saves and restores after reopening, and typing shifted characters in Settings and the Todo editor works while the pointer is away. Confirm Near clock activates while Settings is still foreground when the pointer moves to the clock. Check a failed settings write restores the displayed mode.

Live-check the inspector card order for every add-on: management when present, Settings/Controls, then Appearance at the bottom. For Counter, confirm Display format and Direction glow fit in Appearance while Count up/down, Stop, and Reset remain in Controls. Test at the minimum Settings width and in all four languages.

Check the Counter + button at the minimum Settings width: the icon should center in a 40px target and retain a translated tooltip, accessible name, and visible keyboard focus.

Check short and long Counter names, plus Add, and row × controls at the minimum Settings width. Confirm the pencil follows the visible name, Default's × stays disabled, and the removal hover/focus state matches the rail.

Check the Counting balances side of Controls at the minimum Settings width: Add should remain visible beside its heading and row actions should fit without the removed hint.

Live-check the Counter Appearance slider at the minimum Settings size and in all four languages, including keyboard changes, 0/50/100% values, persistence after reopening, and no Counter Details button in the inspector or catalog.

Live-check Counter's Controls card at minimum Settings size and in all four languages: grouped actions and Reset must wrap without clipping. Display format in Appearance and the Reset dialog must remain keyboard accessible.

## Add-on content cards live acceptance

- **Title:** Verify Counter Balances and Todo Tasks cards in Windows Settings.
- **Problem or opportunity:** Frontend tests and Vite compilation cannot establish WebView2 table sizing, keyboard focus, or translated row fit.
- **Desired outcome:** Counter and Todo management remain usable without crowding the general Settings block.
- **Scope:** [settings.html](../../../windows/settings.html), [settings-workspace.css](../settings-workspace.css), and the registered [management fragments](../../addons/views/doc/architecture.md).
- **Acceptance criteria:** At the minimum Settings size and in all four languages, select and rename any Counter row, add and delete a nondefault balance, confirm Default cannot be deleted, inspect signed live values, and open/reset the selected balance. Check Todo add/edit/complete/undo/delete and archive disclosure after switching add-ons. Verify the table has no horizontal scrollbar, full long text remains available through tooltips and accessible labels, keyboard focus, restart persistence, and clock updates.
- **Dependencies and risks:** Requires a running Windows Tauri WebView and disposable settings data; preserve cross-window Counter events and Todo editor focus.
- **Verification:** Run `npm run tauri:dev` with disposable data, then exercise the above paths with pointer and keyboard.
- **Priority:** High before release because the new cards have not been observed in a native WebView.

Live-check Counter selection, name editing, deletion confirmation, and selected-only Reset at the minimum Settings size. Confirm a switch during an active count stops the prior balance, and reopening Settings preserves names and selection.

Live-check all four sidebar names in English, Simplified Chinese, Traditional Chinese, and Japanese at the default and narrow window widths. Confirm one-line names, full translated titles at the font-size floor, the General update badge, keyboard tab navigation, and no glyph or arrow overlap after switching languages.

## Wide preference pages live acceptance

- Check the category card spacing in Clock, Shortcuts, and General at the default 1280 × 700 size and at smaller monitor widths in all four languages. In Shortcuts, verify Timer rows are absent before Add, visible and disabled when Timer is added but off, usable when it is on, and absent again after Remove; reopen Settings to check persistence. Confirm Interaction selectors and System key combinations occupy the middle column on the same row as their names, while System switches and Change/Clear fit at right; confirm the gap across the Quit TopClock / Timer Start / Stop boundary matches other card gaps when Timer is present. Check recording and conflict states, keyboard focus, and scrolling or wrapping on smaller monitors. In Clock, confirm selects, switches, sliders, and color inputs have visible clearance from every row divider, including Time layout and the last rows in each category. Also confirm update status, display toggles, and desktop clock draft edits; there is no Settings preview card.

## Wide workspace live acceptance

- Check every member name and the Combined heading in English, Simplified Chinese, Traditional Chinese, and Japanese at the default window size and the narrow stacked layout. Confirm one-line labels, readable fitting, full-name tooltips at the minimum size, aligned switches, Split and Shared size usability, keyboard focus, and no overlap after switching languages or resizing the Settings window.

- **Title:** Verify selected Add-on inspector and rail in WebView2.
- **Problem or opportunity:** Build and frontend tests cannot show focus, clipping, pointer capture, or scroll behavior while the native window resizes.
- **Desired outcome:** Clicking a rail member opens its single editor in the middle; dragging a grip preserves reorder, combine, swap, split, and above/below behavior.
- **Scope:** [settings.html](../../../windows/settings.html), [workspace CSS](../settings-workspace.css), [selection and drag methods](../../addons/instance-editor.js), and [native window size](../../../src-tauri/tauri.conf.json).
- **Acceptance criteria:** Check empty, one, paired, and 16-instance layouts; the overview rail and Add catalog use the page width without clipping. Confirm the rail clock follows current time and the saved time layout, and check clock-edge highlighting for pointer and keyboard placement. Confirm Date, Region, Timer, Progress, Counter, and Todo controls remain readable on child pages, with paired Shared size and switches usable in the overview. Add opens the catalog and selects the new child; Remove deletes only its member and updates the sidebar; failed-save readback returns to a valid page. Check all four languages and keyboard focus at default and narrow window sizes.
- **Dependencies and risks:** Requires a live Windows WebView2 session and a disposable settings profile. Preserve tray, Ctrl input, persistence, and position restore.
- **Verification:** Run `npm run tauri:dev`, exercise pointer and keyboard paths, close/reopen Settings, and inspect the desktop clock on two displays when available.
- **Priority:** High before release because the changed rail is the pointer drop target.

## Todo live acceptance

- Live-check Settings Todo add/edit/complete/undo/delete, archive open/close and automatic refresh after three minutes, project/sort persistence, failed-save recovery, and paired add-ons with independent modifier-only flags.

The [parent Clock visibility acceptance](../../doc/backlog.md#clock-visibility-live-acceptance) covers the new Settings controls, including slider accessibility, half-hour switch appearance, desktop draft updates, save failure recovery, and restart persistence in a running WebView.

- [ ] Verify the Counter Reset warning, Cancel, Confirm, and resulting zero display in a live Windows Settings window. Inspect history deletion after Confirm and preservation after Cancel or a native error. Automated Rust tests cover deletion, while modal layout and cross-webview refresh remain open.

Verify the paired card's three switches in the live Settings WebView. With only one member enabled, Combined must appear and announce on; clicking it turns both off, and clicking again turns both on. Check rapid edits through the save queue, persistence after restart, and recovery from a failed save. The [parent combined add-on checklist](../../doc/backlog.md#combined-add-on-live-acceptance) also covers clock and preview centering.

The [parent frontend backlog](../../doc/backlog.md) tracks live Windows verification of tab navigation, failed-save recovery, display changes, and Settings close behavior. Those checks still need an interactive Tauri run after this refactor. There is no additional folder-specific implementation item.
Live-check the notification inbox and settings panel at the smallest fitted Settings size in all four languages. Verify the centered bell, missing divider, Clear all confirmation and disabled state during clearing, keyboard access and focus for the switches, readable wrapped labels and row spacing, chronological card order, Acknowledge and broad Timer Delete tooltip, badge counts outside the page, test notification, force overrides, snooze minutes, persistence, and native readback after a failed save. Confirm cards remain static and the icon-only bell does not interfere with the four-tab keyboard navigation.

- [ ] **Todo List live acceptance:** Live-check project deletion, connected transfer, sort persistence, archive refresh, and narrow Settings layout. The frontend build and automated tests cover static contracts, but cannot prove native WebView behavior.
- [ ] Open Settings from the tray after a fresh build and after reopening it; verify the Clock and Add-ons panels render, Todo sort choices work, and the window remains responsive. The initialization regression test covers the early getter exception but cannot observe WebView2 painting.

- [ ] Check selected sort persistence and fallback from older manual-sort preferences in the native Settings WebView.

- [ ] Check the softened Todo Tasks list in the native Settings WebView at narrow width, with long names, active and archived tasks, and keyboard focus.

- [ ] Verify title and Details alignment in the native Settings WebView for project and All tabs.

- [ ] Check long and multiline Details descriptions at minimum native Settings width.

- [ ] Inspect the compact Details line, wrapping, and disclosure focus in the native Settings WebView.
