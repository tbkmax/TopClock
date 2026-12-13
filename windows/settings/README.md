# Settings panel source

The Add-ons panel owns the inspector section headings, slide disclosures, and top-right Expand all and Fold all icon buttons. [Settings logic](../../src/settings/settings-inspector.js) remembers each instance's fold state outside native add-on settings.

The five HTML fragments correspond to the Notifications, Clock, Add-ons, Shortcuts, and General panels of [Settings](../settings.html). [assemble.js](assemble.js) requires exactly one slot for each panel and replaces it at build time. The add-on fragment plugin then fills the Add-ons panel's registered view slots.

All panels remain under the one `settingsApp` Alpine scope in the entry page. Keep IDs, tab labels, event handlers, and native command names aligned with [Settings logic](../../src/settings/doc/architecture.md). Editing a fragment reloads the Settings page in Vite development. The build and frontend tests verify assembly; native window behavior still needs a live check after page-path changes.
