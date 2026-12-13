# Clock menu architecture

[windows/menu.html](../../../windows/menu.html) loads [menu.js](../menu.js) and its [menu.css](../menu.css) in a separate hidden WebView. The Alpine `clockMenu` component consumes native open/dismiss and settings events, asks the [add-on host](../../addons/doc/architecture.md) for current action and switch descriptors, measures the menu surface through [shared UI](../../ui/doc/architecture.md), and requests Rust window fitting. It closes first-level commands on success while keeping eligible choice disclosures open. Native action validation and persistence remain in Rust; this folder holds only transient menu state. See the [parent frontend architecture](../../doc/architecture.md).

The page imports the fixed bundled add-on registry and localization. It neither loads remote content nor owns the native click-through rule. The HTML entry, Tauri window label, commands, and event names remain unchanged after the module move.
