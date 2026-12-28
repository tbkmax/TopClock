# Frontend localization architecture

## Timer auto-hide names (2026-12-28)

The [four catalogs](../locales/doc/architecture.md) name the existing Timer visibility switch Show only after Start and provide a new complete label for the conditional finished auto-hide switch. Both visible and accessible names read the same keys; no dynamic key family or saved language value changed.

## Progress names and countdown (2026-12-27)

Progress's range names use a localized numbered fallback for old and new unnamed ranges in the Controls grid. Countdown wheel labels have matching keys in all four catalogs. The clock does not display range names.

Progress Controls uses existing localized mode names and new Date range and Current progress keys. The percentage output supplies `{percent}` to one complete accessible message, while the visible number remains language-independent. [Locale catalogs](../locales/doc/architecture.md) own those values.

The [locale catalog folder](../locales/doc/architecture.md) contains one bundled JavaScript file for each supported language: English (`en`), Simplified Chinese (`zh-Hans`), Traditional Chinese (`zh-Hant`), and Japanese (`ja`). [locales/index.js](../locales/index.js) imports them synchronously; pages need no network request for text. [index.js](../index.js) resolves the saved `system` or explicit language, translates stable keys, substitutes named variables, resolves `{{other.key}}` references, formats weekdays, and updates marked static markup and later Alpine template clones. Reactive labels call `translate` through their page's `t()` method.

The `ClockSettings.language` preference remains a native setting; catalog text is never persisted. Unsupported system languages resolve to English. The normal build rejects missing values for a supported language; if a runtime caller asks for an unknown key, the translator returns the key so legacy native notification records remain readable. No key or locale identifier changed during the catalog migration. See the [parent frontend architecture](../../doc/architecture.md) and [native locale resolver](../../../src-tauri/src/platform/locale.rs).

Timer and Progress Settings cards share the existing `addons.countdownPresets` heading key. The removed add-on Details action and dialog have no remaining catalog labels; Todo task Details uses its separate `addons.todoDetails` key.

The [tutorial adapter](../../tutorial/copy.js) prefixes guide keys with `tutorial.` and calls the same translator. Each guide action row has its own complete localized sentence; [presentation.js](../../tutorial/presentation.js) supplies ordered keys and visual hints without storing translated markup. Guide sentences that direct a user to a named tab, button, add-on, or action reference that control's key, such as `{{tab.general}}`; they do not copy its translated name. References resolve before `{variable}` substitution, so a sentence can still move a variable to the position its language needs. `tab.general` names the General tab, `app.settings` names the Settings window/action, and `notifications.global` names the global section inside Notification settings. These are different concepts, so they remain separate keys even where English uses “General.” Reuse a key only when the same control or concept must have the same displayed name.

The [localization check](../../../scripts/check-i18n.mjs) runs before `npm run build` and `npm run test:frontend`. It checks duplicate, missing, extra and empty keys; malformed placeholders; variable and reference sets across languages; unknown references and cycles; literal keys in frontend markup and code; guide action keys and visual-hint control references; and the Rust tray's shared Quit and Settings names. Dynamic key families and templates are declared in that check. [Frontend tests](../../frontend.test.js) and [guide tests](../../tutorial/steps.test.js) cover runtime interpolation and rendered control names. The tray remains a native Rust module; its shared names are checked for parity rather than loaded from JavaScript.

## Adding or changing text

1. Read this section and the [locale folder architecture](../locales/doc/architecture.md). Choose a stable key for the actual UI concept. Keep separate keys when grammar, context, or meaning differs; do not use the English phrase itself as an ID.
2. Add the key to all four [locale files](../locales/doc/architecture.md). Write complete messages with `{namedVariables}`; avoid concatenating translated fragments. For a guide action, add its ordered row in [presentation.js](../../tutorial/presentation.js). A sentence naming a visible control uses `{{existing.controlKey}}`, and the visual hint uses that same key; the [build check](../../../scripts/check-i18n.mjs) verifies the relationship.
3. Bind the key through `data-i18n-*` or `t()`/`translate()`. For a computed family of keys, register every template or concatenated prefix and validate its possible results in the check script. A native tray name shared with the frontend must pass its parity check.
4. Run `npm run check:i18n`, `npm run test:frontend`, and `npm run build`. Review the result in each supported language at the smallest relevant WebView width; automated checks cannot judge wording or text fit.

The rules follow [W3C guidance on string reuse and context](https://www.w3.org/International/techniques/authoring-html.en?open=style), [Microsoft guidance on externalized strings and terminology](https://learn.microsoft.com/en-us/globalization/methodology/software-internationalization), and [ICU guidance on complete messages and movable placeholders](https://unicode-org.github.io/icu/userguide/format_parse/messages/). This project uses a small local reference mechanism, not ICU MessageFormat syntax or plural rules.
