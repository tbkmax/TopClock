# Settings page changelog

### 2026-11-30 - Separate preference categories into cards

- Clock, Shortcuts, and General categories now have distinct dark surfaces, borders, and more inner spacing. Interaction and System shortcuts are separate cards; action rows have more room and a divider between app and Timer controls. Existing controls and persistence behavior are unchanged.

### 2026-11-29 - Use the fixed width across preference pages

- Clock, Shortcuts, and General now use roomier groups with restrained yellow, blue, and green section markers. Clock and General use two columns. Redundant gray descriptions and the Clock preview card are gone; desktop clock draft updates remain immediate. The Settings ticker now only refreshes Todo age and archive state. Saved fields and native commands are unchanged.

### 2026-11-29 - Give Add-ons a roomier fixed workspace

- Settings keeps its 1280 × 700 configured size without user resizing. Add opens a two-column, icon-led catalog in the middle pane; each rail member now has Remove beside larger drag, selection, and switch targets. Paired controls and vertical spacing are less compressed. Existing add-on settings and actions are unchanged.

### 2026-11-29 - Open add-on details beside layout

- Enlarged the resizable Settings workspace and moved each add-on's existing editor to a selected middle inspector. The right rail keeps add, order, pair, and visibility controls; the separate Add-ons preview is gone. Clock, Shortcuts, and General retain their controls with readable content widths. No saved setting changes or migration are needed.

### 2026-11-25 - Refine Todo Settings

- Added undo and confirmed single-task deletion to active and archived Todo rows. The archive now toggles closed, the week field matches other dark numeric inputs, and the modifier-only control uses the shared switch appearance.

### 2026-11-25 - Add Todo List

- Added Todo Settings controls and a per-add-on modifier-only switch. Todo content uses native SQLite commands and events, while appearance preferences continue through the existing settings save path.

### Changed

#### 2026-11-19 - Add Clock visibility controls

- Added baseline transparency, hourly display, and optional half-hour display controls to the Clock tab. The preview shows the chosen baseline transparency; the desktop schedule does not blank the styling preview. Existing save and failed-save recovery paths are reused.

#### 2026-11-19 - Warn before destructive Counter Reset

- The existing confirmation modal now states that Reset deletes the saved balance and all Counter history. Cancel and Confirm controls are unchanged; no settings migration is needed.

#### 2026-11-17 - Use two states for the Combined control

- A pair with one enabled member now shows the Combined switch as on. Clicking it turns both off, and clicking it again turns both on. The two member switches remain independent and no saved field changes.

#### 2026-11-17 - Add independent combined-member switches

- The Add-ons card now shows three controls for a pair: two member switches and a Combined control. The latter turns both off when both are on, and both on otherwise. Mixed state is visible, and the preview keeps the one visible member centered at the pair's shared scale. No settings migration is needed.

#### 2026-11-17 - Group Settings code and explicit native hooks

- Created this folder and its `doc/` folder, moved the Settings page modules here, and separated native event registration, failed-save session readback, and preview rendering from the page coordinator. The Settings page still uses the same commands, saved fields, and preview behavior. No operator action is required.
