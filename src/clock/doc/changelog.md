# Clock page changelog

## 2026-12-28

- Avoided rebuilding clock digit parts on unchanged 200 ms ticks while retaining immediate setting changes and the end of number animations. Visible add-ons continue updating at the same cadence, with fewer temporary arrays per tick.

## 2026-12-27

- Kept Daily time range names in Settings Controls; the single clock bar has no name overlay or visibility switch.

### 2026-12-27 - Show one current Daily time bar

- A Progress add-on with several daily ranges now draws one bar for the current range instead of stacking every scheduled range. Between ranges it shows the next empty bar; after all ranges it shows the final completed bar until auto-hide or midnight.

### 2026-12-23 - Counter Today only

- Added an on-top Today only Counter display using the chart's local-midnight change. The clock reads history on selection, Counter state changes, and day rollover; all-time remains the default.
- A failed history read now gets at most three timed retries before the dash remains until a new state, day, or mode selection.

### Added

#### 2026-12-23 - Offer a background for the clock stack

- Added an off-by-default translucent background behind the clock and in-window add-ons. Its transparency is adjustable in the Clock tab; Todo's following panel stays separate. Older settings retain a background-free clock without user action.

### Changed

#### 2026-12-12 - Create clock folder and documentation

- Grouped the clock entry, style, formatter, animation, layout, and visibility modules here. The same page, settings fields, and native commands remain in use. No migration or user action is required.
