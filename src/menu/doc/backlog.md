# Clock menu backlog

- [ ] **Title:** Verify menu actions and fitting in a live WebView. **Problem or opportunity:** The build cannot prove transparent-window bounds or pointer behavior. **Desired outcome:** Actions, choices, and switches work at display edges without clipping or changing clock input. **Scope:** [menu.js](../menu.js), [menu.css](../menu.css), shared surface measurement, and native menu positioning. **Acceptance criteria:** Open via the configured modifier, expand choices and add-on switches, test success, cancellation and rejected actions, close and restore click-through, and fit on each display edge. **Dependencies and risks:** Use a disposable profile for setting changes; mixed DPI needs a suitable display setup. **Verification:** Run `npm run tauri:dev` and inspect a packaged build. **Priority:** Medium before release because native geometry is not covered by the Vite build.

See the [parent backlog](../../doc/backlog.md) for cross-window acceptance.
