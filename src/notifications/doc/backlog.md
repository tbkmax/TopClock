# Notification popup backlog

- [ ] **Title:** Check popup rendering and actions on Windows displays. **Problem or opportunity:** Automated frontend checks cannot show transparent WebView compositing, pulse, or native placement. **Desired outcome:** The same notice remains readable and actionable on each display. **Scope:** [notification-popup.js](../notification-popup.js), [notification.css](../notification.css), and native notification windows. **Acceptance criteria:** Check Timer and Counter variants, ordinary button clicks, countdown and return result, reduced motion, all supported languages, display-edge fit, and unchanged Settings inbox. **Dependencies and risks:** Requires live Windows displays and a disposable notification history. **Verification:** Run `npm run tauri:dev`; repeat on a packaged build and second display when available. **Priority:** Medium before release because visual and input behavior cannot be established by the build.

The [parent backlog](../../doc/backlog.md) tracks shared window checks.

- [ ] **Todo List live acceptance:** Live-check queued Todo notices, Review while another popup is active, and reopen after restart. The frontend build and automated tests cover static contracts, but cannot prove native WebView behavior.
