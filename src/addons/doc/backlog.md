# Frontend add-on host backlog

- [ ] Confirm the registered Counter workbench composes once at runtime and that its nested balance table remains interactive after changing add-ons and returning. Check the existing Counter command and chart history paths in a native Settings session.

## Todo query live check

- **Title:** Confirm project, search, sort, and archive results after removing dated-task controls.
- **Problem or opportunity:** Pure query tests do not cover Settings state changes and the floating Sort dropdown.
- **Desired outcome:** Active and archived rows reflect project, search, and sort choices, including the project-name sort.
- **Scope:** [query](../todo-query.js) and [Settings Todo state](../../settings/settings-todo.js).
- **Acceptance criteria:** Check All and named projects, search, each Sort choice, and archive.
- **Dependencies and risks:** Use disposable tasks with and without due dates.
- **Verification:** Test in the Windows Settings WebView after the frontend query tests pass.
- **Priority:** Medium because an inconsistent query could make tasks appear missing.

## Installed child-page state

- **Title:** Check add-on child pages against native add/remove events.
- **Problem or opportunity:** Static tests cannot show a sidebar update or inspector fallback after a native Settings readback.
- **Desired outcome:** Each configured instance has one child item; removal closes only the matching page.
- **Scope:** [instance editor](../instance-editor.js) and [Settings navigation](../../settings/settings.js).
- **Acceptance criteria:** Add and remove single and paired members, including disabled instances; reopen Settings and confirm ordering, child entries, and pair data match saved state.
- **Dependencies and risks:** Use disposable data so removing an instance does not erase a user's setup.
- **Verification:** Run in `npm run tauri:dev` and reopen Settings after each change.
- **Priority:** High because navigation must match the persisted instance list.


- [ ] Confirm new Todos appear first in All and named projects while explicit Manual order still follows saved positions.

## Todo UI live acceptance

- [ ] Live-check search across project names, descriptions, archived tasks, and quoted multiword tags in Settings.

Live-check Timer icon actions against the clock menu and Mouse palette after switching modes and reopening Settings. Confirm native session events keep the Settings countdown face and desktop digits synchronized, including unpadded `1:00` on the desktop add-on, and that the inline preset and warning card appears only in countdown mode.

The Todo page-folder move is complete. Keep the existing live Todo panel and editor acceptance items below open until checked in a running Windows build.

Live-check registered add-on controls in the assembled Settings page after the window URL move. The static composition test covers slots and controls, while native WebView interaction remains to verify.

The [native Counter backlog](../../../src-tauri/src/addons/doc/backlog.md) tracks multi-window AFK checks. Verify the optional Behavior slot disappears when selecting another add-on and leaves Appearance last.

Live-check chart teardown and re-creation when switching Counter to another add-on and back, including a remembered Auto or fixed average choice, live quote, cursor readout, running pulse, and a hidden or minimized Settings window. The [Settings checklist](../../settings/doc/backlog.md) tracks the full visual acceptance.

Confirm the built Counter inspector has no empty Settings fragment, keeps its Controls actions, and shows Display format in Appearance. Recheck other add-ons' registered Settings fields after the optional-view change.

Live-check the optional Counter Appearance fragment after selecting different add-ons, including a paired Counter. Confirm the catalog has no Counter Details button, Timer has its inline preset card, and Progress retains its Details dialog.

Live-check the optional Balances and Tasks cards in the Windows Settings WebView, including add-on switching, Counter event updates, and Todo archive refresh. The [Settings acceptance item](../../settings/doc/backlog.md#add-on-content-cards-live-acceptance) owns the full checklist.

Live-check cross-window Counter collection events when Settings switches balances while the clock menu is open. Confirm the clock keeps the selected numeric value and the menu starts only the current selection.

The [view backlog](../views/doc/backlog.md) tracks live checking of fitted names in all supported languages and the narrow Settings layout.

The selected-inspector and rail drag acceptance is tracked in the [Settings backlog](../../settings/doc/backlog.md#wide-workspace-live-acceptance). It includes pair movement, clock-edge highlighting and placement, member selection, Add and Remove, icon rendering, and a narrow monitor-fitted window.

## Following Todo panel acceptance

Check that Todo actions and snapshots stay in sync across the panel, Settings, and editor during repeated Ctrl reveal and display reconnects.

## Todo live acceptance

- Verify menu and palette Add Todo routing, cross-window complete/undo/delete snapshots, and archive refresh in live WebViews, especially editor focus and stale action handling. Existing host tests cover registry and pure visibility but cannot prove native window activation.

- [ ] Verify a running Counter snapshot stays in sync between clock, Settings preview, and a second display through sleep/resume and an OS clock correction. Check that a confirmed Stop displays the database's frozen result and that repeated action IDs do not create a second run. Automated frontend and Rust tests cover the calculation and deduplication separately; WebView delivery timing remains a live check.

The add-on test-file split is complete. New built-in add-ons can add a matching file in [tests/](../tests/) without updating the npm script. The live WebView checks below remain open.

The 2026-11-17 import move is complete. Existing live WebView checks below remain open for add-on labels and events; there is no new add-on action or state item from the localization refactor.

The [palette live acceptance](../../palette/doc/backlog.md) must verify that one key release runs the chosen host action, while a center release cancels. Check compact paired sector labels, the bounded full-label readout for Japanese and other long names, switches, stale-selection checks, and session events against the existing clock menu. It adds no new add-on kind; physical input and window checks are tracked in that folder and the [frontend backlog](../../doc/backlog.md#mouse-palette-live-windows-acceptance).

Check separate Combined-marked member switch names, mixed pair states, multiple Progress instances, and native event refresh in a running WebView. The [frontend Add-on menu checklist](../../doc/backlog.md#add-on-menu-live-verification) covers the physical menu, persistence, and click-through checks; the controller test covers list composition and command routing.

Verify Counter actions across the clock menu, Settings, a paired row, and a second display in a live Windows session. Confirm the menu contains Count up, Count down, and Stop, with Reset only in Settings; adjust Direction glow in Counter Appearance after adding Counter and confirm the catalog has no Counter Details action. Inspect both manual formats at 100 and 1,000 hours, including saved choice, older empty options, and native window growth; compare running/stopped text plus the adjustable active direction glyph glow in both the clock and preview. Check both pair orders, shared 0/50/100% intensity, the 50% match to the Ctrl-held clock, restart persistence, and a sign reversal while counting. This extends the [frontend Counter checklist](../../doc/backlog.md#counter-live-windows-acceptance).


Timer mode and preset routing pass frontend tests; verify its event ordering and cross-window labels in the [Timer menu live Windows checklist](../../doc/backlog.md#timer-menu-live-windows-acceptance). A physical menu and write-failure profile are still needed.

The Region city/country search and exact-ID selection have a focused unit test, including country coverage for every zone reported by the test runtime. Pointer, keyboard, language switching, paired-card, and saved-value behavior still need the [live Add-ons dashboard check](../../doc/backlog.md#add-on-dashboard-live-verification).

Pair operations, a horizontal swap, independent member toggles, binary Combined behavior, and lone-member scale have regression tests. Physical pointer capture, group control focus when only one member is on, the two-column Settings layout, menu/palette switching, and two-display synchronization remain in the [frontend combined add-on acceptance](../../doc/backlog.md#combined-add-on-live-acceptance).

The separate menu host still needs physical pointer and multi-display acceptance for action dispatch and live label updates. See the [frontend checklist](../../doc/backlog.md#separate-menu-live-acceptance).


See the [frontend backlog](../../doc/backlog.md) for the full native WebView and multi-display acceptance checks.

The Progress preset menu needs the same live cross-window synchronization check: restart one of two countdowns from a preset while Settings is open and verify both instance buttons, the other session, and every clock. See [frontend preset acceptance](../../doc/backlog.md#progress-preset-menu-live-acceptance).

## Live action synchronization

- **Title:** Verify add-on actions in multiple running webviews.
- **Problem or opportunity:** Unit tests cover routing and stale events, but cannot prove native WebView event delivery or modifier input.
- **Desired outcome:** Timer and at least two Progress countdowns remain independent and synchronized in the clock, Settings, and a second display.
- **Scope:** [controller.js](../controller.js), [state.js](../state.js), [native-adapter.js](../native-adapter.js), and both Alpine pages.
- **Acceptance criteria:** Modifier-click targets one instance; drag suppresses click; Settings actions flush drafts first; Timer Reset appears only when enabled; closing the menu restores click-through; restart restores sessions.
- **Dependencies and risks:** Requires an interactive Windows desktop, a disposable settings profile, and a second display for cross-window coverage. Preserve current command and event names.
- **Verification:** Run `npm run tauri:dev` and exercise the cases above, including immediate Start/Pause button updates, a failed settings write, and release/restart. The add-on host unit test covers independent reactive labels and native event updates; live WebView behavior remains open.
- **Priority:** High before release because static tests cannot verify native input and event timing.

- [ ] **Todo List live acceptance:** Live-check cross-window Todo snapshot updates and editor changes while the clock panel is open. The frontend build and automated tests cover static contracts, but cannot prove native WebView behavior.

- [ ] Live-check project and sort choices in Settings and the on-top panel, including deleted projects and saved older manual sort values.
