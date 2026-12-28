# Frontend localization workflow

## Timer auto-hide names (2026-12-28)

Timer Appearance → `t()` → matched visibility labels in the four catalogs → visible row titles and switch accessible names. The build-time localization gate verifies key parity; native narrow-width layout remains a live check.

## Progress settings and display (2026-12-27)

Lookup provides the fallback range name in Controls; user-entered names remain persisted content. Build-time catalog checks keep Progress controls and accessibility labels aligned in all languages.

Progress Controls mode and date labels → `t()` → four locale catalogs. The computed single percentage → `t('addons.currentProgressPercent', { percent })` → output accessible name. The existing runtime language choice re-renders these bindings; no saved percentage string is introduced.

One selected language drives all bundled WebView text. The locale files and their ownership are described in [architecture.md](architecture.md); the [tutorial adapter](../../tutorial/copy.js) uses the same translator.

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
    class localizeDocument {
      language
    }
    class resolveLanguage {
      preference
      systemLocale
    }
    catalogs --> translate : keyed messages
    resolveLanguage --> localizeDocument : effective language
    localizeDocument --> translate : marked text and attributes
```

These are module functions and a plain catalog map, not persisted classes. [index.js](../index.js) implements the relationships. DOM text nodes and the observer belong to one WebView; only the language preference is durable in native settings.

```mermaid
sequenceDiagram
    participant User
    participant Settings
    participant I18n as i18n/index.js
    participant Catalog as locales/*.js
    participant UI as WebView DOM
    User->>Settings: Select language
    Settings->>I18n: resolveLanguage and localizeDocument
    I18n->>Catalog: Find key and resolve control references
    Catalog-->>I18n: Localized message
    I18n->>UI: Replace marked text and attributes
    Settings->>Settings: Save language through native settings
```

The same lookup serves Alpine `t()` labels and the guide's `tutorial.*` action rows. The guide renders the matching control label in a separate visual hint from the same catalog key; the sentence remains a complete translation. A saved settings event makes each WebView resolve its effective language again; the native tray updates through its separate Rust path. A failed Settings save follows the [Settings recovery workflow](../../settings/doc/workflow_diagram.md).

Progress and Timer both resolve the Countdown presets card title through `addons.countdownPresets`. Progress bar Appearance rows resolve their existing length, thickness, and percentage keys in the same way; no new translated value is persisted.

Before Vite builds, [check-i18n.mjs](../../../scripts/check-i18n.mjs) reads every locale and referenced source file. It exits nonzero for catalog or control-name contract violations. Runtime fallback to English applies to an unsupported system language, not to a supported catalog missing a key; missing supported values are a build error.
