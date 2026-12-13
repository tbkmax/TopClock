# Capability workflow

The undecorated tutorial page requests `start-dragging` from its titlebar and `minimize` from its button. The tutorial capability admits those calls for the tutorial WebView; close still goes through `finish_tutorial` and its caller-label check.

The tutorial WebView uses core access from [tutorial.json](../tutorial.json) to read settings, set its welcome language, and finish itself. Clock, menu, and palette pages use the already permitted targeted event emission to report completed actions. Native command caller-label checks protect replay and finish; see [tutorial architecture](../../src/tutorial/doc/architecture.md).

When Todo is enabled, the display manager creates `addon-panel-todo-{clock-label}`. Tauri matches it to `addon-panel.json`, allowing its page to read settings and Todo snapshots and report content size. The page has no frontend window positioning permission; Rust handles native show/hide and screen fitting. A registered future panel kind can use the same native lifecycle and positioning path.

The menu and palette invoke the native editor command, which focuses the hidden WebView. The editor's core command and event access passes through the shared capability entry; Rust, not frontend window geometry APIs, controls show and hide.

This directory holds JSON configuration, not classes, so no class diagram applies.

```mermaid
sequenceDiagram
    participant UI as Frontend window
    participant Tauri as Tauri permission check
    participant API as Window or event API
    UI->>Tauri: Request permitted operation
    Tauri->>Tauri: Check default.json for window and permission
    alt Allowed
        Tauri->>API: Perform operation
    else Not allowed
        Tauri-->>UI: Reject request
    end
```

The shared allowlist is in [default.json](../default.json). Window size and position operations by [main.js](../../../src/clock/main.js) pass through this check for `main` and runtime `clock-*` windows. The separate `menu` webview receives the same capability for Tauri commands and events; Rust fits its native window to the display. [palette.json](../palette.json) additionally lets only the [palette WebView](../../../src/palette/palette.js) hide itself after release; the native [monitor](../../src/input/palette.rs) closes on key release and owns any brief error reveal. The diagram describes the configuration's role; Tauri implements the permission check outside this repository's source.
When a Timer alert is delivered, Rust creates a `notification-*` WebView matched by `notification.json`. The bundled page listens for the show event and asks Rust for the current record on first load. Native commands verify the caller's popup label for popup-only actions, and an active-ID check makes stale display copies harmless.
