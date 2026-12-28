# Built-in definitions changelog

## 2026-12-28

- Registered Todo's separate Archive retention card without changing its visual instance options or on-clock task rendering. Existing saved Todo add-on settings remain compatible.

- Added a default-off finished-countdown auto-hide option under Timer's existing visibility switch. The row hides 30 seconds after the deadline, while Pause and a Snooze or Stop hold remain visible; old finished sessions without a timestamp retain their visible state.

## 2026-12-27

- Daily time Controls gained optional names and localized numbered fallbacks. Added an independent Progress countdown wheel and ring. Timer code was not changed.

- Daily time now renders one clock bar for the first unfinished scheduled range, then the final range. Controls reads that same percentage; saved ranges and countdown sessions are unchanged.
- Progress Controls gained one live percentage from the existing display calculation. It follows the first unfinished scheduled range, then the final range, with 0% for no scheduled range or an unstarted countdown.

## 2026-12-26

- Progress registered its bar controls in Appearance and its shared preset list and warning in a countdown-only Settings card. The definition no longer advertises Details; saved options and native countdown sessions are unchanged.

## 2026-12-25

- Corrected Todo workflow notes that still described a due-week panel filter. The current panel uses project and sort; the hidden horizon remains for native recurrence generation.

## 2026-12-24

- Timer gained an opt-in Show from Start until Reset appearance rule. Its clock row appears after Start and remains through Pause or completion; old Timers keep their previous always-visible behavior. No operator action is required.

## 2026-12-23

- Counter gained a default-off Today only display using its existing formatter, with no balance transaction. Its Chart and balances now share a Controls workbench; the chart resizes after returning from Settings.
- Timer presets and reset warnings moved into a countdown-only Settings card. Actions, saved fields, and menu choices keep their existing paths.
- Todo task deletion uses the Settings-root dialog. Its panel gained a bounded background percentage with a legacy-safe 16% transparency default; task data and notifications are unchanged.

## 2026-12-20 to 2026-12-21

- Todo gained on-top project and sort choices and now shows all active tasks without the former due-week limit. Shared dropdowns and Todo task or dialog spacing were adjusted without changing task storage.

## 2026-12-12 to 2026-12-13

- Timer gained direct validated wheel entry, a live face, and a countdown editor locked until Reset after Start; its saved duration remains seconds.
- Counter registered a separate Behavior card for Away detection. Todo project, tag, search, and transfer controls gained bounded layouts and long-name handling.

## 2026-12-07

- Counter Chart gained native run-history plotting, Auto and full-history 10/50/200-day averages, local-midnight change, current quote, cursor values, right-axis scaling, and a running endpoint. Its average choice stays in WebView localStorage; the older on/off preference remains readable.

## 2026-12-03 to 2026-12-04

- Counter and Todo registered separate management views. Counter's format and Direction glow moved to Appearance, leaving action and saved-field contracts intact.
- Counter format became an explicit per-instance choice: older empty options use `H:MM:SS` even for long durations.

## 2026-11-12 to 2026-11-29

- Counter gained signed display and actions, stopped-state colors, direction glow, and a monotonic receipt anchor for running text. Glow defaults to 50% for older settings and can be set to zero.
- Todo joined the built-in registry with due and dependency cues. The separate panel and bounded text treatment preserve clock behavior. All built-ins gained vector icons.
- Timer gained independent mode and preset menu choices. Region search gained city and country indexing while saving exact IANA zone IDs.

## 2026-11-07 to 2026-11-10

- Created this folder's documentation and moved each built-in's defaults, display formatting, Settings rules, and actions into its own module. Existing saved options, native commands, and session events remained compatible.
