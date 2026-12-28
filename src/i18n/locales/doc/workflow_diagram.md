# Locale catalog workflow

Todo Tasks/Recurring/Settings navigation and icon actions → `t()` → matched keys in [all four catalogs](architecture.md). Retention confirmation substitutes `{count}`; Pause/Resume, Delete, and the series Delete confirmation substitute `{name}`. The latter explains that retained task instances become one-time tasks. The native commands receive stable enum values (`never`, `week`, `month`, `year`, and series actions), not translated labels. The build-time localization check verifies key and placeholder parity.


## Timer auto-hide labels (2026-12-28)

Timer Appearance renders `addons.showAfterStart` and, when enabled, `addons.hideFinishedAfter30Seconds` through `t()`. The same translated strings supply the visible titles and switch accessible names; the localization check verifies all four catalogs.

## Progress names and controls (2026-12-27)

Locale lookup supplies the numbered fallback for unnamed Daily time rows in Settings Controls. Renamed values persist as user content. The Progress wheel reads translated labels from each catalog.

Progress mode buttons and the Date range heading read their catalog keys when Settings renders. The Controls output passes its computed `percent` into `addons.currentProgressPercent` for one complete accessible name. The normal localization check verifies the key and placeholder in all four files.

The four [catalog files](architecture.md) are static inputs to the [shared translator](../../index.js). The parent [localization workflow](../../doc/workflow_diagram.md) covers page rendering and language changes.

```mermaid
classDiagram
    class catalogs {
      en
      zh_Hans
      zh_Hant
      ja
    }
    class translate {
      language
      key
      vars
    }
    catalogs --> translate : message lookup
```

The diagram depicts the JavaScript catalog map and translation function, not persisted classes. The [localization check](../../../../scripts/check-i18n.mjs) reads every catalog at build time and rejects mismatched keys, variables, references, or cycles. It also checks that each tutorial action sentence names the control shown in its visual hint. Missing supported-language values therefore fail the normal build; runtime language selection remains in the parent module.

The selected Progress Settings card asks the same catalog map for `addons.countdownPresets` as Timer. Progress Appearance asks for its existing bar labels. The removed add-on Details button makes no lookup; Todo task Details uses `addons.todoDetails` separately.
