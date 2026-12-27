# Frontend changelog

This file records cross-page changes. Folder changelogs hold the detail for Settings, add-ons, clock, menu, notifications, and Todo.

## 2026-12-27

- Progress gained editable Daily time names in Controls and a separate countdown wheel and ring in Settings. The clock bar stays unlabeled.
- Daily time now shows one clock bar for the current scheduled range, matching the single Controls percentage. Its editor saves valid time changes on commit and has a right-aligned trash action. Saved range options and native countdown actions remain unchanged.
- Progress Controls now presents an icon-led mode surface, directional date fields, and an aligned Daily time grid.

## 2026-12-26

- Progress gained Controls and Settings tabs. Bar length, thickness, and percentage moved to Appearance; countdown presets moved from the removed Details dialog into a countdown-only card. Saved settings and native actions are unchanged.
- Bundled UI and tutorial copy now uses per-language catalogs. The shared translator resolves named control references, including auxiliary window titles, and frontend build/test commands check completeness before running. Existing saved language preferences and the eight page entries remain unchanged.

## 2026-12-23

- Counter Controls combines Chart and Counting balances with icon actions and a separately confirmed Reset. Behavior and Appearance stay on Settings; saved fields and native commands are unchanged.
- Settings supports proportional native resizing. Its narrow translated layouts still need live WebView acceptance.

## 2026-12-11 to 2026-12-13

- Vite page entries moved to `windows/`; clock, menu, notification, and Todo code gained page owners and shared UI helpers. The same eight pages build without a settings migration.
- Todo Settings, editor, clock panel, and notifications consume their native event-backed stores rather than separate page copies.
- Counter Away detection gained a popup whose countdown follows saved grace time and whose return result appears before dismissal. The translucent card accepts direct actions and respects reduced motion.

## 2026-12-03 to 2026-12-07

- Counter gained named balances, explicit display format, Direction glow in Appearance, and a live history chart with ranges, averages, local-day change, quote, and cursor. The chart preference remains WebView-local and native Counter storage remains authoritative.
- Counter format defaults to `H:MM:SS` for older empty options. **Downgrade note:** an older build may reject the newer days-format option and remove configured add-ons if it saves settings.
- Added a live first-run guide and shared Settings/tutorial titlebar style. The clock follows native interaction activation for Immediate, Brief hold, and Near clock modes.
- Settings rail, sidebar names, and add-on cards gained clearer layout and bounded translated labels without changing saved settings.

## 2026-11-25 to 2026-12-01

- Todo gained a native event-backed list, editor, archive actions, and a separate following panel. Its task interactions and the clock's drag target were adjusted so add-on clicks do not move the clock.
- Settings adopted a selected add-on workspace, rail catalog, category cards, and a live rail clock. Shortcuts follow installed add-ons.
- Menu and Todo popup shadows were bounded inside their native windows. Native input, saved add-on order, and clock position remain owned by their existing paths.

## 2026-11-12 to 2026-11-19

- Counter gained signed actions, Reset warning, stopped-state colors, direction glow, and a monotonic receipt anchor for running display. Its glow uses a legacy-safe 50% default.
- Paired add-ons gained independent member switches while Combined toggles both; existing pairs need no migration.
- Clock visibility gained baseline transparency and optional time schedules. The mouse palette gained its own page and consumes the shared action host.
- Settings and localization code were grouped into owned folders with explicit translation keys and automatic frontend test discovery.

## 2026-11-06 to 2026-11-10

- Built-in add-ons moved to registered definitions and one reactive host per WebView. The menu moved to a separate window and gained Timer/Progress controls and Region city or country search.
- Fixed stale Progress action labels, hidden Settings preview updates, menu edge clipping, and combined-card layout. Native actions and saved settings remained compatible.
- **Downgrade note:** an older build can discard newer Timer preset fields if it saves settings.

## 2026-10-22 to 2026-10-30

- Added Clock customization, four-language selection, Date and Region controls, Timer, Progress modes and ranges, keyboard shortcuts, multi-display clocks, and update controls. Timer and Progress sessions use native state.
- Added package-aware Microsoft Store and GitHub update paths, reset positions, and access to the local settings folder. Store installation and delivery still require live acceptance.
- Fixed failed-save preview rollback, unrestricted clock placement, pointer dragging, and add-on move commits. The fresh Quit shortcut changed to `Ctrl+Alt+Q`; older `Ctrl+Q` bindings migrate.
- Progress ranges with no weekdays selected still run every day, including older saved ranges. Earlier Clock customization fields absent from saved files use defaults.

This folder's architecture, workflow, changelog, and backlog documents were created on 2026-10-22.
