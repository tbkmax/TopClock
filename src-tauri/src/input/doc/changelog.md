# Native input changelog

### 2026-12-28 - Correct position ownership in workflow

- The workflow diagram now shows that frontend drag and layout save clock position. The native 30 ms poll still owns click-through and calls add-on completion checks; no input behavior changed.

### 2026-12-11 - Allow direct notification actions

- Removed notification popups from the modifier proximity and `ctrl-state` paths. The clock monitor still maintains their display-corner position and ordinary click input after a WebView show.

### 2026-12-11 - Apply interaction key to notification popups

- Added visible notification popups to the clock's proximity test and click-through reconciliation. The monitor forwards effective interaction state so popup actions follow the same Ctrl, Alt, Shift, and activation-mode rules as Todo.

### 2026-12-07 - Stop recording palette activity

- Palette key, open, cancel, release, and show-failure stages no longer write to a local log. Palette behavior and click-through remain unchanged; no user action is required.

### 2026-12-07 - Centralize interaction activation

- Added Immediate, Brief hold, and Near clock modes for the selected Ctrl, Alt, or Shift key; Immediate is the default. Brief hold activates immediately near the clock and after 250 ms elsewhere. Clock proximity now uses native physical bounds, and Settings/Todo editor focus blocks activation only while the pointer is away, allowing near-clock interaction from those windows. Removed the combined near-plus-hold choice.

### 2026-11-28 - Follow the Todo panel without saving transient moves

- The clock monitor now syncs each optional Todo panel and sends modifier state to it. It no longer saves every clock move after a 400 ms settling delay.

### Added

#### 2026-11-28 - Record palette lifecycle breadcrumbs

- Alt and other configured palette keys now leave bounded local open, cancel, release, and show-failure stages for crash investigation. Pointer movement and Todo content are not recorded; input remains available if logging fails.

### Changed

#### 2026-11-17 - Group input modules and add folder documentation

- Clock interaction, global shortcuts, and the mouse palette now share an input folder. Modifier polling, click-through checks, events, and saved settings remain unchanged; no user action is required.

Earlier input history remains in the [Rust application changelog](../../doc/changelog.md).
