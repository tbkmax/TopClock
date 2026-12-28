# Add-on test changelog

## 2026-12-28

- Added fixed-time Timer display cases for default-off auto-hide, the 30-second boundary, native-event lag, Pause, Reset, and durable hold or missing legacy finish times.

## 2026-12-27

- Extended Progress coverage for named Controls ranges, countdown wheel edits, session locks, and the name-free clock bar.

### 2026-12-27 - Match the clock bar to the Controls percentage

- Added date, daily-range, unscheduled-day, and countdown cases for the read-only percentage. Updated multi-range display cases to assert one selected clock bar between ranges, during a later range, after completion, and after midnight.
- Covered an invalid intermediate time pair followed by a valid two-field move that saves once and changes the range's sorted index.

### 2026-12-26 - Cover Progress card registration

- Registry composition now checks Progress's appearance and preferences slots, its countdown-only visibility predicate, and removal of the add-on Details route. Native behavior fixtures are unchanged.

### 2026-12-26 - Follow per-language catalogs

- Registry title-key assertions now read each supported locale file after the shared catalog migration. Add-on runtime behavior is unchanged.

### 2026-12-24 - Preserve pair release bounds

- Layout tests now cover release in the overview's outer margin or below its visible rail while a paired member is dragged.

### 2026-12-23 - Document tests and cover Counter Today only

- Created this folder's documentation. Counter tests cover the signed day change, all-time default, loading placeholder, and Appearance bindings after row redesign.
