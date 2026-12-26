# Tutorial frontend backlog

The guide's shared catalog migration is complete. Native guide fit and control-name acceptance remain open for all four supported languages; see the [localization backlog](../../i18n/doc/backlog.md).

Live-check the palette on → use sequence, including a skipped enable step, an older profile with no saved key, and replay from an existing profile. Confirm Finish reflects the saved state and the chosen key works after completion.

During the live guide check, verify titlebar drag, minimize, close, keyboard focus, and the completion notice when Mouse palette is off. Reopen from General after minimizing and confirm the welcome screen is restored.

## Live guide acceptance

- **Title:** Verify every guide step in a running Windows WebView.
- **Problem or opportunity:** Frontend tests verify pure step checks and Vite bundles the page, but native input, focus, cross-window event timing, and translated layout are not proven.
- **Desired outcome:** A new profile can finish or skip the tutorial; an existing profile can replay it without losing settings.
- **Scope:** [tutorial.html](../../../windows/tutorial.html), [tutorial.js](../tutorial.js), [presentation.js](../presentation.js), [steps.js](../steps.js), the existing action reporters, and the [native tutorial](../../../src-tauri/src/tutorial/doc/backlog.md).
- **Acceptance criteria:** On a disposable profile, complete each step using the real controls; add Date from an empty catalog, return from each new detail page through the Add-ons tab, then move, combine, and split on the centered overview. Check existing-add-on replay and all four translated control names. At 500 × 580, confirm every action and hint fits without scrolling at normal text size in English, Simplified Chinese, Traditional Chinese, and Japanese; verify keyboard scrolling remains possible at enlarged text sizes. Also check Skip and arrow-labeled Back/Continue at each step; change language before Start; close and replay from General; retry after a rejected settings save. Check keyboard focus, a small display, multiple displays, click-through, tray access, Timer session, and position restore after restart.
- **Dependencies and risks:** Requires an interactive Windows desktop and disposable app configuration. A topmost guide window can overlap Settings on small displays; confirm all targets remain reachable by moving the guide window.
- **Verification:** Run `npm run tauri:dev` with a disposable config directory and repeat the core flow in a packaged build.
- **Priority:** High before release because the guide crosses native WebViews and input behavior.
