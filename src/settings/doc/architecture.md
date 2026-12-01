# Settings page architecture

Clock, Shortcuts, and General share category surfaces from [settings-pages.css](../settings-pages.css). Each surface uses the spacing, dark card, border, and restrained accent values in [DESIGN.md](../../../doc/DESIGN.md). The Clock and General grids keep related controls together in separate cards; Shortcuts has distinct Interaction and System shortcuts cards. [settings.html](../../../settings.html) renders the modifier and palette controls once, then uses the existing `shortcutGroups` metadata to render all action rows inside the System shortcuts card. No shortcut settings or command contract changed.

The Add-ons tab in [settings.html](../../../settings.html) is a two-pane workspace. A selection ID in [settings.js](../settings.js) chooses one existing add-on for the wide inspector; the right rail derives ordered single and paired rows from [instance-editor.js](../../addons/instance-editor.js). Clicking a row label changes only local selection. The rail owns each instance's drag grip, enabled switch, Remove action, pair controls, and Add entry. Add opens a two-column catalog in the middle pane; its icons come from required paths on the compiled add-on definitions, and a successful Add selects the new instance. Removal and native readback fall back to the first available instance. [settings-workspace.css](../settings-workspace.css) gives the rail and inspector separate scroll areas, larger control targets, and a stacked fallback when a small monitor forces a narrower window. Clock and Add-ons have no separate live preview; the desktop clock reflects Settings drafts.

[settings.js](../settings.js) owns a Todo store alongside the existing add-on host. The Todo instance editor provides a configurable future display range (default two weeks), add/edit/complete/undo/delete controls, and an archive disclosure; task records are never included in Settings drafts. The open archive refreshes after task changes and on minute changes from the visible-window [Settings ticker](../settings-ticker.js), which also ages completed rows out of the active list. The shared row's modifier-only flag saves through the existing settings queue and uses the shared switch appearance.

The Clock tab in [settings.html](../../../settings.html) groups time, appearance, and visibility controls in a two-column layout. It edits `default_transparency_percent`, `show_only_on_hour`, and `show_on_half_hour` through the existing save queue in [settings.js](../settings.js). The half-hour control appears when hourly display is enabled; its saved choice remains available if hourly display is switched off and on again. The desktop clock uses the [shared visibility policy](../../doc/architecture.md). Shortcuts and General use the same [wide page styles](../settings-pages.css), with colored section markers and concise labels.

This folder owns the Settings webview's Alpine component. [settings.js](../settings.js) is the page composition root used by [settings.html](../../../settings.html). The [parent frontend architecture](../../doc/architecture.md) describes the clock, menu, palette, and add-on boundaries.

| Component | Responsibility |
| --- | --- |
| [settings.js](../settings.js) | Loads native state, binds the Settings template, and composes feature methods |
| [settings-persistence.js](../settings-persistence.js) | Clones drafts, broadcasts immediate previews, serializes debounced `update_settings` writes, and recovers the latest failed save |
| [settings-events.js](../settings-events.js) | Registers native settings/display/hotkey events and window hooks through callbacks; returns one disposal function |
| [settings-recovery.js](../settings-recovery.js) | Reads Timer, Progress, and Counter sessions after a failed settings write, retaining each prior session if its read fails |
| [settings-ticker.js](../settings-ticker.js) | Runs one Todo aging/archive timer only while the native Settings window is visible and not minimized |
| [settings-shortcuts.js](../settings-shortcuts.js) | Shortcut metadata, recording, toggles, and conflict checks |
| [settings-updates.js](../settings-updates.js) | Store and direct-build update checks and actions |
| [settings-tabs.js](../settings-tabs.js) | Pure keyboard navigation order for Settings tabs |
| [settings.css](../settings.css) | Settings layout and controls; imports the shared switch style |
| [settings-workspace.css](../settings-workspace.css) | Wide Add-ons inspector and management rail, selection styling, and narrow-window layout |
| [settings-pages.css](../settings-pages.css) | Shared wide Clock, Shortcuts, and General layout with section accents and spacious controls |

Rust remains the source of truth for `ClockSettings`, display visibility, startup state, and add-on sessions. The page uses Tauri commands and events; it does not write `settings.json` or the Windows Run key. A failed settings write triggers native readback and broadcasts restored settings to the desktop clock when the draft was not saved. The event module owns subscription lifetimes, while `settings.js` owns the responses and disposes those subscriptions when Alpine destroys the page. No saved field or command name changed.

The [paired Add-on card](../../../settings.html) remains in the rail with a switch per member, a group switch, shared size, Split, and whole-pair/member drag handles. [layout.js](../../addons/layout.js) reports the group as on when either member is enabled. [instance-editor.js](../../addons/instance-editor.js) sets both flags off when the group is on, or both on when it is off. The desktop clock still uses the shared layout helper so one visible member is centered at the pair's scale. The existing save queue persists these flags without a new field.

The webview is bundled locally by [Vite](../../../vite.config.js), including its [localized markup](../../i18n/doc/architecture.md). There is no service or authentication layer in this folder. The live Windows checks in [the parent backlog](../../doc/backlog.md) remain necessary for native window, tray, persistence, and click-through behavior.

The Counter Reset modal in [settings.html](../../../settings.html) requires confirmation and now warns that the native Reset clears the saved balance and Counter history. Its text comes from [messages.js](../../i18n/messages.js); [settings.js](../settings.js) dispatches the confirmed action through the add-on host.
