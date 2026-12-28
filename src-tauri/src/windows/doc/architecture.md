# Window and tray architecture

The [Todo editor command](../window_commands.rs) now accepts an optional `edit_future` request flag. The Recurring tab supplies it when opening an active occurrence; other callers keep the one-occurrence default. The window, focus, and click-through policies are unchanged. See [Todo editor UI](../../../../src/addons/todo-ui/doc/architecture.md).


The [Todo panel registry](../addon_panel.rs) now points to the bundled [windows/addon-panel.html](../../../../windows/addon-panel.html) page. Its panel label, click-through policy, geometry, and readiness state remain unchanged.

`show_settings` now reports a successful Settings open to the [tutorial](../../tutorial/doc/architecture.md), including tray and menu routes. The tutorial module owns its separate window; Settings fitting, tray action routing, and clock positions remain in this folder.

[aspect_sizing.rs](../aspect_sizing.rs) owns the Settings window's 64:35 outer-bounds ratio. Its Win32 subclass handles `WM_SIZING` for all eight native edge and corner directions and sets a DPI-aware minimum through `WM_GETMINMAXINFO`. Horizontal and vertical edges drive their respective dimensions; corner drags project both proposed dimensions continuously onto the ratio, avoiding a per-message choice between axes. The preferred minimum is 768 × 420 logical pixels; it reduces to the monitor work area when needed. The subclass is installed on the window's UI thread and removed when the native window is destroyed. [window_commands.rs](../window_commands.rs) uses the same ratio calculation when opening Settings, fits its physical outer bounds into the current monitor work area, and keeps its position inside that area, including negative desktop coordinates. Neither path changes saved clock positions or click-through.

`addon_panel.rs` holds a registered kind/page list, so a future add-on can use the same native lifecycle, measured sizing, modifier behavior, and display fitting without adding another window manager. Layout readiness is keyed by panel label, keeping panels independent.

[window_commands.rs](../window_commands.rs) opens and focuses the preconfigured Todo editor, optionally loading one active task for editing. Only that WebView can invoke its hide command. The menu, tray, and Settings window behavior remains under their existing commands.

[tray.rs](../tray.rs) keeps native menu and tooltip strings for the four supported languages. Its shared Quit and Settings names are checked against the [frontend locale catalogs](../../../../src/i18n/locales/doc/architecture.md) by the [localization gate](../../../../scripts/check-i18n.mjs). Language changes still update the tray through `update_language`; no frontend WebView is needed to construct its menu.

The pending editor request is retained in [ClockState](../../state.rs) so a first show cannot lose its add/edit payload before the hidden WebView registers an event listener. Hiding the editor clears that request.

This folder owns the separate clock menu, Settings window commands, tray actions, and topmost recovery. The [Rust application architecture](../../doc/architecture.md) describes their startup wiring and shared state.

| File | Responsibility |
| --- | --- |
| [addon_panel.rs](../addon_panel.rs) | Hidden per-clock Todo panel lifecycle, content sizing, display-edge fitting, and click-through |
| [aspect_sizing.rs](../aspect_sizing.rs) | Settings aspect ratio, native drag constraints, DPI-aware minimum, and monitor fit |
| [menu_window.rs](../menu_window.rs) | Menu request state, anchor/display fitting, show and close commands |
| [window_commands.rs](../window_commands.rs) | Settings visibility, folder/release actions, and common quit path |
| [tray.rs](../tray.rs) | Tray construction, Settings/Quit actions, and language refresh |
| [topmost.rs](../topmost.rs) | Native topmost recovery for visible clock HWNDs |
| [mod.rs](../mod.rs) | Module declarations |

Menu requests and panel layout are transient in `ClockState`; saved settings and positions live in [configuration](../../config/doc/architecture.md). [addon_panel.rs](../addon_panel.rs) creates one hidden Todo panel for each enabled clock, fits its measured surface in the configured slot when clear, and uses a side fallback when an adjacent row or display edge blocks that slot. It toggles native click-through with the configured modifier and never saves or changes clock geometry. `window_commands::quit_app` checkpoints Counter through [add-ons](../../addons/doc/architecture.md), then exits. Positions are saved by explicit drag/layout paths in [displays](../../displays/doc/architecture.md). The [input monitor](../../input/doc/architecture.md) calls topmost recovery and observes menu dismissal.

Windows handles and Tauri Webviews are local OS boundaries. Opening the release page is restricted to direct builds; packaged builds use the Store update commands in [platform](../../platform/doc/architecture.md). No new window capability or command name was introduced by this grouping.

## Todo List improvements (2026-12-13)

The Todo editor command passes the requested project with an optional active task so creation starts in the chosen Settings project. The existing focused editor window is reused and hidden after saving.
