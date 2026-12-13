# Display backlog

The live display acceptance should include first load of `windows/index.html` on secondary monitors after this URL move. Confirm click-through and position restore after reconnect and restart.

Live-check disconnect, disable, reconnect, and mixed-DPI movement while a notification popup is open. Confirm no orphan popup remains, the service's active slot clears when the last clock disappears, and the stored alert can still be acknowledged from Settings.

## Following panel and anchor acceptance

Check display disable/reconnect, clock drag, reset positions, restart restore, and mixed-DPI panel fitting with physical monitors. Verify a long Ctrl hold never persists a temporary modifier-only clock layout.

## Live display acceptance

- **Title:** Verify display reconciliation and position restore on Windows.
- **Problem or opportunity:** Unit tests cover position arithmetic, while physical reconnect, mixed DPI, and Webview input behavior require a desktop session.
- **Desired outcome:** Each enabled monitor shows the intended clock, with its saved position and click-through behavior after restart and reconnect.
- **Scope:** [manager.rs](../manager.rs), [positions.rs](../positions.rs), and [input interaction](../../input/interaction.rs).
- **Acceptance criteria:** Check primary and secondary windows, disabled displays, Ctrl-drag and reset, monitor disconnect/reconnect, Settings visibility, and restart with a disposable profile.
- **Dependencies and risks:** A second physical display and interactive Windows session are required. Preserve the user's existing settings during the check.
- **Verification:** Run `npm run tauri:dev` and follow the [parent native checklist](../../doc/backlog.md#native-refactor-smoke-verification).
- **Priority:** High because display restoration is user-visible and cannot be established by unit tests alone.
