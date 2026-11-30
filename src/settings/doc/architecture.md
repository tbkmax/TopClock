# Settings page architecture

The Add-ons tab in [settings.html](../../../settings.html) is a two-pane workspace. A selection ID in [settings.js](../settings.js) chooses one existing add-on for the wide inspector; the right rail derives ordered single and paired rows from [instance-editor.js](../../addons/instance-editor.js). Clicking a row label changes only local selection. The rail owns each instance's drag grip, enabled switch, Remove action, pair controls, and Add entry. Add opens a two-column catalog in the middle pane; its icons come from required paths on the compiled add-on definitions, and a successful Add selects the new instance. Removal and native readback fall back to the first available instance. [settings-workspace.css](../settings-workspace.css) gives the rail and inspector separate scroll areas, larger control targets, and a stacked fallback when a small monitor forces a narrower window. The Add-ons preview was removed; the Clock tab retains its live clock preview.

[settings.js](../settings.js) owns a Todo store alongside the existing add-on host. The Todo instance editor provides a configurable future display range (default two weeks), add/edit/complete/undo/delete controls, and an archive disclosure; task records are never included in Settings drafts. The open archive refreshes after task changes and on minute changes from the existing [preview clock](../settings-preview.js), which also ages completed rows out of the active list. The shared row's modifier-only flag saves through the existing settings queue and uses the shared switch appearance.

The Clock tab in [settings.html](../../../settings.html) edits `default_transparency_percent`, `show_only_on_hour`, and `show_on_half_hour` through the existing preview and save queue in [settings.js](../settings.js). The half-hour control appears when hourly display is enabled; its saved choice remains available if hourly display is switched off and on again. [settings-preview.js](../settings-preview.js) previews baseline transparency while keeping the styling preview visible outside scheduled minutes. The desktop clock uses the [shared visibility policy](../../doc/architecture.md).

This folder owns the Settings webview's Alpine component. [settings.js](../settings.js) is the page composition root used by [settings.html](../../../settings.html). The [parent frontend architecture](../../doc/architecture.md) describes the clock, menu, palette, and add-on boundaries.

| Component | Responsibility |
| --- | --- |
| [settings.js](../settings.js) | Loads native state, binds the Settings template, composes feature methods, and renders the live preview |
| [settings-persistence.js](../settings-persistence.js) | Clones drafts, broadcasts immediate previews, serializes debounced `update_settings` writes, and recovers the latest failed save |
| [settings-events.js](../settings-events.js) | Registers native settings/display/hotkey events and window hooks through callbacks; returns one disposal function |
| [settings-recovery.js](../settings-recovery.js) | Reads Timer, Progress, and Counter sessions after a failed settings write, retaining each prior session if its read fails |
| [settings-preview.js](../settings-preview.js) | Runs one clock preview timer only while the native Settings window is visible and not minimized; composes page-local clock preview rendering |
| [settings-shortcuts.js](../settings-shortcuts.js) | Shortcut metadata, recording, toggles, and conflict checks |
| [settings-updates.js](../settings-updates.js) | Store and direct-build update checks and actions |
| [settings-tabs.js](../settings-tabs.js) | Pure keyboard navigation order for Settings tabs |
| [settings.css](../settings.css) | Settings layout and controls; imports the shared switch style |
| [settings-workspace.css](../settings-workspace.css) | Wide Add-ons inspector and management rail, selection styling, and narrow-window layout |

Rust remains the source of truth for `ClockSettings`, display visibility, startup state, and add-on sessions. The page uses Tauri commands and events; it does not write `settings.json` or the Windows Run key. A failed settings write triggers native readback and restores the clock preview when the draft was not saved. The event module owns subscription lifetimes, while `settings.js` owns the responses and disposes those subscriptions when Alpine destroys the page. No saved field or command name changed in this refactor.

The [paired Add-on card](../../../settings.html) remains in the rail with a switch per member, a group switch, shared size, Split, and whole-pair/member drag handles. [layout.js](../../addons/layout.js) reports the group as on when either member is enabled. [instance-editor.js](../../addons/instance-editor.js) sets both flags off when the group is on, or both on when it is off. The desktop clock still uses the shared layout helper so one visible member is centered at the pair's scale. The existing save queue persists these flags without a new field.

The webview is bundled locally by [Vite](../../../vite.config.js), including its [localized markup](../../i18n/doc/architecture.md). There is no service or authentication layer in this folder. The live Windows checks in [the parent backlog](../../doc/backlog.md) remain necessary for native window, tray, persistence, and click-through behavior.

The Counter Reset modal in [settings.html](../../../settings.html) requires confirmation and now warns that the native Reset clears the saved balance and Counter history. Its text comes from [messages.js](../../i18n/messages.js); [settings.js](../settings.js) dispatches the confirmed action through the add-on host.
