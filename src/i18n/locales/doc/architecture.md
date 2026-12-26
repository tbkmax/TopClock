# Bundled locale catalogs

This folder owns one JavaScript message object per supported language: [English](../en.js), [Simplified Chinese](../zh-Hans.js), [Traditional Chinese](../zh-Hant.js), and [Japanese](../ja.js). [index.js](../index.js) imports them synchronously for all frontend WebViews. Each object uses the same stable keys; the English file defines the key set. The objects contain UI and `tutorial.*` messages, including `{{control.key}}` references and `{variable}` placeholders.

The [parent localization architecture](../../doc/architecture.md) defines key ownership, fallback, validation, and the native tray boundary. These files contain bundled data only: no settings persistence, network loading, or locale detection occurs here. A class diagram would imply runtime objects or inheritance that these plain message maps do not have.
