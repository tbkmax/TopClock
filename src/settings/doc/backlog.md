# Settings page backlog

## Wide preference pages live acceptance

- Check the category card spacing in Clock, Shortcuts, and General at the fixed 1280 × 700 size and at smaller monitor widths in all four languages. In Shortcuts, verify Timer rows are absent before Add, visible and disabled when Timer is added but off, usable when it is on, and absent again after Remove; reopen Settings to check persistence. Confirm Interaction selectors and System key combinations occupy the middle column on the same row as their names, while System switches and Change/Clear fit at right; confirm the gap across the Quit TopClock / Timer Start / Stop boundary matches other card gaps when Timer is present. Check recording and conflict states, keyboard focus, and scrolling or wrapping on smaller monitors. In Clock, confirm selects, switches, sliders, and color inputs have visible clearance from every row divider, including Time layout and the last rows in each category. Also confirm update status, display toggles, and desktop clock draft edits; there is no Settings preview card.

## Wide workspace live acceptance

- **Title:** Verify selected Add-on inspector and rail in WebView2.
- **Problem or opportunity:** Build and frontend tests cannot show focus, clipping, pointer capture, or scroll behavior in the fixed native window.
- **Desired outcome:** Clicking a rail member opens its single editor in the middle; dragging a grip preserves reorder, combine, swap, split, and above/below behavior.
- **Scope:** [settings.html](../../../settings.html), [workspace CSS](../settings-workspace.css), [selection and drag methods](../../addons/instance-editor.js), and [native window size](../../../src-tauri/tauri.conf.json).
- **Acceptance criteria:** Check empty, one, paired, and 16-instance layouts; the selected inspector's Appearance and Settings cards scroll without clipping fields or action buttons. Confirm Date, Region, Timer, Progress (all three modes), Counter, and Todo use readable option spacing; Progress dates and percentage stay visually distinct from the bar sliders, and the shortened paired Shared size slider remains usable by pointer and keyboard. Add opens the middle catalog and selects the new member; each rail Remove target removes only its member; removal and failed-save readback choose a valid member; switches and shared size save. Check icon rendering, widened rail target spacing, Clock, Shortcuts, and General readability at the default size and when the monitor forces a narrower window, in all supported languages and with keyboard focus.
- **Dependencies and risks:** Requires a live Windows WebView2 session and a disposable settings profile. Preserve tray, Ctrl input, persistence, and position restore.
- **Verification:** Run `npm run tauri:dev`, exercise pointer and keyboard paths, close/reopen Settings, and inspect the desktop clock on two displays when available.
- **Priority:** High before release because the changed rail is the pointer drop target.

## Todo live acceptance

- Live-check Settings Todo add/edit/complete/undo/delete, archive open/close and automatic refresh after three minutes, configurable week horizon including values beyond one year, failed-save recovery, and paired add-ons with independent modifier-only flags.

The [parent Clock visibility acceptance](../../doc/backlog.md#clock-visibility-live-acceptance) covers the new Settings controls, including slider accessibility, half-hour switch appearance, desktop draft updates, save failure recovery, and restart persistence in a running WebView.

- [ ] Verify the Counter Reset warning, Cancel, Confirm, and resulting zero display in a live Windows Settings window. Inspect history deletion after Confirm and preservation after Cancel or a native error. Automated Rust tests cover deletion, while modal layout and cross-webview refresh remain open.

Verify the paired card's three switches in the live Settings WebView. With only one member enabled, Combined must appear and announce on; clicking it turns both off, and clicking again turns both on. Check rapid edits through the save queue, persistence after restart, and recovery from a failed save. The [parent combined add-on checklist](../../doc/backlog.md#combined-add-on-live-acceptance) also covers clock and preview centering.

The [parent frontend backlog](../../doc/backlog.md) tracks live Windows verification of tab navigation, failed-save recovery, display changes, and Settings close behavior. Those checks still need an interactive Tauri run after this refactor. There is no additional folder-specific implementation item.
