# Add-on test architecture

This folder contains Node tests for the add-on definitions, state, layout, and pure display helpers. It ships no runtime code. [layout.test.js](../layout.test.js) exercises pointer placement and pair release bounds using stub rail, content, and card geometry. [counter.test.js](../counter.test.js) checks Counter formatting, host actions, and the Today only display against the same [chart data helpers](../../builtins/counter-chart-data.js) used by Settings and the clock. The [parent architecture](../../doc/architecture.md) owns production add-on boundaries.

[registry.test.js](../registry.test.js) checks that registered add-on section title keys exist in all four [locale catalogs](../../../i18n/locales/doc/architecture.md). The repository-wide [localization gate](../../../../scripts/check-i18n.mjs) checks the rest of the key and reference contracts.

A class diagram would imply runtime types owned by this test folder, so it does not apply. Native Counter storage and configuration tests remain in [Rust](../../../../src-tauri/src/addons/doc/architecture.md) and [configuration](../../../../src-tauri/src/config/doc/architecture.md).
