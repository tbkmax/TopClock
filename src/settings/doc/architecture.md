# Settings page architecture

## Todo task deletion dialog (2026-12-23)

[settings.html](../../../windows/settings.html) now owns the task deletion dialog beside the existing Todo transfer and project dialogs, outside the scrolling inspector and its animated reveal. [settings-todo.js](../settings-todo.js) stores the pending task and deletion scope, focuses Cancel when the dialog opens, restores the row trigger on cancellation when it still exists, and focuses a neighboring row after successful deletion when available, otherwise Todo search. The dialog keeps the existing one-occurrence or future-occurrences choice and calls the same Todo store deletion method. Its overlay, focus trap, and Escape behavior reuse the other Settings Todo dialogs; [the task view](../../addons/views/doc/architecture.md) retains only the delete triggers.

## Desktop background controls (2026-12-23)

[Clock tab](../../../windows/settings/clock.html) saves an off-by-default background switch and its transparency percentage in `ClockSettings`. The registered [Todo On-top Display fragment](../../addons/views/todo.html) saves an independent background percentage in the Todo instance options. Both use the existing preview, debounced settings save, and native validation paths; no new command is involved. Todo's default is 16%, matching the former 84%-opaque surface.

## Todo search row and sidebar scrolling (2026-12-20)

[Todo Tasks](../../addons/views/todo-management.html) places search, Sort, and Add on one row beneath the project tabs. The dated-task controls are no longer in this page. [settings-workspace.css](../settings-workspace.css) uses the [spacing guide](../../../doc/design/SPACING.md) for 48px controls, a labeled + Project action, larger task-row insets, and completion glyph alignment with the title. The Settings sidebar keeps vertical scrolling for installed add-ons and clips horizontal overflow so its tree does not show a horizontal scrollbar.

## Installed add-on navigation (2026-12-20)

[Settings](../../../windows/settings.html) lists each configured add-on instance beneath Add-ons, using the icon path from its registered definition. The child appears when an instance is added, including when its clock display is off, and disappears when removed. The Add-ons overview keeps the existing ordered rail, Combined controls, switches, drag handles, clock boundary, and Add catalog; [settings-workspace.css](../settings-workspace.css) lets that rail use the page width. Selecting a rail name or sidebar child opens the same registered inspector at full width. [settings.js](../settings.js) stores `addonPageId`, catalog visibility, and Todo's selected section only in WebView state; add-on order, enabled flags, options, pairs, and Todo records retain their existing native owners. Todo alone divides its inspector into Tasks and On-top display. The task list scrolls with the inspector page and gives wrapped titles visual priority; other add-on inspector cards retain their prior content and order.

Settings' native selects now use the [shared floating dropdown](../../ui/doc/architecture.md), including Clock, Shortcuts, General, Notifications, Counter, Date, Progress, and Todo controls. Existing `x-model`, `:value`, change handlers, and persistence remain authoritative. The searchable Region picker keeps its own UI. The trigger inherits each select's sizing classes so wide page and inspector layouts still set widths locally.

The eight numeric Settings sliders use one [range control stylesheet](../range-control.css) and [motion helper](../range-control.js). Their Clock and Add-ons markup wraps each native range input with an `aria-hidden` value bubble; the bubble sits over the track only while dragging or using keyboard focus. [settings.js](../settings.js) derives fill and bubble position from each saved value and range, while the helper tilts the bubble during pointer movement. Native inputs keep their existing labels, steps, save handlers, and Settings persistence path. The rounded native track and 48px control area keep the temporary bubble inside the row, including near card edges. Reduced-motion preference removes transitions. The colors follow [DESIGN.md](../../../doc/design/DESIGN.md); slider label gaps use 8px, related Progress controls use 16px, and the Combined slider-to-Split gap uses 24px from [SPACING.md](../../../doc/design/SPACING.md).

## Todo sort and project deletion controls (2026-12-20)

[settings-todo.js](../settings-todo.js) uses the shared newest-created fallback for All and every named project without a saved sort. A previously saved sort stays selected. The delete-project dialog in [Settings](../../../windows/settings.html) uses the shared Todo checkbox structure while retaining the same `deleteTodoCompleted` draft and delete handler.

## Todo Tasks section hierarchy (2026-12-20)

[settings-workspace.css](../settings-workspace.css) assigns separate margins to Todo project navigation, the Search/Sort/Add toolbar, results, and archive actions. On the Tasks child page, the result list grows with the page and the inspector owns scrolling. See the [spacing guide](../../../doc/design/SPACING.md).

## Todo inspector spacing (2026-12-20)

[settings-workspace.css](../settings-workspace.css) aligns Todo management sections, task rows, the Add control, and the On-top display horizon to 4px-based spacing while leaving the shared inspector layout unchanged. The horizon retains its inset focus ring.

## Todo display card spacing (2026-12-13)

[settings-workspace.css](../settings-workspace.css) gives the Todo weeks input an inset inside the inspector's clipped reveal body so its focus outline stays visible. The card also shows a short helper below the setting.

## Todo management dialogs (2026-12-13)

The Settings root now owns project edit, project delete warning, and tag management overlays beside create/transfer. [settings-todo.js](../settings-todo.js) keeps their transient drafts and focus return. All shows tasks without a project and all tag catalogs; tag creation there defaults to No project. Manual reorder in All sends the task's actual project ID, preserving No project's order.

## Todo project creation and dropdowns (2026-12-13)

[Settings](../../../windows/settings.html) hosts the Todo project-creation dialog beside the existing transfer dialog, outside the clipped Add-ons inspector. [settings-todo.js](../settings-todo.js) owns only transient open/focus state and reuses its existing native project creation method. The [shared dropdown directive](../../ui/doc/architecture.md) renders the Settings selectors without changing their models.

## Todo UI refinement (2026-12-13)

[settings-todo.js](../settings-todo.js) owns one global Todo query, tag suggestions, archive refresh during search, and the transient project-transfer dialog state. The dialog markup lives at the root of [Settings](../../../windows/settings.html) to avoid clipping in the Add-ons inspector. [fit-text.js](../fit-text.js) offers an opt-in wrap mode for long task names while other labels keep their existing behavior.

The selected Timer uses the shared options card with a definition-provided “Controls” heading. Its registered fragment provides its own icon-only actions, so [addons.html](../../../windows/settings/addons.html) skips Timer in the generic text action loop; Details appears only in countdown mode. Clicking a wheel center opens an inline two-digit draft held only in the Settings Alpine component until Enter or blur validates it. The Settings ticker already runs every 200 ms while visible; Timer uses that time to render a live countdown face without a second timer. [Timer styling](../../addons/builtins/timer-control.css) interpolates the SVG ring between ticks and styles the reset dialog and Details switches to match Settings. The desktop Timer text now uses the shared unpadded first field.

The Add-ons inspector sections in [addons.html](../../../windows/settings/addons.html) share a disclosure button for Chart, management, Settings or Controls, Behavior, and Appearance. Two icon buttons in the selected add-on's top-right heading expand or fold all sections available for that instance at once; translated names remain available to assistive technology and on hover. Each section starts open for a new add-on instance. [settings-inspector.js](../settings-inspector.js) validates and stores only folded section keys by instance ID in the Settings WebView's localStorage; this UI preference is separate from native `settings.json` and is pruned when saved instances disappear. [settings-workspace.css](../settings-workspace.css) slides each body vertically with CSS grid, hides folded controls from focus and accessibility, and skips motion when reduced motion is requested. Bodies stay mounted while folded, preserving editor drafts and the Counter chart component. The rail, add-on registry, and native save path are unchanged.

The Settings markup entry is [windows/settings.html](../../../windows/settings.html). Its Notifications, Clock, Add-ons, Shortcuts, and General bodies live in [windows/settings/](../../../windows/settings/README.md) and are assembled by Vite before add-on views. [settings.js](../settings.js) still owns one `settingsApp` Alpine scope and the existing save queue.

[settings.js](../settings.js) initializes the AFK draft to enabled, 60 idle minutes, five grace minutes, and Continue on return until native settings load. One frontend defaults object also powers the Behavior card's Reset to defaults action, which restores all four fields and queues a normal save. The shared inspector gives Counter a separate optional Behavior card backed by [counter-afk.html](../../addons/views/counter-afk.html). [settings-workspace.css](../settings-workspace.css) follows the existing flat setting rows and switch style, removes the bottom divider from the last visible row, and styles the reset action with the existing secondary button. The card has labels only; behavior and privacy details live in [the feature guide](../../../doc/feature/COUNTER_AFK.md). The notification inbox labels Counter and resolves active question text from the saved grace and return choice.

The notification helper exports methods only. Reactive inbox getters live on the Settings Alpine component in [settings.js](../settings.js), because spreading a helper object evaluates its getters before the component's `notifications` state exists. [settings-notifications.test.js](../settings-notifications.test.js) guards this construction boundary.

The Todo helper has computed getters for projects, sorting, and task queries. [settings-composition.js](../settings-composition.js) copies their property descriptors onto the completed Settings component, so the getters first run when Alpine reads them after the component state exists. Object spread would evaluate them during construction and abort the entire Settings page. [settings-composition.test.js](../settings-composition.test.js) checks both the getter behavior and the entry point wiring.


The selected Counter inspector now starts with a separate optional Chart card, then Balances, Controls, Behavior, and Appearance. [settings.html](../../../windows/settings.html) and [settings.js](../settings.js) register the generic chart slot and its Counter controller; [Counter chart CSS](../../addons/builtins/counter-chart.css) fits the Settings content width as the native window resizes. Chart.js and its pan/zoom plugin are bundled locally. The chart reads native history and selected session state to show a live white balance, colored local-midnight change, and a cursor readout without adding any setting to `settings.json`. Its Off/Auto/10/50/200-day average selection is remembered in WebView localStorage; range and manual axis positions reset when the card is recreated.

The Settings titlebar imports [the shared window style](../../ui/window-titlebar.css); Settings retains its own drag, minimize, and close handlers. The Mouse palette key row shows when the feature is off. Its selectable keys are Ctrl, Alt, and Shift; a disabled “Choose a key” placeholder represents an older saved empty key until the user selects a modifier. Choosing a key saves the binding; General's Mouse palette switch independently enables or disables the native monitor. Rust still accepts an empty key while disabled for older settings files.

General includes Replay tutorial. [settings.js](../settings.js) flushes pending writes before asking the [native tutorial module](../../../src-tauri/src/tutorial/doc/architecture.md) to show the dedicated guide. The guide owns its own step state; Settings keeps its existing tab and save queue.

The Shortcuts Interaction card in [settings.html](../../../windows/settings.html) always shows an Interaction activation selector for the chosen Ctrl, Alt, or Shift key, with a label and three concise choices but no explanatory subtext. [settings.js](../settings.js) saves `immediate`, `hold`, or `near` through the existing settings queue. The native default and frontend fallback are Immediate. Brief hold responds at once near the clock and after 250 ms elsewhere. The [native monitor](../../../src-tauri/src/input/doc/architecture.md) protects Settings and Todo editor typing while the pointer is away without blocking near-clock interaction.

The Counter balance table reuses the Add-ons rail's × button treatment for row deletion, with a fixed 36px target and the existing named confirmation. Add is a 40px square + button with its translated name available as an accessible label and tooltip. The name button lets its text take only the width it needs so the pencil follows the name rather than sitting at the edge of the column; long names can still shrink or clip within their cell.

The Counter Balances toolbar now shows Add alone, aligned to the right above the table. Its former explanatory copy is absent; row actions and accessible labels still describe editing and selection.

Counter's Settings card has a Controls heading and contains three equal-width counting actions at left and Reset at right. Its Display format selector moved into the bottom Appearance card, beside Direction glow. Counter's Settings fragment is absent because this card contains only shared action controls. Reset uses a restrained danger treatment until its existing confirmation opens. The row wraps at narrower inspector widths; no command or saved setting changes.

[settings.js](../settings.js) reads the Counter collection from the shared add-on host and renders each balance through [counter-management.html](../../addons/views/counter-management.html). Add, Select, explicit Save name, and confirmed Delete call `counter_manage` after pending settings writes flush. The inline name draft is transient; saved names live in SQLite. A failed rename keeps the editor open for retry, while Cancel and leaving the card discard its draft. Default is renameable but undeletable. The selected running balance uses the host's monotonic receipt anchor for its live table value; stopped rows use saved values. Reset captures the selected ID when its dialog opens and sends that expected ID with the confirmed action, so a later selection change cannot reset another balance. The format option remains shared across every balance in the one Counter add-on.

The Add-ons inspector has an optional content card above Settings; Appearance is last for every selected add-on. A definition's `managementViewKey` and `managementTitleKey` select its bundled content and localized heading. Counter uses the card for balances; Todo uses it for active and archived tasks. [settings.html](../../../windows/settings.html) owns the shared card, [build-fragments.js](../../addons/build-fragments.js) resolves registered local fragments, and [settings-workspace.css](../settings-workspace.css) keeps the balance table inside the card at narrow widths. The existing [fit-text directive](../fit-text.js) shrinks its read-only labels and values to a 10px floor, then clips extreme lengths visually while titles and accessible names retain full text. The active name editor remains a full-size input. No saved setting or native command was added.

The Settings sidebar in [settings.html](../../../windows/settings.html) keeps each translated tab name in a dedicated label span. [settings-workspace.css](../settings-workspace.css) reserves space for the glyph, optional update badge, and arrow while giving the name the remaining width. The same [fit-text directive](../fit-text.js) used by the Add-ons rail measures each label and shrinks only when needed; the tab title preserves the full translation at the readable font-size floor. Tab roles, keys, and selection handlers are unchanged.

The Add-ons overview rail grows to a 720px maximum width and keeps group and member switch columns aligned. [settings.html](../../../windows/settings.html) places Split beside Shared size on the Combined card. The [fit-text directive](../fit-text.js) measures member and group labels after rendering, translation changes, font loading, and rail resizing; names shrink only when needed, and title attributes expose the full translation. The helper has no saved state or native command.

Clock, Shortcuts, and General share category surfaces from [settings-pages.css](../settings-pages.css). Each surface uses the dark card and restrained accent values in [DESIGN.md](../../../doc/design/DESIGN.md). The Clock and General grids keep related controls together in separate cards. Clock rows use 16px vertical padding so selects, switches, sliders, and color controls clear their dividers. Shortcuts has distinct Interaction and System shortcuts category cards, with each control or action in its own filled inner block and space between blocks in place of row dividers. Every shortcut card uses one horizontal row: name at left, binding or Interaction selector in the middle, and System switch and buttons at right. Its internal columns use the design's 24px spacing step; one shared card-gap value keeps neighboring cards equally spaced across both System action groups. [settings.html](../../../windows/settings.html) renders the modifier and palette controls once, then uses `shortcutGroupsForAddons` from [settings-shortcuts.js](../settings-shortcuts.js) to include actions whose `addonKind` has a saved instance. An off instance keeps its row but disables its controls. Empty add-on groups are omitted. No shortcut settings or command contract changed.

The Add-ons overview in [settings.html](../../../windows/settings.html) gives the existing ordered rail the page width. Its Add control opens the existing catalog in the same main area. A rail name or installed sidebar child calls `openAddonPage(id)`, which shows the selected instance’s registered inspector across the main area. The rail keeps drag, pair, switch, Remove, clock boundary, and size controls. Todo alone has Tasks and On-top display sections; other inspectors retain their existing cards. Instance selection and catalog visibility are local UI state, while saved add-on fields remain native-owned.

[settings.js](../settings.js) owns a Todo store alongside the existing add-on host. The Todo instance editor provides a configurable future display range (default two weeks), add/edit/complete/undo/delete controls, and an archive disclosure; task records are never included in Settings drafts. The open archive refreshes after task changes and on minute changes from the visible-window [Settings ticker](../settings-ticker.js), which also ages completed rows out of the active list. The shared row's modifier-only flag saves through the existing settings queue and uses the shared switch appearance.

The Clock tab in [settings.html](../../../windows/settings.html) groups time, appearance, and visibility controls in a two-column layout. It edits `default_transparency_percent`, `show_only_on_hour`, and `show_on_half_hour` through the existing save queue in [settings.js](../settings.js). The half-hour control appears when hourly display is enabled; its saved choice remains available if hourly display is switched off and on again. The desktop clock uses the [shared visibility policy](../../doc/architecture.md). Shortcuts and General use the same [wide page styles](../settings-pages.css), with colored section markers and concise labels.

This folder owns the Settings webview's Alpine component. [settings.js](../settings.js) is the page composition root used by [settings.html](../../../windows/settings.html). The [parent frontend architecture](../../doc/architecture.md) describes the clock, menu, palette, and add-on boundaries.

| Component | Responsibility |
| --- | --- |
| [settings.js](../settings.js) | Loads native state, binds the Settings template, and composes feature methods |
| [settings-inspector.js](../settings-inspector.js) | Validates, restores, and writes per-instance inspector fold state outside native settings |
| [fit-text.js](../fit-text.js) | Registers the sidebar and rail label fitting directive and computes a bounded font size from measured text width |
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

The [paired Add-on card](../../../windows/settings.html) remains in the rail with a switch per member, a group switch, shared size, Split, and whole-pair/member drag handles. [layout.js](../../addons/layout.js) reports the group as on when either member is enabled. [instance-editor.js](../../addons/instance-editor.js) sets both flags off when the group is on, or both on when it is off. The desktop clock still uses the shared layout helper so one visible member is centered at the pair's scale. The existing save queue persists these flags without a new field.

The webview is bundled locally by [Vite](../../../vite.config.js), including its [localized markup](../../i18n/doc/architecture.md). There is no service or authentication layer in this folder. The live Windows checks in [the parent backlog](../../doc/backlog.md) remain necessary for native window, tray, persistence, and click-through behavior.

The Counter Reset modal in [settings.html](../../../windows/settings.html) requires confirmation and now warns that the native Reset clears the saved balance and Counter history. Its text comes from [messages.js](../../i18n/messages.js); [settings.js](../settings.js) dispatches the confirmed action through the add-on host.
The bottom sidebar status has been replaced by a centered icon-only notification entry without a divider. The inbox and its settings panel live inside [settings.html](../../../windows/settings.html), with state and native commands in [settings-notifications.js](../settings-notifications.js) and presentation in [settings-notifications.css](../settings-notifications.css). The inbox renders one chronological list without read or unread decoration; read and acknowledgment remain separate in native storage for the bell badge and retention rules. Each card identifies its add-on with a badge and offers Acknowledge, when outstanding, and Delete. Acknowledge also marks read; Delete removes the record. For Timer cards, native Delete also cancels every unacknowledged Timer snooze; the icon's accessible name and tooltip state that broad effect. Clear all has a confirmation and calls one native command to remove all history and pending snoozes, including records outside the 500-row inbox limit. The Settings cards do not pulse. The settings panel reuses Clock's category cards, horizontal setting rows, selects, and accessible switch buttons from [settings-pages.css](../settings-pages.css). [settings-notifications.css](../settings-notifications.css) adds the Timer number input and test action layout. Global delivery, force flags, bundled sound choice, retention, and Timer-specific delivery, sound, always-read, and snooze minutes save through the existing Settings queue. Native SQLite remains authoritative for notification records; see the [native architecture](../../../src-tauri/src/notifications/doc/architecture.md).

## Todo List improvements (2026-12-13)

`settings-todo.js` owns Todo Settings interactions and pure query selection. Each project has a persisted sort choice in webview local storage; older manual choices now resolve to newest-created. Project deletion defaults to retaining completed tasks under No project, and transfer defaults to moving connected tasks.

## Todo display update (2026-12-21)

Todo Settings accepts newest-created, due-date, priority, and project sorting. Saved manual sorts fall back to newest-created; task order controls are removed.

## Todo Tasks readability (2026-12-21)

[settings-workspace.css](../settings-workspace.css) scopes the approved softer neutral text, supporting text, list surface, and dividers to the Todo Tasks page. It also keeps completed task names readable without reducing the opacity of the entire row. The on-top panel has separate CSS and is unchanged by this palette update. The palette values and source guidance live in the [readability guide](../../../doc/design/READABILITY.md).

## Todo display correction (2026-12-21)

The Todo Tasks title column owns its Details disclosure. Settings CSS removes the extra summary top padding so project-tab rows without metadata keep an 8px title-to-Details gap.

## Todo description visibility (2026-12-21)

The Todo Tasks Details description keeps user-entered line breaks and wraps long text within the task column.

## Compact Todo Details style (2026-12-21)

[settings-workspace.css](../settings-workspace.css) scopes the selected description-first style to Todo Tasks: plain description text, then a wrapping Created/priority line in softer gray. It adds no divider, inset card, or new task action.
