# Capabilities changelog

### 2026-12-07 - Permit guide titlebar actions

- Granted the tutorial WebView start-dragging and minimize permissions for its custom Settings-style titlebar.

### 2026-12-07 - Permit the tutorial WebView

- Added a dedicated `tutorial.json` capability with core access for the guide, without the clock windows' geometry permissions. No new permission category was introduced.

### 2026-11-28 - Isolate following add-on panel permissions

- Added `addon-panel.json` with core access for the new Todo panel and kept it out of the clock windows' geometry-write capability.

### 2026-11-25 - Add Todo List

- Allowed the focused Todo editor WebView under the shared default capability. No additional permission category was added.

### 2026-11-16 - Update palette ownership references

- Capability documentation now points to the palette page and native monitor outside the add-on modules. Window permissions remain unchanged.

### 2026-11-16 - Keep palette error reveal native

- The palette retains its narrow hide-only permission. A palette-scoped native command handles the brief error reveal so it can reapply click-through and nonactivation without adding frontend show permission.

### 2026-11-16 - Permit the palette WebView

- Added `palette` to the shared window allowlist and a separate palette-only hide capability so its release handler can close the transparent overlay. The palette remains off by default; existing settings require no action.
## Latest update

### 2026-11-08 - Allow the menu webview

- The default capability includes the new `menu` window so its Tauri command and event calls are permitted.


## Added

### 2026-10-29 - Allow runtime clock windows

- Extended the existing clock permissions to `clock-*` windows so every connected display's clock can receive events and resize or move within its display. No operator action is required.

### 2026-10-25 - Lightweight release reminder transition

- Removed `updater:default` and `process:default` permissions from [default.json](../default.json) in favor of lightweight in-browser GitHub Release reminders, avoiding antivirus heuristic dropper flags. No operator action is required.

### 2026-10-22 - Clock window fit

- Allowed the clock frontend to read and set window geometry so long formats and fonts can fit. No operator action is required.

### 2026-10-22 - Folder documentation

- Added this folder's architecture, workflow, changelog and backlog documents.
- No operator action is required.
### 2026-12-11 - Scope notification popups

- Added a default-core capability for dynamic notification windows. Storage, window placement, and sound remain native; no file or shell permission was added.
