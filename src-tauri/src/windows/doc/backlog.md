# Window and tray backlog

- [ ] Open a recurring series from Settings on Windows and verify the editor focuses, selects This and future, saves, and returns to the same Settings tab. Repeat ordinary task Edit to verify its one-occurrence default; check Ctrl interaction and tray Settings access.


Live-check the tray's localized Quit and Settings tooltip names after changing languages, including Simplified Chinese. The build-time parity check covers text equality but not native menu refresh or WebView focus.

Include the moved `windows/addon-panel.html` path in the existing live panel acceptance check. Verify first load, reveal, Ctrl interaction, and cleanup; compilation does not confirm WebView2 loading.

The [tutorial native acceptance](../../tutorial/doc/backlog.md#first-run-and-replay-verification) includes tray and menu routes while the guide is open; verify the guide receives Open Settings without stealing focus from native controls.

## Settings monitor-fit acceptance

- **Title:** Check proportional Settings resizing on small and mixed-DPI displays.
- **Problem or opportunity:** Geometry and Win32 message tests pass, but the full Tauri window, WebView layout, and focus need live observation.
- **Desired outcome:** Settings opens fully within each current monitor at its configured size when it fits, and keeps all controls reachable at a smaller 64:35 size when the monitor requires it.
- **Scope:** [window_commands.rs](../window_commands.rs), [Tauri window config](../../../tauri.conf.json), and the [frontend workspace](../../../../src/settings/settings-workspace.css).
- **Acceptance criteria:** Open from tray and clock menu on 1024px and mixed-DPI displays; drag all four edges and corners and confirm smooth continuous corner motion, the 64:35 ratio, anchored opposite edge, readable scrolling controls, and on-screen reopen. Then close, reopen, disconnect a display, and reopen. Check titlebar focus, Ctrl click-through, tray access, settings persistence, and clock position restore.
- **Dependencies and risks:** Needs a live Windows desktop and a disposable profile; mixed-DPI movement and the narrowest monitor-fit height need visual confirmation.
- **Verification:** Run `npm run tauri:dev` and repeat in a packaged build before release.
- **Priority:** High because clipped Settings controls would block configuration on smaller monitors.

## Following panel live acceptance

Verify panel reveal, click-through, shadow paint, clear-slot alignment, side fallback around adjacent rows, screen-edge fitting, and cleanup on Todo disable or display removal. A two-clock dev run confirmed clear-slot placement and task click actions; packaged and mixed-DPI checks remain.

## Todo live acceptance

- Verify editor focus from menu and palette, Escape/cancel, repeated opens, and that closing it does not affect tray or clock click-through.

## Live window acceptance

- **Title:** Verify menu, Settings, tray, and topmost behavior after regrouping.
- **Problem or opportunity:** Geometry and topmost tests cannot prove Webview focus, tray dispatch, or interaction with another topmost application.
- **Desired outcome:** Existing window routes work without focus theft or loss of click-through.
- **Scope:** [menu_window.rs](../menu_window.rs), [window_commands.rs](../window_commands.rs), [tray.rs](../tray.rs), [topmost.rs](../topmost.rs).
- **Acceptance criteria:** Open and dismiss the menu; open Settings from menu/tray; save edits; exercise topmost recovery, Ctrl interaction, normal Quit, and restart with positions restored.
- **Dependencies and risks:** Requires an interactive Windows desktop and a disposable profile. The original intermittent topmost trigger may require the affected third-party application.
- **Verification:** Run `npm run tauri:dev` and use the [parent native checklist](../../doc/backlog.md#native-refactor-smoke-verification).
- **Priority:** High because focus and input regressions would interrupt ordinary desktop use.

- [ ] **Todo List live acceptance:** Live-check editor focus and fit from Settings, menu, and palette on small and mixed-DPI screens. The frontend build and automated tests cover static contracts, but cannot prove native WebView behavior.
