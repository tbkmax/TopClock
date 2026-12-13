# Display changelog

### 2026-12-12 - Clear the popup slot through its service

- When no clocks remain, display reconciliation now clears the transient notification ID through the notification service. Popup removal and durable inbox behavior are unchanged; no user action is required.

### 2026-12-12 - Load secondary clocks from the window directory

- Additional display clocks use the moved bundled page. Position restore and interaction behavior are unchanged; no user action is required.

### 2026-12-11 - Retire notification popups with clocks

- Display removal and disable now destroy each clock's attached notification popup so an orphan alert does not remain on the desktop. Notification records remain in SQLite.

### 2026-11-28 - Tie panels to displays and explicit position saves

- Reconciled one optional Todo panel per enabled clock. Replaced automatic poll, disconnect, and quit position saves with a clock command used after drag or stable layout adjustment.

### Changed

#### 2026-11-17 - Separate display responsibilities and add folder documentation

- Monitor identity, discovery, geometry, position commands, and clock-window reconciliation now have distinct files. Display IDs, saved offsets, `displays-changed`, and click-through setup keep their existing behavior; no user action is required.

Earlier display history remains in the [Rust application changelog](../../doc/changelog.md).
