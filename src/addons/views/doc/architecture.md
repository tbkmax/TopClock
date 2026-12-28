# Bundled add-on views

## Todo Recurring and retention views (2026-12-28)

[todo-management.html](../todo-management.html) renders separate Tasks and Recurring content under the same registered management slot. Recurring rows show native series status and Edit, reversible Pause/Resume, and Delete icon actions. The pause bars and play triangle are SVG paths; the former square Stop control is absent. Editing passes the next active occurrence to the existing future-scoped editor, while pause/resume/remove call Settings methods. The trash icon remains available on previously stopped rows; after removal, all retained instances appear in Tasks or Archive with Repeat set to None. [todo-retention.html](../todo-retention.html) is a registered Preferences fragment with Never/week/month/year choices. The two new helper sentences were removed, leaving row metadata and the choice label. [Settings](../../../settings/doc/architecture.md) owns confirmation and responsive row styling. Neither fragment writes task or preference data directly.


## Progress range names and countdown (2026-12-27)

The Progress Controls grid has an inline editable Name column. Its countdown face has Progress-owned hours/minutes/seconds wheels, a live ring, and round Reset and Start/Pause actions. The clock row shows only the selected bar and optional percentage; Progress Appearance has bar length, thickness, and percentage controls.

## Progress Controls and Settings (2026-12-27)

[progress.html](../progress.html) groups the three icon-led mode buttons and one live percentage in a single Controls surface. Date inputs have a directional arrow between them; Daily time keeps its full weekday grid, Add action, inline names, and auto-hide switch. The expanded range editor spreads the start and end fields across its width, saves each valid committed time change, keeps invalid pairs as unsaved drafts, and places its only trailing action, a labeled trash icon, on the right. Every day remains in the heading. Countdown uses its own wheel, ring, and native Progress actions. The mode surface and each editor share an 880px body keyline. The small grid and auto-hide helper paragraphs remain absent. [progress-preferences.html](../progress-preferences.html) supplies the countdown-only preset and warning card, while [progress-appearance.html](../progress-appearance.html) supplies bar length, thickness, and percentage rows under the shared Appearance heading. [Settings workspace CSS](../../../settings/settings-workspace.css) owns the responsive layout and sizes both preset cards.

## Timer Appearance switch (2026-12-24)

[timer-appearance.html](../timer-appearance.html) contributes Show only after Start and, when enabled, Hide 30 seconds after finish through Timer's registered Appearance view. Each uses the [shared row contract](../../../../doc/design/ADDON_APPEARANCE.md), calls `editAddonOption` with a Boolean, and treats an absent option as off. The second row is conditional so it cannot be mistaken for an independent always-visible behavior. The Timer Controls face and countdown-only presets card remain separate.

## Counter Appearance controls (2026-12-23)

[counter-appearance.html](../counter-appearance.html) contributes Display format, the on-top Today only switch, and Direction glow to the shared [Appearance row layout](../../../../doc/design/ADDON_APPEARANCE.md). The switch edits the app-wide `counter_today_only` preference through Settings' existing save path; the other controls retain their handlers.

Before changing an Appearance fragment, read that guide and append a dated expansion note for the control's position, narrow-width layout, and any exception.

## Counter Controls workbench (2026-12-23)

[counter-workbench.html](../counter-workbench.html) is the registered Counter Settings view used on the Controls tab. Its chart controller spans the live quote, icon actions, and chart; it includes the existing [balance table fragment](../counter-management.html) through its allowlisted management slot. The quote and actions sit above one divided Chart and Counting balances workspace, which stacks at narrow widths. Count up/down/Stop dispatch the existing host actions; the smaller red Reset icon opens Settings' existing confirmation. Behavior and Appearance remain separate cards on the Settings tab. The chart uses the same local average preference and native history read, and resizes after the Controls tab returns.

## Timer preferences card (2026-12-23)

[timer-preferences.html](../timer-preferences.html) renders Timer's preset list, add/remove form, and two reset-warning switches in a separate Countdown presets card on Settings. The card has no explanatory helper copy and uses a short No presets empty state. The fragment is bundled through the optional preferences slot and is mounted only for countdown mode. [timer.html](../timer.html) remains the unchanged Controls interface. Progress uses [progress-preferences.html](../progress-preferences.html) in the same countdown-only slot. Preset and warning bindings still call the existing Settings methods.

## Todo delete triggers (2026-12-23)

[todo-management.html](../todo-management.html) keeps Delete buttons in both active and archived rows, passing their task and click event to Settings. The warning markup now lives in the [Settings root](../../../settings/doc/architecture.md#todo-task-deletion-dialog-2026-12-23) so inspector scrolling and reveal animation cannot position it offscreen. The view does not own a second confirmation or alter task storage.

## Background controls and panel binding (2026-12-23)

[todo.html](../todo.html) places a background transparency slider in Todo's On-top Display card and calls the existing `editAddonOption` path. [clock-todo.html](../clock-todo.html) reads that instance option, falling back to 16% for older instances, and sets only the shared glass background alpha. The task rows and notification view are unaffected. The [clock entry](../../../../windows/index.html) applies its separate switch and percentage to the whole in-window stack.

## Combined Todo search row (2026-12-20)

[todo-management.html](../todo-management.html) keeps the project strip with a labeled + Project button, then groups Search, Sort, and Add in one toolbar. Search retains tag suggestions and global search; Sort retains the shared floating dropdown and per-project choice. The Tasks project filter remains independent of the saved on-top project choice in [todo.html](../todo.html). That on-top dropdown supplies its saved option to the [shared directive](../../../ui/doc/architecture.md), which restores selection after project options load. [Settings](../../../settings/doc/architecture.md) owns responsive widths, 20px task-row padding, and completion-circle alignment.

## Todo task rows on the child page (2026-12-20)

[todo-management.html](../todo-management.html) lets task titles wrap at the page's readable type size. The project chip appears in All or during a global search, where it distinguishes tasks, and a due label appears only when a date exists. The Todo Tasks section uses the existing snapshot, query, archive, and editor actions. [Settings](../../../settings/doc/architecture.md) owns the new full-width page and scroll treatment; the floating clock panel keeps its separate presentation.

Counter format and chart average, Date format, and Todo sort and dialog selects use the [shared Settings dropdown](../../../ui/doc/architecture.md). Their native value bindings and change handlers remain in their own fragments. Progress mode uses three direct buttons; Region's searchable zone selector remains specialized.

The selected Add-on's Text size, Counter Direction glow, and Progress length and thickness views, plus the Combined rail's Shared size control, use the [Settings range control](../../../settings/doc/architecture.md). Each fragment keeps its existing native range limits and save action. Numeric text is now in the temporary, screen-reader-hidden bubble inside the slider wrapper; the input's accessible label continues to identify the setting.

## Todo display scope (2026-12-21)

[todo.html](../todo.html) offers project scope and sort only. The panel can show all active tasks and keeps a +x link when more than ten match. The saved legacy horizon is used only by native recurrence generation.

[todo-management.html](../todo-management.html) shows each task’s project chip in All and global search, and hides it inside a named project when browsing without search. It shows due text only for dated tasks, in both active and archived views where applicable.

## Project and tag dialogs (2026-12-13)

The Todo project strip contains All, named projects, and the + action. A second click on the selected named project opens its edit dialog; project delete stays inside that dialog with a separate warning. The Tags button replaces inline tag management and opens a searchable dialog. No project remains a valid task group, shown under All and in project choices.

## Compact Todo controls (2026-12-13)

[Todo management](../todo-management.html) keeps All and named projects in a horizontal strip with the + creation control fixed at its right edge. Clicking an already selected project opens its Settings-root edit dialog; Tags opens a separate management dialog. No project remains available through All and task project fields. Filter and sort use the [shared dropdown](../../../ui/doc/architecture.md); Add Todo is an accessible + beside Sort on the row below search. The extra search hint is removed.

## Todo UI refinement (2026-12-13)

[Todo management](../todo-management.html) presents one search field with tag suggestions, compact task rows with full wrapped titles, and × delete icons with accessible names. The floating [clock Todo view](../clock-todo.html) uses the shared Todo title style, which shrinks then wraps long titles instead of truncating them.

[timer.html](../timer.html) renders the selected Timer's Settings-only Controls surface: icon mode buttons, hour/minute/second wheels before Start or after Reset, a numeric countdown face with an SVG progress ring during an active/paused/finished run, and icon-only Reset and Start/Pause actions. A center wheel value opens a numeric input for direct entry; its draft is local to Settings and only a validated duration reaches the saved option. The two countdown displays are mutually exclusive to save vertical space. The shared inspector omits Timer from its text action row. [timer-preferences.html](../timer-preferences.html) uses the shared switch style for its two warning preferences on the Settings tab only in countdown mode; the mode reset dialog uses the same style for “Don't show again.” The desktop clock row, menu, and Mouse palette remain separate views.

[counter-afk.html](../counter-afk.html) owns a separate Behavior card with the app-wide AFK switch, 1–240-minute idle timeout, 1–60-minute grace duration, default-on Continue on return switch, and Reset to defaults button. It uses the shared `setting-row`, switch, and action-button patterns from [DESIGN.md](../../../../doc/design/DESIGN.md) and the existing Settings save route. The final visible setting row has no bottom divider. The card keeps only control labels; [Counter away detection](../../../../doc/feature/COUNTER_AFK.md) holds the longer explanation about reading, video, and corrected time. [counter-appearance.html](../counter-appearance.html) retains Display format and Direction glow; Counter instance options still own format only.

[counter-workbench.html](../counter-workbench.html) contains the Counter chart and its white current-balance quote, signed daily change, range buttons, Off/Auto/10/50/200-day average selector, Fit, canvas, cursor readout, right-axis hit area, running pulse, and conditional loading/error text. Fixed periods without enough history are unavailable. The view stores no history or native settings.

The Counter table's Add counting balance action is a square + button with its translated name in the accessible label and tooltip. Each nondefault row uses the same × removal affordance as the Add-ons rail, with its full target name in the accessible label and tooltip; Counter deletion still requires confirmation. The pencil stays next to the displayed name while the whole name button remains the edit target.

The Counter Balances toolbar places its heading beside Add; the old explanatory paragraph is removed. Name buttons and Select controls retain their existing accessible labels and tooltips.

The Counter's [Appearance fragment](../counter-appearance.html) contains its shared Display format selector and app-wide Direction glow slider below the common appearance controls. Its Controls workbench contains Count up, Count down, Stop, and confirmed Reset as icon actions. The redundant counting hint and Counter Details modal are gone.

[counter-management.html](../counter-management.html) renders the Counting balances side of the workbench as a semantic table with keyed Alpine rows. Each row shows a name button that opens an inline Save/Cancel editor, signed balance, running state, Select, and Delete; Add sits beside the heading. Fixed columns stay inside the table frame without horizontal scrolling. Read-only text uses the shared bounded fitter and keeps full values in titles or accessible labels when visually clipped. Select and Add use the existing `counter_manage` route, and Delete still confirms. Default has ordinal zero and cannot be deleted. The clock renders only the selected numeric session; [counter-appearance.html](../counter-appearance.html) holds the shared format option. Settings owns the Reset confirmation and supplies translated fallback names from each stored ordinal.

The optional management view contract is declared by `managementViewKey` and `managementTitleKey` on a compiled add-on definition. [build-fragments.js](../../build-fragments.js) bundles only registered views: Counter's table is nested in its workbench, while [todo-management.html](../todo-management.html) owns Todo's Tasks page with active list, Add action, archive disclosure, and archived list. [todo.html](../todo.html) offers on-top project scope and sort. Task and Counter data still flow through their existing stores.

The [Settings rail member](../settings-row.html) marks its localized name for the [Settings fit-text directive](../../../settings/fit-text.js). The button keeps its full-name title and accessible text; visual fitting affects only font size and leaves add-on state and commands unchanged.

The Todo clock fragment is now composed into [addon-panel.html](../../../../windows/addon-panel.html), where its list can scroll within a screen-bounded surface. The clock page still builds the registered fragment bundle, but [main.js](../../../clock/main.js) excludes Todo from its rows. The Todo panel retains task controls and has no clock drag handler.

[clock-todo.html](../clock-todo.html) is the allowlisted Todo panel fragment with a complete/undo checkbox, adaptive-width name, project-color marker, detail card, and remainder link to Settings. It has no visible heading; a long list can scroll within the bounded panel. [todo.html](../todo.html) supplies the selected Settings inspector with project scope and sort. [todo-management.html](../todo-management.html) supplies add/edit/complete/undo/delete actions and an archive disclosure in the Tasks card. The shared modifier-only control remains in [settings.html](../../../../windows/settings.html).

Static labels in [date.html](../date.html), [region-clock.html](../region-clock.html), and [settings-row.html](../settings-row.html) now carry explicit `data-i18n-*` keys. The [shared localization runtime](../../../i18n/doc/architecture.md) translates these build-time fragments when Alpine inserts them; reactive `x-text` labels still use `t()`. No add-on option or layout contract changed.

[settings.html](../../../../windows/settings.html) keeps Counter's Reset confirmation dialog. [counter-appearance.html](../counter-appearance.html) owns the app-wide 0–100% Direction glow slider in the selected Counter's Appearance card. The Controls workbench dispatches Count up, Count down, and Stop through the existing action IDs. The [clock row](../clock-row.html) colors Counter text by signed state and gives it a spoken signed label; it does not add a modifier-click action. Its `up`/`down` class and glow alpha use [text-glow.css](../../../ui/text-glow.css), which also styles the clock's Ctrl glow. A paired neighbor receives no glow. The fragments are selected from the fixed [registry](../../registry.js) at build time.

The glow stylesheet selects `.addon-line.addon-motion-*` explicitly for the desktop clock. This outranks the clock's later base text-shadow rule in the production bundle. The glow colors are lighter blue/red shades of the [DESIGN.md](../../../../doc/design/DESIGN.md) accents; Counter's signed text color is independent.

The Counter selectors set 4px and 8px blur distances to keep the glow close to its smaller text. The Ctrl-held clock leaves those variables unset and keeps the 10px and 20px defaults in the same CSS rule.


[timer.html](../timer.html) keeps its mode selector active while running. Timer's [preferences fragment](../timer-preferences.html) edits presets and can re-enable both reset warnings through Settings' save controller. Both preset editors use shared card styles, while their saved lists and warning preferences remain independent. The fixed fragment registry includes both views at build time, with no runtime HTML loading.

[region-clock.html](../region-clock.html) renders an Alpine combobox only for a selected Region instance. Its bounded listbox shows city/country labels and the exact IANA ID; the text field matches country, city, or ID and supports arrow keys, Enter, Escape, and pointer selection. The [Settings-only picker](../../builtins/region-picker.js) owns transient search state and the localized search records. The view calls `editAddonOption` only for a selected ID. [settings.css](../../../settings/settings.css) keeps results within the inspector's scrollable document flow.

The [Settings row](../settings-row.html) is an Add-ons overview rail member with a grip, SVG icon and name button, enabled switch, and Remove button. The name button opens the instance’s child page. [settings.html](../../../../windows/settings.html) owns the paired group control, shared scale, Split control, full-width selected inspector, and Add catalog. Icon path data comes from each required [registry](../../registry.js) definition and also labels the installed sidebar child. [clock-row.html](../clock-row.html) keeps the centered desktop layout derived by [layout.js](../../layout.js); a hidden partner leaves one visible member.

[progress.html](../progress.html) supplies the selected Progress controls. [progress-preferences.html](../progress-preferences.html) contains the countdown-only preset editor and warning preference, while [progress-appearance.html](../progress-appearance.html) contains bar length, thickness, and percentage; values remain text-bound.

These fragments contain static Alpine markup for the clock and Settings. See the [host architecture](../../doc/architecture.md) and [frontend architecture](../../../doc/architecture.md) for their data sources.

[clock-row.html](../clock-row.html) owns the shared clock row and its click boundary. A later compiled type can register a special clock view without changing the row. [settings-row.html](../settings-row.html) owns only rail selection, drag, and visibility. [date.html](../date.html), [region-clock.html](../region-clock.html), [timer.html](../timer.html), [progress.html](../progress.html), and [todo.html](../todo.html) contain type-specific Settings controls; [counter-appearance.html](../counter-appearance.html), [timer-appearance.html](../timer-appearance.html), and [progress-appearance.html](../progress-appearance.html) contribute display controls to Appearance. Timer and Progress each contribute an allowlisted preferences card. The type slots expand from the fixed [registry](../../registry.js).

[counter-appearance.html](../counter-appearance.html) saves a per-instance format choice through `editAddonOption`, using hours/minutes/seconds for older options without a format field. Reset stays in the Controls card. [clock-row.html](../clock-row.html) renders the resulting text at the configured add-on size; the parent [clock page](../../../clock/main.js) measures the container and resizes the native window when the hour or day count widens.

[build-fragments.js](../../build-fragments.js) reads only registered files beneath this folder and inserts them through Vite's `transformIndexHtml` step in development and production. Missing or unknown slots fail. Alpine receives the composed markup before initialization; no runtime `x-html`, remote template, settings-provided markup, or arbitrary include path is used. Runtime values use text and attribute bindings. `x-for` keeps one row root and type fragments inherit the row's `addon` scope. Static IDs and per-instance IDs remain distinct.

The host owns action availability. Views call the page's add-on host methods and do not invoke Tauri commands directly. [style.css](../../../clock/style.css), [settings.css](../../../settings/settings.css), and Progress's [progress.css](../../builtins/progress.css) style the assembled views.

## Todo List improvements (2026-12-13)

`todo-management.html` provides project tabs, warnings for project/task deletion, transfer, search, sort, tags, timestamps, and archive. `clock-todo.html` keeps a compact list and puts project and timestamps in details. `todo.html` provides on-top project and sort controls.

## Todo display update (2026-12-21)

Todo Tasks removes manual order controls and hides an empty support row in a selected project. The on-top options fragment contains project and sort selects.

## Todo display correction (2026-12-21)

On-top Display shows project scope, sort, and background transparency controls. In Todo Tasks, Details is nested in the title column so a project row without metadata has no reserved gap.

## Todo description visibility (2026-12-21)

The Todo Tasks Details disclosure renders the saved task description when it has text, before timestamps and priority.

## Compact Todo Details (2026-12-21)

[todo-management.html](../todo-management.html) now shows a nonempty description as plain text, followed by one compact date and priority line. The date reuses the Date add-on's calendar path and retains a localized Created accessible name. Completed time and tags remain available below it when present. The disclosure still uses the native `details` element and leaves task actions in their existing column.
