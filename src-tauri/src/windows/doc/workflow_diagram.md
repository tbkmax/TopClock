# Window and tray workflow

Recurring row Edit → `open_todo_editor(id, edit_future=true)` → existing focused editor request → the editor preselects This and future. Ordinary task actions omit the flag and preselect This occurrence. No new window is created; [Todo editor workflow](../../../../src/addons/todo-ui/doc/workflow_diagram.md) owns the field and save path.


When reconciliation creates a Todo panel, [addon_panel.rs](../addon_panel.rs) loads `windows/addon-panel.html` from the Vite bundle before the existing ready, position, and modifier flows. The configured menu, Settings, and editor windows likewise load `windows/*.html` paths.

After Settings is shown, fitted, and focused, `show_settings` sends `open-settings` to the tutorial WebView. The guide uses it only on its Open Settings step. Existing tray, menu, shortcut, and palette routes still converge on the same helper.

Opening Settings through the tray, menu, shortcut, or palette reaches `show_settings`. It reads the current monitor work area, fits the existing outer size at 64:35, clamps its position within the area, then focuses the restored window. Tauri's size call receives the corresponding client size after accounting for any native frame. A missing monitor or geometry read leaves the normal show path available. The Settings WebView retains its own selected add-on state and save queue; this native step changes only window geometry.

When a user drags any Settings edge or corner, the [native sizing subclass](../aspect_sizing.rs) receives `WM_SIZING`, adjusts the proposed outer rectangle to 64:35, and keeps the opposite dragged edge or corner anchored. Edges use the dragged dimension; corners project both dimensions onto the ratio in one continuous calculation, so successive resize messages do not switch axes. `WM_GETMINMAXINFO` supplies a DPI-aware minimum that can fit the current monitor work area. Other window messages continue through the normal subclass chain, and `WM_NCDESTROY` removes this callback. The UI layout reflows at its existing CSS widths; Settings size is not persisted.

`addon_panel::reconcile_for_clock` creates or removes the panel as Todo and display visibility change. The clock reports its Todo slot center and neighboring row bounds; the panel reports its rendered size. `sync_for_clock` places the panel in that slot when its full measured height fits, otherwise flips it beside the clock, clamps it within the monitor, and shows it only when ready. A show event starts the Alpine dropdown transition; a hide event resets it.

The Add Todo action asks Rust to show/focus the editor and sends an optional task payload. The editor submits to the Todo command and asks Rust to hide it. Menu dismissal and palette release retain their existing lifecycle.

The editor subscribes to `todo-editor-open` before reading `get_todo_editor_request`; the saved request covers a cold WebView. A newer event takes precedence over a late request read.

The menu and tray route actions into existing commands. See the [parent workflow](../../doc/workflow_diagram.md) for startup and display reconciliation.

The tray resolves the native effective language during construction and after a saved language change, then rebuilds its Quit menu item and tooltip. The shared action name is checked against the frontend catalog at build time; the tray remains usable before any WebView loads.

## Runtime relationships

```mermaid
classDiagram
    class ClockState {
      menu_open
      menu_request
    }
    class MenuRequest {
      id
      source
    }
    class WebviewWindow {
      label
    }
    ClockState --> MenuRequest : current request
    MenuRequest --> WebviewWindow : source window label
```

[menu_window.rs](../menu_window.rs) defines the request; [state.rs](../../state.rs) stores it. The separate `menu` Webview is configured by the [Tauri package](../../../doc/architecture.md).

## Quit route

```mermaid
sequenceDiagram
    participant Entry as Menu, tray, or shortcut
    participant Quit as window_commands.rs
    participant Counter as addons/counter.rs
    participant Displays as displays/positions.rs
    participant App as Tauri
    Entry->>Quit: quit_app
    Quit->>Counter: Checkpoint and stop running Counter
    alt Save fails
        Counter-->>Quit: Error; keep app running
    else Save succeeds
        Quit->>Displays: Save current clock positions
        Quit->>App: Exit
    end
```

[window_commands.rs](../window_commands.rs) is the common explicit Quit path. A separate Tauri exit-request hook in [lib.rs](../../lib.rs) also checkpoints Counter before another exit request completes.

## Todo List improvement flow (2026-12-13)

Settings or menu opens the editor → native command stores the request and emits `todo-editor-open` → editor reads the request and sends scoped task commands.
