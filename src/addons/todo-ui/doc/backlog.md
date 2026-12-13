# Todo window UI backlog

- [ ] **Title:** Verify Todo panel and editor in running Windows builds. **Problem or opportunity:** The frontend build cannot prove pointer access, fit, or native cross-window event timing. **Desired outcome:** The panel and editor behave as before the file move. **Scope:** Both pages in this folder, the [Todo store](../../todo-store.js), and native panel/editor windows. **Acceptance criteria:** Check modifier reveal and release, complete/undo, detail and edit, quick add from menu and palette, long names and scrolling, second-display fit, persistence after restart, and clock position restore. **Dependencies and risks:** Use a disposable task profile; mixed DPI requires a suitable setup. **Verification:** Run `npm run tauri:dev` and inspect a packaged build. **Priority:** Medium before release because real pointer and window behavior remains unverified.

See the [parent add-on backlog](../../doc/backlog.md) for shared Todo checks.
