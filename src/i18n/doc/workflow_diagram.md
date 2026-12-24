# Frontend localization workflow

## Timer Appearance label (2026-12-24)

The registered Timer Appearance fragment requests `addons.showAfterStart` from the shared translator for its visible label and accessible switch name. Changing language replaces the text without editing the saved Timer option.

## Timer preset card labels (2026-12-23)

Settings language → shared Countdown presets card title, concise Timer No presets state, and existing warning labels → inline Timer Settings card. Saved presets and warning values stay language-independent.

Settings language → `data-i18n-*` on the Clock controls or `t()` in the Todo fragment → translated control labels. Slider values and native setting fields do not change with language.

## Grouped Todo editor summaries (2026-12-20)

Editor input or language change → localized Schedule, Organize, and Workflow summaries → collapsed section buttons. Native task values remain unchanged; the visible labels update through the existing `t()` path.

## Todo toolbar labels (2026-12-20)

Settings language → `t()` → Search tasks, Project, and Sort labels in Todo Tasks. The project action shows a plus glyph followed by the translated Project label. Query values remain language-independent.

## Todo display copy (2026-12-13)

Todo definition heading and view helper → four-language message keys → Settings inspector; `horizon_weeks` remains language-independent.

## Tag dialog label flow (2026-12-13)

Tag dialog state → search/no-match and named Delete keys → localized controls. The project label beside a tag resolves through the existing project name or No project key.

## Compact Todo label flow (2026-12-13)

Existing Todo option keys → native option text → shared floating trigger and panel. Existing Add project/Add Todo keys → icon accessible names.

## Todo UI refinement (2026-12-13)

Todo query and transfer controls → translated labels and accessible names → localized Settings and editor views.

The Timer Controls view asks Settings `t()` for its icon names, wheel units, duration group label, center-value typing hint, and mode reset dialog and switch text. Changing the Settings language updates those labels without changing the saved seconds or native Timer session.

The Add-ons inspector asks `translate` for the two bulk disclosure button names with the selected add-on's localized name. A language change updates their accessible labels and hover titles without changing the per-instance fold state or native settings.

The Counter Away detection card resolves its Reset to defaults label through the current Settings language. Resetting preferences stores only language-independent fields.

Settings and the popup resolve AFK labels, grace minutes, and return-choice copy in the current language. A timely return shows the translated result during the popup transform; its stored inbox key changes to returned-stopped or continued. Expiry and cancellation use their own result keys without saving translated text.

Settings resolves notification message keys for the current language in one chronological inbox. Acknowledge and Delete icon buttons use translated accessible names; Timer Delete uses a separate label that explains cancellation of all Timer snoozes. Clear all renders a translated visible label and asks for translated confirmation that deletion includes pending snoozes. The popup resolves its source, Timer title, message, Snooze, and Stop after loading the active notice; language changes re-render those labels without changing stored records.

The Counter Chart controller requests the current-balance and today-change labels, average option labels, an availability tooltip, and loading/error text through the Settings `t()` method. Timestamp ticks, the cursor date, and percentage digits use the effective locale. Its canvas receives an accessible name from the selected balance's translated fallback or stored custom name. Language changes update the selector and card without changing the native history or saved settings.

When Settings renders Shortcuts with Mouse palette disabled, its existing translation lookup resolves `palette.disabledHint`. An older empty key resolves `palette.chooseKey` in a disabled selector placeholder. Guide text, including the finish notice that Mouse palette can be turned off anytime, continues through the separate tutorial copy table using the same saved or system language choice.

General resolves its Replay labels through `translate`. The guide uses `resolveLanguage` and its own four-language copy table; changing language on the welcome screen uses a targeted native settings save, then updates all WebViews through the ordinary settings event.

The Shortcuts template asks `translate` for the Interaction activation label and three option names regardless of which modifier is selected. Changing language re-renders the labels without changing the saved mode code. The native monitor reads that code independently of the UI language.

The Counter + button resolves its translated action name for accessibility and tooltip display only. A row's × button resolves the target-specific Delete accessible label and confirmation text; neither icon button displays a translated text label.

Counter Balances no longer requests a helper sentence. Add, column headings, and per-row accessible labels still resolve through their existing translation keys.

Counter Appearance translates the existing Direction glow label and percentage while the shared Settings slider saves the numeric value. Counter's removed Details modal no longer requests its helper-text translation.

Settings resolves `addons.counterControls` for the Counter options card heading in the selected language. Its action and format labels use the existing translation keys; the former hint has no lookup.

The Counter Balances card translates fallback names from each row's ordinal, table headings, running state, and management controls in the selected Settings language. A stored custom name is displayed directly. Row-specific accessible labels and Delete/Reset confirmations interpolate the target's current display name. The Todo Tasks card heading follows the same language selection.

The editor resolves the saved/system language on load and refreshes when `clock-settings-changed` arrives. Clock, Settings, menu, and palette Todo labels use existing `translate` calls, including state-dependent complete/undo labels, archive open/close text, and the remaining-task count. Task names and descriptions are user text and are not translated.

The Clock and Shortcuts group headings, control labels, and accessibility names resolve through the existing `data-i18n-text` and `data-i18n-aria-label` paths. Settings filters add-on shortcut actions before their labels are translated, and the removed Timer prompt is no longer requested. All four language rows use the same keys; no translation is needed for the saved numeric percentage or boolean schedule fields.

The modules below are JavaScript functions and data, not ES classes. The class diagram shows their ownership and use.

```mermaid
classDiagram
    class messages {
        +key: four locale strings
    }
    class translate {
        +language
        +key
        +vars
    }
    class localizeDocument {
        +language
    }
    class resolveLanguage {
        +preference
        +systemLocale
    }
    translate --> messages
    localizeDocument --> translate
    localizeDocument --> messages
    localizeDocument --> resolveLanguage
```

[index.js](../index.js) reads [messages.js](../messages.js). A page resolves the effective language, sets its HTML `lang`, and calls `localizeDocument`. The translator reads explicit keys in static HTML and in new Alpine nodes observed by `MutationObserver`; Alpine's `x-text` labels call `t()` independently.

```mermaid
sequenceDiagram
    participant User
    participant Settings as settingsApp
    participant I18n as i18n/index.js
    participant DOM as Settings markup
    participant Rust
    User->>Settings: Choose language
    Settings->>I18n: resolveLanguage and localizeDocument
    I18n->>DOM: Replace marked static text and attributes
    Settings->>Rust: update_settings after preview
    Rust-->>Settings: clock-settings-changed
```

Only the language preference is durable. The DOM observer and original text nodes belong to one webview. Save failure recovery follows the [Settings workflow](../../settings/doc/workflow_diagram.md); native tray localization is outside this folder.

The Settings Counter Reset modal resolves `addons.counterResetWarning` through the same `translate` path before dispatching a confirmed native Reset. The text describes history deletion; translation itself never changes database state.

The Counter format select resolves its label and both choices through `translate` in [counter-appearance.html](../../addons/views/counter-appearance.html). A language change updates those labels through Alpine; choosing a format saves `hms` or `dhm` through the existing add-on option route, without translating the stored value.
The Settings inbox and Timer popup pass a stored notification message key through `translate` using the current effective language. The popup listens for saved settings changes; the inbox follows Settings language changes. Status symbols have translated accessible names and titles while remaining icon-only on screen.

## Todo List improvement flow (2026-12-13)

UI keys and notice message keys → translation lookup with variables → localized Settings, editor, clock panel, popup, and inbox text.

## Todo display flow (2026-12-21)

Todo controls request localized project-sort and display-scope labels; stored values remain language-neutral.

## Todo display correction flow (2026-12-21)

On-top Display heading -> localized key; project and sort labels remain localized; no week-range copy renders.

## Todo description flow (2026-12-21)

Description draft -> localized Description or No description in the editor summary; Settings Details uses the localized Description label.
