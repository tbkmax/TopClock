# Bundled locale catalogs

The four catalogs contain Todo Recurring tab, series status/action, Archive retention choice, and deletion-confirmation messages. The series Delete action has a `{name}` label and confirmation that existing tasks stay as one-time tasks. Pause/Resume labels remain for the reversible icon toggle; the unused permanent Stop label and prompt, along with the Recurring and retention helper sentences, no longer have keys. `{name}` and `{count}` remain named placeholders, and icon actions use the same translated strings for titles and accessible names. No language setting or native database value is translated on disk; see [localization rules](../../doc/architecture.md#adding-or-changing-text).


## Timer auto-hide labels (2026-12-28)

All four catalogs call the existing Timer visibility control “Show only after Start” and add `addons.hideFinishedAfter30Seconds` for the conditional, default-off switch. The keys are view labels only and do not change stored language settings.

## Progress range names and countdown (2026-12-27)

All four catalogs provide Progress range name labels, numbered fallback names, rename and validation controls, and Progress countdown wheel terms. Progress wheel messages use their own keys so Timer wording can evolve independently.

Progress Controls adds `addons.dateRange` as a visible heading and `addons.currentProgressPercent` as the full accessible name for its single read-only percentage. The mode buttons reuse the existing three mode names. The removed week-grid and auto-hide helper paragraphs no longer have catalog entries. All four catalogs provide the same `{percent}` placeholder; no saved locale value or native message shape changed.

This folder owns one JavaScript message object per supported language: [English](../en.js), [Simplified Chinese](../zh-Hans.js), [Traditional Chinese](../zh-Hant.js), and [Japanese](../ja.js). [index.js](../index.js) imports them synchronously for all frontend WebViews. Each object uses the same stable keys; the English file defines the key set. The objects contain UI and `tutorial.*` messages, including `{{control.key}}` references and `{variable}` placeholders.

The guide now stores one `tutorial.<step>.<action>` sentence per action row rather than one paragraph per step. Its gesture captions and arrow button names are also localized here. Named controls in those sentences still use `{{control.key}}` references; [presentation.js](../../../tutorial/presentation.js) supplies the same keys to the guide's illustrated hints. The [parent localization architecture](../../doc/architecture.md) defines key ownership, fallback, validation, and the native tray boundary. These files contain bundled data only: no settings persistence, network loading, or locale detection occurs here. A class diagram would imply runtime objects or inheritance that these plain message maps do not have.

Both Timer and Progress use `addons.countdownPresets` for their Settings card heading. The former add-on Details action labels are absent from all four catalogs; `addons.todoDetails` still labels the Todo task disclosure.
