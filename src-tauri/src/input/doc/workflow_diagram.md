# Native input workflow

When a notification popup is visible, the 30 ms clock poll keeps it inset from the monitor's bottom-right work area and ensures it accepts ordinary clicks. It does not extend the near-clock interaction area or require the configured key. Hiding the clock hides its popup.

On each visible poll, [interaction.rs](../interaction.rs) reads the configured key and activation mode, foreground window, cursor, and native clock bounds. It starts a hold timer on a new press. Immediate activates at once; Brief hold activates at once near the clock or after 250 ms away; Near clock activates only nearby. A visible Todo panel or this clock's menu extends the near area, and a held mouse button retains an active drag. Settings and Todo editor focus suppresses activation while the pointer is away, even after the hold timer expires; moving near can activate on the same press. The effective state drives clock/panel click-through and `ctrl-state`. Hiding a clock resets the timer and re-publishes state when shown.

Each visible clock monitor polls the configured modifier every 30 ms. It reconciles clock and following panel click-through, sends modifier changes to both WebViews, and asks the panel to follow the clock within display bounds. Hiding the clock hides its panel. Clock position persistence is initiated by the frontend drag/layout path, not by this polling loop.

The palette lifecycle emits WebView events but writes no diagnostic activity file. A Rust panic can create a report through [diagnostics.rs](../../diagnostics.rs); a native crash requires separate Windows evidence. The [parent diagnostic workflow](../../doc/workflow_diagram.md#local-rust-panic-reports) shows the crash-only path.

The two monitors run independently and read shared settings. The [parent workflow](../../doc/workflow_diagram.md) covers application startup.

## Ownership

```mermaid
classDiagram
    class ClockState {
      config
      hotkey_errors
      active_displays
    }
    class ShortcutSettings {
      interaction_modifier
      palette_key
    }
    class WebviewWindow {
      label
    }
    ClockState --> ShortcutSettings : saved config
    WebviewWindow --> ClockState : monitor reads settings
```

[state.rs](../../state.rs) owns runtime state; [config/model.rs](../../config/model.rs) owns the saved keys. Each clock has an [interaction monitor](../interaction.rs); the [palette monitor](../palette.rs) is application-wide.

## Clock modifier and click-through

```mermaid
sequenceDiagram
    participant Key as Windows input
    participant Monitor as interaction.rs
    participant Window as Clock HWND
    participant Config as ClockState.config
    Key->>Monitor: Modifier and cursor sample
    Monitor->>Config: Read configured modifier
    Monitor->>Window: Compare actual click-through style
    alt Style differs from desired state
        Monitor->>Window: Set WS_EX_TRANSPARENT state
    end
    Monitor-->>Window: ctrl-state and proximity events
```

The frontend drag/layout path saves display-relative clock position; the monitor does not. The monitor also invokes Timer and Progress completion checks. Menu dismissal and palette cancellation have their own paths in [interaction.rs](../interaction.rs) and [palette.rs](../palette.rs); the diagram focuses on the clock's pass-through invariant.
