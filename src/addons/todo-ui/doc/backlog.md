# Todo window UI backlog

- [ ] Open future-scoped Edit from the Recurring tab, change a series, and confirm future occurrences update while completed history stays. Open a normal task Edit to confirm one-occurrence default, then check focus, Escape, and hidden/reopened editor behavior on Windows.


- [ ] In a live editor, complete a linked prerequisite while editing another task, then reopen and save the dependent task. Confirm the completed task is absent from Depends on, its saved link remains in the graph, and Undo makes it eligible again.

- [ ] In the native 500×600 editor, check Add and Edit in all four languages: section summaries, saved values after collapse/reopen, recurrence scope and disabled controls, long dependency names, dropdown placement, scrolling, keyboard focus, and fixed Save visibility.

- [ ] Check focused editor dropdown focus, translated choices, and disabled recurrence controls in a live Windows WebView after the shared UI move.

- [ ] Live-check the shared checkbox's focus, checked, disabled, and reduced-motion states in editor and project-deletion views.

- [ ] Confirm the shared Todo spacing values still suit the floating panel and focused editor after Tasks adopted larger section gaps.

- [ ] Check the taller editor form with long dependency names and all four languages at the smallest native window size; confirm one scrollbar and reachable Save action.

- [ ] In the native editor, check checkbox focus, disabled recurrence choices, long dependency text, and reduced-motion behavior.

- [ ] In the native editor, check long dependency names, checkbox targeting, graph growth, and one scrollbar with many related tasks.

- [ ] Live-check the shared dropdown with keyboard and pointer in both Todo windows, including disabled recurrence, long translated options, and menus near the bottom of the screen.

- [ ] **Title:** Verify Todo panel and editor in running Windows builds. **Problem or opportunity:** The frontend build cannot prove pointer access, fit, or native cross-window event timing. **Desired outcome:** The panel and editor behave as before the file move. **Scope:** Both pages in this folder, the [Todo store](../../todo-store.js), and native panel/editor windows. **Acceptance criteria:** Check modifier reveal and release, complete/undo, detail and edit, quick add from menu and palette, long names and scrolling, second-display fit, persistence after restart, and clock position restore. **Dependencies and risks:** Use a disposable task profile; mixed DPI requires a suitable setup. **Verification:** Run `npm run tauri:dev` and inspect a packaged build. **Priority:** Medium before release because real pointer and window behavior remains unverified.

See the [parent add-on backlog](../../doc/backlog.md) for shared Todo checks.

- [ ] **Todo List live acceptance:** Live-check editor height, scrolling, graph insertion, and cross-window refresh after scoped edits. The frontend build and automated tests cover static contracts, but cannot prove native WebView behavior.

- [ ] Live-check panel colors and row order after project edits and deletions.

- [ ] Live-check the Organize summary with long descriptions and translations in the focused editor.
