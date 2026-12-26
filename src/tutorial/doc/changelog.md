# Tutorial frontend changelog

### 2026-12-26 - Make guide steps easier to scan

- Replaced dense step paragraphs with numbered action rows, matching control hints, keycaps, gesture icons, and shorter copy in all four languages. The larger 500 × 580 guide fits the bundled steps at normal text size and keeps navigation visible. Back and Continue are labeled arrows; an unset palette key now shows None instead of an incorrect Alt hint. Step completion and saved settings are unchanged; no user action is required.

### 2026-12-26 - Use the per-language catalog

- Guide copy now lives with the UI text in each language's catalog and uses the same translator. The page title, language choice, and shared titlebar name follow those keys too. A build check requires named control references in every language; step order and saved tutorial state are unchanged.

### 2026-12-26 - Align guide with Add-ons pages and UI labels

- Updated all four languages to describe the centered Add-ons overview, the detail page opened after adding an item, and using the Add-ons tab to return before adding Timer or moving items. Pairing and splitting now refer to their current overview controls.
- Named UI controls in guide text now resolve from the shared translations, so their labels match Settings in every language. Added a focused localization check; step completion and saved settings behavior are unchanged.

### 2026-12-07 - End the palette tour after use

- Removed the turn-off and re-enable exercises. The guide now ends after using Mouse palette and mentions in all four languages that General can turn it off anytime. An off-state reminder remains if the palette is disabled.

### 2026-12-07 - Match Settings titlebar and explain palette off state

- Replaced the native guide caption with the shared Settings titlebar and localized guide controls. The finish view calls out when Mouse palette is off.

### Added

#### 2026-12-07 - Add the tutorial folder and live guide

- Added a localized first-run guide with real clock, menu, Settings, add-on, shortcut, and palette exercises. Each step can be skipped, and General can replay the guide. The feature's step checks, copy, UI, action reporter, tests, and folder documentation stay together. No operator action is required.
