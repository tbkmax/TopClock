# Display changelog

### 2026-11-28 - Tie panels to displays and explicit position saves

- Reconciled one optional Todo panel per enabled clock. Replaced automatic poll, disconnect, and quit position saves with a clock command used after drag or stable layout adjustment.

### Changed

#### 2026-11-17 - Separate display responsibilities and add folder documentation

- Monitor identity, discovery, geometry, position commands, and clock-window reconciliation now have distinct files. Display IDs, saved offsets, `displays-changed`, and click-through setup keep their existing behavior; no user action is required.

Earlier display history remains in the [Rust application changelog](../../doc/changelog.md).
