# Frontend localization backlog

## Timer visibility labels (2026-12-28)

- [ ] Check the two Timer Appearance names in all four native Settings languages at minimum width, including the conditional row and keyboard focus.

## Progress live review (2026-12-27)

- [ ] Review translated Progress names and countdown controls in native WebViews at narrow and default widths.

Check English, Simplified Chinese, Traditional Chinese, and Japanese in native WebViews at minimum Settings and popup widths. Translation-key tests confirm coverage but cannot prove fit, focus, or screen-reader names.

The per-language catalog and build-time contract check are complete. During live review, compare the guide's action rows and hints with the actual Settings tabs and named buttons in all four languages at the 500 × 580 guide size; report wording or fit problems separately from key coverage.

- [ ] **Counter:** Check Today only, Display format and both choices, Direction glow, Controls actions, Chart average/quote/cursor/loading text, balance table, named confirmations, and Reset warning. Reopen Settings after language and format changes; long custom names must remain accessible without table overflow.
- [ ] **Timer, Progress, and add-on navigation:** Check wheel and click-to-type hints, icon names, mode reset copy, both Countdown presets cards and their warnings, Progress's three mode buttons, Date range heading, Controls percentage accessible name, bar Appearance labels, Expand/Fold all names, and labels for selected add-ons and paired members. Verify narrow-width focus and hover titles.
- [ ] **Todo:** Check editor headings and summaries, project/search/sort/tag/transfer dialogs, + Project and Add names, on-top controls, task details, recurrence, long translated titles, and panel remainder text. Use active and archived tasks, including duplicate tag names from different projects.
- [ ] **Notifications and Away detection:** Check both Counter return-choice prompts, 1/60-minute grace labels, Reset to defaults, result messages, inbox actions, Clear all confirmation, Timer Delete scope, and popup text at display corners.
- [ ] **Global controls:** Check Clock and Todo background slider names and values, Clock visibility, shortcut activation choices, palette empty-key and off-state hints, tutorial Replay and guide buttons, and System language after restart. See the [Settings checklist](../../settings/doc/backlog.md#wide-preference-pages-live-acceptance) and [tutorial checklist](../../tutorial/doc/backlog.md#live-guide-acceptance).
