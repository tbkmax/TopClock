# Shared frontend UI workflow

Clock or Todo saved percentage → page sets `--glass-surface-alpha` → [glass-surface.css](../glass-surface.css) paints only the background at that alpha. The Windows reduced-transparency media rule retains the existing solid fallback; it does not change the saved percentage. Notification uses the same default 84% fill without a setting.

Settings or Todo editor select → `x-dropdown` observes native options and reads its Alpine value → a newly available matching option restores the native selection without an event → trigger opens a body-level choice panel → user choice dispatches native `change` → existing Alpine handler saves or updates state. Escape and outside input close the panel; Tab returns focus to the next control in page or dialog order. No native command is issued by the directive.

When option content exceeds the panel's available height, the panel scrolls with the shared thin, dark scrollbar style. This is presentation only and does not change selection flow.

The helpers here are small functions and reusable CSS, so a class diagram would imply runtime objects that do not exist. The dropdown flow is described above; surface measurement is shown below.

```mermaid
sequenceDiagram
    participant Page as Menu or Todo panel
    participant Helper as floatingSurfaceWindowSize
    participant Host as CSS host padding
    participant Rust as Native window sizing
    Page->>Helper: surface and host elements
    Helper->>Host: read computed padding
    Helper-->>Page: content plus paint inset
    Page->>Rust: request window bounds
```

[floating-surface.js](../floating-surface.js) returns a width and height; the caller chooses the native command and Rust clamps the window to its display. The styles are static and do not participate in settings or event handling. See the [parent workflow](../../doc/workflow_diagram.md#floating-surface-measurement).
