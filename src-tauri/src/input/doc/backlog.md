# Native input backlog

Live-check notification popup Snooze and Stop without holding Ctrl, Alt, or Shift, including after opening Settings and after the popup WebView is reused. Confirm the clock and Todo panel still use their configured interaction key. Native tests cannot observe WebView2 input routing.

## Interaction activation live acceptance

In a live Windows session, exercise all three modes with Ctrl, Alt, and Shift while the pointer is far away, within 60 physical pixels of the clock, across the Todo panel, and inside the clock menu. Confirm Brief hold activates immediately near and after 250 ms far; Near clock activates near even if Settings still has focus, then deactivates after leaving the area. Type capitals and symbols in Settings and the Todo editor with the pointer away; those windows must keep keyboard input. Check an overlapping clock, mouse drag, release, repeated presses, two displays, tray actions, and position restore. Pure policy tests cannot prove WebView focus or physical hit testing.

## Following panel input acceptance

Check repeated Ctrl presses, panel task clicks, click-through on release, digit-only clock dragging, and interaction with palette and menu on a live desktop.

The [FIX8 native crash reproduction](../../doc/backlog.md#fix8-native-crash-reproduction) must use a new executable and compare any Windows event or Rust panic report with the tested build. Routine palette breadcrumbs are no longer written. The existing live pass-through acceptance below remains open.

## Live pass-through acceptance

- **Title:** Verify the grouped native input modules in an interactive session.
- **Problem or opportunity:** Rust tests check style reconciliation and parsing, but cannot reproduce the intermittent click-through trigger or prove physical palette focus and key release.
- **Desired outcome:** Released modifier always restores clock pass-through, while Ctrl interactions, shortcuts, and the palette retain their expected behavior.
- **Scope:** [interaction.rs](../interaction.rs), [palette.rs](../palette.rs), [hotkeys.rs](../hotkeys.rs).
- **Acceptance criteria:** Exercise idle use, Ctrl-drag/click/menu, modifier release, palette select/cancel, Alt-Tab, tray Settings/Quit, display hide/show, and restored positions. Record HWND style if pass-through fails.
- **Dependencies and risks:** Requires an interactive Windows session and a disposable settings profile; mixed-DPI checks need a second display.
- **Verification:** Run `npm run tauri:dev` and follow the [parent click-through and palette checklists](../../doc/backlog.md).
- **Priority:** High because input pass-through is central to ordinary desktop use.
