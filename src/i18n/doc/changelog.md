# Frontend localization changelog

## 2026-12-28

- Updated the Timer visibility label and added the finished auto-hide label in all four catalogs, using each label for its switch accessible name.

## 2026-12-27

- Added matched Progress range naming and countdown wheel strings in all four supported languages.

- Added four-language Date range and accessible Current progress percentage names for the redesigned Progress Controls, and removed the two retired helper messages. Existing mode names remain shared with their buttons; saved language settings are unchanged.

## 2026-12-26

- Removed the unused add-on Details and dialog-close labels in all four catalogs after Progress moved to a Countdown presets card. Todo task Details retains its separate label; saved language choices are unchanged.
- Replaced the guide's paragraph messages with shorter action-row messages and gesture captions in every language. Control hints and sentences resolve the same named UI keys; saved language choices are unchanged.
- Split the shared catalog into four per-language files and moved guide copy into the same keyed translation path. Named guide controls, auxiliary page titles, notification and update labels reuse their relevant UI keys. Existing saved language choices need no migration.
- Added the locale folder and its four documentation files. The build and frontend test scripts now reject incomplete catalogs, invalid references, and mismatched named controls. The frontend's Simplified Chinese Quit action now matches the existing native tray name.

## 2026-12-24

- Added four-language text for Timer's default-off Show from Start until Reset switch.

## 2026-12-23

- Added four-language labels for Counter's on-top Today only switch, Clock and Todo background controls, and Timer's concise Countdown presets card. Saved values remain language-independent.

## 2026-12-20 to 2026-12-21

- Localized Todo's grouped editor, project action, search and sort controls, on-top project choice, and empty description summary. Removed labels for retired Due only, week-range, and manual-order controls.

## 2026-12-11 to 2026-12-13

- Added four-language Todo project, tag, global search, transfer, dependency, recurrence, and task-state copy.
- Added Timer wheel, direct-entry, mode reset, and inspector fold labels. Counter Away detection gained idle, grace, return-choice, reset, popup result, and inbox labels.
- Notification inbox and popup actions, including Clear all and Timer snooze deletion scope, gained translated and accessible names. Retired popup and inbox labels were removed.

## 2026-12-03 to 2026-12-07

- Counter balance management, format choices, Direction glow, Chart, averages, local-day change, and cursor controls gained four-language labels. Unused chart gesture and Counter helper copy was removed.
- Added tutorial replay, interaction activation, and Mouse palette state labels. Existing mode codes and saved fields remained language-independent.

## 2026-11-17 to 2026-12-01

- Created this folder and changed static markup from English-text lookup to explicit translation keys. Existing language values and English, Simplified Chinese, Traditional Chinese, and Japanese bundles remained compatible.
- Added Todo, Clock visibility, Counter Reset history warning, Settings category, and Add-ons control labels in those four languages.
