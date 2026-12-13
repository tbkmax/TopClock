# Shared frontend UI workflow

The files here are one function and reusable CSS, so a class diagram would imply runtime objects that do not exist. Surface measurement is the only workflow requiring a diagram.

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
