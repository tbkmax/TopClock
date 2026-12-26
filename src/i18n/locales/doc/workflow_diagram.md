# Locale catalog workflow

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
