# Frontend localization changelog

### 2026-12-03 - Translate Counter balance management

- Added four-language labels for balance selection, naming, Add/Delete, numbered fallback names, and target-specific confirmation copy.

### 2026-12-03 - Translate Counter format choices

- Added labels for the Counter format control and both choices in English, Simplified Chinese, Traditional Chinese, and Japanese. Saved format codes remain language-independent.


### 2026-12-01 - Remove the Timer enablement prompt

- Removed the unused Timer shortcut helper sentence in all four languages. Add-on shortcut description data now describes visibility after adding and availability while enabled; no saved language preference changes.

### 2026-11-29 - Translate preference section headings

- Added Time, Appearance, Visibility, Interaction, and System shortcuts group labels in all four bundled languages for the wider Settings layouts.

### 2026-11-25 - Label new Todo actions

- Added translated undo, delete, archive-close, empty-archive, and remaining-task labels in all four supported languages.

### 2026-11-25 - Add Todo List

- Added bundled Todo and modifier-only labels for all four supported languages, including the focused editor and weekday choices.

### Changed

#### 2026-11-19 - Translate Clock visibility controls

- Added bundled English, Simplified Chinese, Traditional Chinese, and Japanese labels and descriptions for baseline transparency and the hourly and half-hourly display switches.

#### 2026-11-19 - Explain Counter history deletion in Reset confirmation

- The Counter Reset warning now says the saved balance and all Counter history will be cleared in English, Simplified Chinese, Traditional Chinese, and Japanese. No saved language field changes.

#### 2026-11-17 - Key static translations explicitly

- Created this folder and its `doc/` folder, separated message data from localization behavior, and replaced English-text lookup with stable markup keys. Existing saved language values and the four bundled languages remain compatible. No operator action is required.
