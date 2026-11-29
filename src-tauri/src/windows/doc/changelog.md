# Window and tray changelog

### 2026-11-28 - Prefer the configured Todo slot

- Panel fitting now uses the clock's slot center and adjacent row bounds. It stays inline when clear and uses the side position only when an add-on or screen edge blocks it.

### 2026-11-28 - Add reusable following panel window path

- Added `addon_panel.rs` for hidden panel creation, measured sizing, monitor fitting, and modifier click-through. It leaves clock geometry and saved position untouched.

### 2026-11-25 - Add Todo List

- Added focused Todo editor show/hide commands with a window-label guard on hide. Existing menu, tray, Settings, and clock window commands keep their behavior.
- A pending native editor request now covers first-open event timing and is cleared after the editor hides.

### Changed

#### 2026-11-17 - Group window modules and add folder documentation

- Menu, Settings window, tray, and topmost code now share a window folder. The same commands, menu requests, focus behavior, and Quit checkpoint remain in place; no user action is required.

Earlier window history remains in the [Rust application changelog](../../doc/changelog.md).
