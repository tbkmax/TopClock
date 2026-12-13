# Display workflow

When a secondary display needs a clock, [manager.rs](../manager.rs) loads the bundled `windows/index.html` entry. It then follows the existing click-through, layout, and saved-position restore flow.

Removing or disabling a display destroys its clock's notification popup as well as its Todo panel. If no active clocks remain, reconciliation calls `notifications::clear_active_for_no_clocks` to clear the transient active popup ID; the durable notification stays in the inbox. Reconnecting a display creates a clock but does not change its saved position.

When a clock becomes active, reconciliation creates its optional hidden Todo panel; when the display is disabled or removed, it destroys the panel first. Clock digit dragging moves only the clock window and calls `save_clock_position` after release. Layout changes can adjust the native top-left to hold the visible digits still, then save the settled unmodified offset. The panel follows in the input monitor and never calls the position save command.

The display manager connects durable per-display preferences with transient clock windows. See the [parent workflow](../../doc/workflow_diagram.md) for application startup.

## Display records

```mermaid
classDiagram
    class DisplayInfo {
      id
      name
      primary
      enabled
      bounds
    }
    class ActiveDisplay {
      label
      bounds
    }
    class DisplayPreference {
      visible
      position
    }
    class ClockState {
      active_displays
      main_display_id
    }
    ClockState --> ActiveDisplay : current windows
    DisplayInfo --> DisplayPreference : ID selects saved choice
```

[mod.rs](../mod.rs) defines discovered and active records; [config/model.rs](../../config/model.rs) defines the durable preference. `ActiveDisplay` is not serialized.

## Reconcile connected monitors

```mermaid
sequenceDiagram
    participant Poll as manager.rs
    participant Discovery as discovery.rs
    participant State as ClockState
    participant Window as Clock Webview
    Poll->>Discovery: Enumerate monitors and saved visibility
    Discovery-->>Poll: DisplayInfo list
    Poll->>State: Compare active display map
    alt Disconnected or disabled
        Poll->>Window: Hide main or destroy secondary
        Poll->>State: Remove active record
    else Newly enabled
        Poll->>Window: Create or reuse, set click-through, position, show
        Poll->>State: Add active record
    else Bounds changed
        Poll->>Window: Restore saved relative position
        Poll->>State: Update bounds
    end
```

[manager.rs](../manager.rs) performs this loop; [positions.rs](../positions.rs) handles user-requested visibility and reset saves. The diagram omits unchanged displays and the emitted `displays-changed` event.
