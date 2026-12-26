# Tauri package backlog

Before release, run a packaged Windows smoke check for all eight moved page URLs, including first-launch tutorial and popup windows. Confirm tray, Ctrl interactions, Settings persistence, and clock position restore; build output checks alone cannot verify WebView2 loading.

The [native add-on backlog](../src/addons/doc/backlog.md) owns the packaged-app AFK live checks.

Verify the 500 × 580 undecorated tutorial window's fit, titlebar, drag, minimize, close, and focus in direct and packaged Windows builds, including a small monitor. Confirm the larger topmost guide can be moved away from every Settings target.

The [tutorial native acceptance](../src/tutorial/doc/backlog.md#first-run-and-replay-verification) includes a packaged check of the new WebView, capability, focus, and first-run persistence.

Check a packaged clock with the Counter set to hours and then days at 100 and 1,000 hours. Confirm the clock window grows with its text, Settings retains the choice after restart, and the balance remains intact; see the [frontend Counter checklist](../../src/doc/backlog.md#counter-live-windows-acceptance).

The resizable Settings window needs packaged and mixed-DPI edge-drag acceptance; see the [window backlog](../src/windows/doc/backlog.md#settings-monitor-fit-acceptance). No package migration is required.

## Following panel package acceptance

Verify the panel capability, transparency, focus behavior, Ctrl reveal and task clicks, inline placement and side fallback in a packaged Windows build, including mixed DPI and display reconnects. The isolated direct development build verified inline placement and complete/undo clicks on two clocks.

## Todo live acceptance

- Verify a packaged build includes `todo-editor.html`, opens and focuses it from menu/palette, migrates an existing Todo database, and keeps it in the expected redirected app config folder. Test an archived undo after restart.

The [frontend Clock visibility acceptance](../../src/doc/backlog.md#clock-visibility-live-acceptance) covers running direct and installed package checks, including restart, tray access while the content is hidden, and click-through.

- [ ] Verify the v1-to-v2 Counter database migration in a disposable packaged profile and confirm Reset leaves both history tables empty after restart. Unit migration tests pass; packaged AppData and downgrade behavior still need live verification.

- [ ] **Check packaged Counter storage:** In a disposable direct build and Store-identity package, locate the app config directory and verify `topclock.db` creation, first-run import, restart recovery, and uninstall behavior. The bundled SQLite build and Rust tests pass locally, but packaged AppData redirection and runtime behavior still need a live check.

Verify a direct and packaged build contains `palette.html`, grants its window capability, and can show the configured nonfocusable overlay without focus or mouse capture. Confirm one key release closes it and runs a selected action, while center release and Alt-Tab cancel. Include second monitors, mixed DPI, and restart with a disposable profile. The [native checklist](../src/doc/backlog.md#mouse-palette-native-input-acceptance) covers physical input and Settings behavior; this package check is high priority before release because Vite and Rust tests alone cannot prove installed WebView behavior.

Check the separate menu window on mixed-DPI displays and after monitor reconnects; the Rust geometry test covers arithmetic but not WebView focus or physical pointer behavior.


TODO 4's display windows and Windows identity binding are implemented. Physical multi-monitor verification remains in the [frontend backlog](../../src/doc/backlog.md).

Use this file for unfinished package-wide work. Describe the problem, desired outcome, scope, acceptance criteria, dependencies, risks, verification and priority as requested by [the template](../../templates/doc/backlog.md).

TODO 3's package permission and font enumeration updates are complete. The native module extraction is complete without package configuration changes; a live Windows smoke check remains in the [Rust application backlog](../src/doc/backlog.md). Review the existing [repository backlog](../../doc/backlog.md) against current source before adopting a proposal.

The add-on system uses existing Tauri window and event permissions. Timer clock-change resilience is tracked in the [Rust application backlog](../src/doc/backlog.md); dense stack fitting is tracked in the [frontend backlog](../../src/doc/backlog.md).

## MSIX installed-package validation

Include a Chinese or Japanese Windows UI language in the installed-package pass and confirm System default picks it on first launch and after restart. This verifies [locale.rs](../src/platform/locale.rs) under package identity alongside the existing startup and persistence checks.

- **Title:** Validate Store-signed installation and upgrades.
- **Problem or opportunity:** MakeAppx accepts the Store-identity manifest and a loose-registered development package works, but a Store-signed install and upgrade have not been exercised.
- **Desired outcome:** Startup, settings persistence, tray, windows, shortcuts, click-through, and upgrade behavior work from MSIX.
- **Scope:** [Build-Msix.ps1](../../scripts/Build-Msix.ps1), [startup.rs](../src/platform/startup.rs), configuration paths and package manifest.
- **Acceptance criteria:** Use the full checklist in the [MSIX plan](../../doc/feature/MSIX_STORE_PLAN.md), including in-place upgrade, Store update button and permission flow, and Windows Startup settings disable behavior. A new Store profile enables sign-in launch after its first settings save; an existing profile with startup off stays off after upgrade. Record the real data path and uninstall result.
- **Dependencies and risks:** Requires a certified Store candidate and test Windows installations; the user declined a self-signed certificate. GitHub publishes a portable ZIP during this validation period.
- **Verification:** Install two increasing MSIX versions, exercise the app, and run Windows App Certification Kit.
- **Priority:** High because build success alone cannot establish Store readiness.
Verify the packaged notification page and capability in both portable and Store builds on one and multiple displays. Check popup focus, transparent corners, sound output, and that no new filesystem permission is granted to the WebView.

- [ ] **Todo List live acceptance:** Run a packaged Windows check for editor fit, notification windows, tray, Ctrl input, settings persistence, and position restore. The frontend build and automated tests cover static contracts, but cannot prove native WebView behavior.
