# Capabilities architecture

The tutorial capability now permits only `start-dragging` and `minimize` in addition to core access. Its close button invokes the guarded native finish command; the guide has no extra filesystem or geometry-write permission.

[tutorial.json](../tutorial.json) gives the bundled guide core command and event access without the clock windows' geometry permissions in [default.json](../default.json). The guide's native commands verify caller labels; no filesystem or network permission was added.

`addon-panel.json` grants dynamically created `addon-panel-*` WebViews core command and event access without the frontend window movement or size permissions in `default.json`. Native Rust owns panel size, position, visibility, and click-through. The panel page can only report its measured content through a native command that validates its own label.

[default.json](../default.json) includes the new `todo-editor` WebView in the shared capability allowlist. It uses existing core event and window permissions to invoke Todo commands and receive the editor-open event; no broad filesystem or network permission was added.

[default.json](../default.json) is the Tauri capability for `main`, `menu`, `palette`, `settings`, and runtime `clock-*` windows. It includes core permissions plus frontend event emission, start-dragging, and window geometry access. [palette.json](../palette.json) grants hide permission only to the palette WebView. Geometry reads and writes let [src/clock/main.js](../../../src/clock/main.js) fit each transparent clock window to its rendered text and position it without display-edge limits; [src/settings/settings.js](../../../src/settings/settings.js) broadcasts previews to all clocks. The [palette page](../../../src/palette/palette.js) hides on release; its native [palette module](../../src/input/palette.rs) may briefly show an action error while maintaining click-through and nonactivation. Rust also hides on release and owns size and position. See the [parent architecture](../../doc/architecture.md) for the full package.

This folder is a configuration boundary: add permissions only when a frontend feature needs them. `main`, `menu`, `palette`, and `settings` are configured in [tauri.conf.json](../../tauri.conf.json); `clock-*` labels are created by [display module](../../src/displays/mod.rs). The schema path points to generated metadata in `gen/`; do not hand-edit generated schema files.
[notification.json](../notification.json) grants only the default Tauri core operations to runtime `notification-*` WebViews. The popup reads its current native notification and invokes guarded actions; it cannot choose a filesystem path or run a program. Native Rust owns popup geometry, storage, and sound.
