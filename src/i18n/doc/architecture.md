# Frontend localization architecture

## Timer visibility label (2026-12-24)

[messages.js](../messages.js) gives Timer's Appearance switch one Show from Start until Reset label in all four bundled languages. The label is also the switch's accessible name; the saved `show_after_start` Boolean is language-independent.

## Timer preset card copy (2026-12-23)

[messages.js](../messages.js) reuses the existing four-language Countdown presets title for Timer's Settings card and adds a short No presets empty state. The former Timer-only helper sentence and redundant Timer-specific title are removed. Preset values, warning flags, and menu labels keep their existing keys.

## Background setting labels (2026-12-23)

[messages.js](../messages.js) labels the Clock background switch, its transparency slider, and Todo's On-top Display background slider in English, Simplified Chinese, Traditional Chinese, and Japanese. Saved booleans and percentages stay language-independent.

## Grouped Todo editor labels (2026-12-20)

[messages.js](../messages.js) supplies Schedule, Organize, Workflow, and section summary labels in the four bundled languages. [The editor](../../addons/todo-ui/todo-editor.js) builds summaries from localized priority and repeat labels, the due date, and counts of tags or dependencies. Removed helper copy and the old Enter hint no longer render.

## Todo search toolbar labels (2026-12-20)

[messages.js](../messages.js) provides concise Search tasks and Project labels in all four bundled languages. The Todo Tasks page uses Project in its + Project action and no longer shows Due only. Sort values and Todo storage remain language-independent.

## Todo display label (2026-12-13)

[messages.js](../messages.js) translates the On-top Display heading and its project and sort controls in four languages. The old week-range helper no longer renders.

## Tag dialog labels (2026-12-13)

The all-project tag dialog uses four-language search, no-match, and named Delete labels. Existing project and tag control keys label the dialogs; tag names remain user content.

## Compact Todo labels (2026-12-13)

The icon-only project and task + buttons reuse the existing translated Add project and Add Todo accessible names. The removed search hint no longer has a message key. Floating dropdowns read the localized option text from the existing native selects.

## Todo UI refinement (2026-12-13)

Todo tag suggestions, clear-search action, and named transfer dialog use keys in [messages.js](../messages.js) for every bundled language. Task and tag names remain user text; visible tags use the `#` prefix.

[messages.js](../messages.js) supplies four-language Timer Controls heading, hour/second labels, duration group name, click-to-type hint, and accessible increase/decrease names for the icon and wheel UI. The Timer view reuses existing translated mode and Start/Pause/Reset names. The mode reset title, body, and warning preference now describe mode switching alone because duration editing is locked after Start until Reset. The old pause-to-edit hint was removed. Numeric duration and saved mode codes remain language-independent.

[messages.js](../messages.js) supplies four-language accessible names and hover titles for the Add-ons inspector's icon-only Expand all and Fold all controls. Each name includes the selected add-on's localized name; only the visual fold state is stored, never translated text. The [Settings architecture](../../settings/doc/architecture.md) owns the controls and persistence.

The Counter Away detection card's Reset to defaults button has a four-language label in [messages.js](../messages.js).

[messages.js](../messages.js) supplies four-language Counter AFK control labels, prompt, and stopped/continued/canceled inbox text. The live question selects copy for the saved return choice and interpolates `{minutes}` from the saved grace setting; detected-return results have fixed text in the popup and inbox. Long explanatory strings are absent from the Settings card and live in [the feature guide](../../../doc/feature/COUNTER_AFK.md). Saved settings and native notices retain stable language-independent fields and message keys.

The notification inbox and popup use the same four-language message keys in [messages.js](../messages.js). The popup keeps Timer Snooze and Stop; the inbox uses Acknowledge and Delete labels for accessible icon buttons, plus Clear all and its permanent-deletion confirmation. A Timer-specific Delete label states that all Timer snoozes are canceled, including unrelated ones. Removed Close, Mark read, Earlier, and read-state symbol labels after those controls left the UI. Native records keep message keys so changing language translates existing notices without rewriting SQLite.

[messages.js](../messages.js) supplies four-language Counter Chart headings, quote labels, controls, Off/Auto/10/50/200-day average options, history-availability tooltip, status, and accessibility text. The plot has no persistent gesture caption. Range IDs remain fixed short tokens (`1D` through `All`); the chart formats axis and cursor-readout dates with `Intl.DateTimeFormat` for the effective Settings language. No translated text enters persisted Counter state.

[messages.js](../messages.js) includes a translated off-state hint and the disabled “Choose a key” placeholder for the Settings Mouse palette key. Guide titlebar labels, palette exercise steps, and the completion notice remain in the tutorial feature's [copy.js](../../tutorial/copy.js).

General's Replay tutorial labels have four-language keys in [messages.js](../messages.js). The tutorial's longer step copy stays with the feature in [tutorial/copy.js](../../tutorial/copy.js), using the same saved/system language resolver. This keeps the guide's copy and steps together.

The Interaction activation label and three concise option names have keys in [messages.js](../messages.js), with English, Simplified Chinese, Traditional Chinese, and Japanese text. They appear for Ctrl, Alt, and Shift without explanatory subtext or a duration in Brief hold. Saved mode codes stay language-independent; the Shortcuts page resolves visible labels through its existing `t()` binding.

The Counter table's × removal control uses the translated target-specific accessible label and confirmation text. Its former visible Delete label is no longer bundled. The + button has no visible text, but its accessible label and tooltip use the existing four-language Add counting balance translation.

The removed Counter Balances helper paragraph has no translation key; the table and row action labels remain translated in all four languages.

Direction glow keeps its existing four-language label in Counter Appearance. The old modal-only helper sentence was removed with Counter Details; the saved preference is language-independent.

The Counter options card has a specific translated Controls heading in [messages.js](../messages.js). The removed explanatory hint is no longer in the bundle or rendered view; action and format labels retain their existing keys.

[messages.js](../messages.js) supplies Counter balance table headings, selection and running states, row-specific accessible names, default and numbered fallback names, Delete confirmation, and selected-balance Reset warning in English, Simplified Chinese, Traditional Chinese, and Japanese. It also supplies the Todo Tasks card heading. Names entered by the user are stored unchanged; only fallback names are translated.

[messages.js](../messages.js) now includes Todo editor, recurrence, due-range, archive, undo, delete confirmation, overflow count, due-state, and modifier-only labels in English, Simplified Chinese, Traditional Chinese, and Japanese. The focused Todo editor uses the same language resolver as the other bundled pages and updates after settings changes.

The Clock tab's Time, Appearance, and Visibility group headings, the Shortcuts tab's Interaction and System shortcuts headings, and the Clock visibility controls have stable keys in [messages.js](../messages.js) for all four bundled languages. The old Timer enablement prompt has no key because absent Timer actions are filtered before rendering. Shortcut visibility is language-independent; see the [Settings architecture](../../settings/doc/architecture.md).

This folder owns bundled frontend text for the clock, Settings, menu, palette, and add-on views. See the [parent frontend architecture](../../doc/architecture.md) for those pages and the separate Rust tray translations.

[messages.js](../messages.js) stores English, Simplified Chinese, Traditional Chinese, and Japanese strings together by stable key. [index.js](../index.js) resolves the saved or system language, interpolates `{variables}`, formats localized weekdays, and applies explicit `data-i18n-*` keys to static markup. Reactive Alpine labels call `translate` through each page's `t()` method. The static translator handles text, title, aria-label, and placeholder attributes in initial markup and later Alpine template clones. It preserves the original text node for language switching and does not replace child elements.

The translations are local bundle data and require no network access. `ClockSettings.language` is persisted by Rust; system locale is read at startup and is not saved. Unknown locale preferences and missing translations fall back to English where a row exists; an unknown key returns the key itself. The [Settings page](../../settings/doc/architecture.md) previews a language change before its normal save. All four locale variants share one key and variable contract, checked by [frontend tests](../../frontend.test.js).

The `addons.counterResetWarning` row tells users in all four explicit languages that confirmed Reset clears the named selected balance and its history. The confirmation modal belongs to [Settings](../../settings/doc/architecture.md); this folder supplies only its text.

`addons.counterFormat`, `addons.counterFormatHours`, and `addons.counterFormatDays` label the Counter's two manual display formats in all four languages. [Counter Appearance](../../addons/views/counter-appearance.html) binds these keys; the persisted `hms` and `dhm` values are language-independent.
`messages.js` also owns the four-language notification inbox, preference, Timer popup, action, and accessibility labels. Native history stores stable message keys so changing the app language re-renders messages without rewriting records. User-supplied messages are not part of this first Timer producer.

## Todo List improvements (2026-12-13)

The explicit four-language catalog includes Todo project, dependency, recurrence, state, filter, sort, and notification labels. Dynamic task names render as text and overdue notice subjects use the same translated template.

## Todo display update (2026-12-21)

The Todo project sort and on-top project selector have labels in all four bundled languages.

## Todo display correction (2026-12-21)

The English Todo tab heading is On-top Display. The removed due-week field and helper text no longer have translation keys.

## Todo description visibility (2026-12-21)

The Organize summary uses the existing Description label and a new No description label in all four languages.
