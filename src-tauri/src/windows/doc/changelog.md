# Window and tray changelog

### 2026-12-13 - Improve Todo List

- The Todo editor command passes the requested project with an optional active task so creation starts in the chosen Settings project. The existing focused editor window is reused and hidden after saving.

### 2026-12-12 - Load Todo panel from the window directory

- The following Todo panel uses its moved bundled page. Its visible behavior and saved clock geometry are unchanged; no user action is required.

### 2026-12-07 - Report Settings opening to the guide

- The live tutorial recognizes Settings opened through the tray or clock menu. Window fitting and normal Settings behavior are unchanged.

### 2026-11-29 - Retain monitor fitting for fixed Settings

- The existing Settings show helper still fits the window to small monitor work areas after manual resizing was disabled in Tauri configuration. Clock and tray routes are unchanged.

### 2026-11-29 - Fit the wider Settings window

- Opening Settings now brings its bounds inside the current display's work area when the configured or previously resized window exceeds it. An already fitting size is preserved. Clock windows, tray actions, and saved positions are unaffected; no user action is required.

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
