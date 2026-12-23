# Frontend localization backlog

- [ ] Check Countdown presets, No presets, and both warning labels in all four languages at the minimum Timer Settings width; confirm the compact copy and action buttons remain readable.

- [ ] Check the Clock and Todo background labels and accessible slider names in all four languages at the minimum Settings width, including keyboard focus and value announcements.

- [ ] Check grouped Todo editor headings and schedule, priority, tag, and dependency summaries in all four languages, including long translated labels at 500×600.

- [ ] Check Search tasks, + Project, and Sort labels in all four languages at minimum Settings width, including floating Sort choices.


- [ ] Check the On-top display title and horizon helper in all four languages at narrow Settings widths.

- [ ] Check tag dialog and project labels in all four languages, including duplicate tag names from different projects.

- [ ] Check the localized + Project label, task Add accessible name, and floating Sort options in all four bundled languages.

## Todo UI live acceptance

- [ ] Live-check tag suggestions, tag-management search and controls, project dialogs, and transfer-dialog text in all four languages, including long translated labels.

Live-check Timer wheel labels and click-to-type hints, icon hover titles, accessible action names, mode reset copy, both Details warning switches, and the Controls heading in all four languages at the minimum Settings width.

Live-check the Add-ons inspector's icon-only Expand all and Fold all buttons in all four languages. Confirm each hover title and screen-reader name identifies the selected add-on, including a long translated or custom name; the frontend translation test checks key coverage but not WebView announcement or clipping.

The [frontend backlog](../../doc/backlog.md) tracks checking AFK text after a language change. Check both return-choice prompts, the grace label at one and sixty minutes, the Reset to defaults button, and both detected-return results in each language. Confirm the compact Settings card has no clipped labels.

Live-check notification card and popup text in English, Simplified Chinese, Traditional Chinese, and Japanese, including the larger buttons, Clear all and its confirmation at narrow Settings widths, broad Timer Delete tooltip, and popup at the display corner on a narrow monitor. Translation lookup tests cannot prove WebView clipping or layout.

Check Counter Chart labels, the Off/Auto/10/50/200-day selector, live quote, cursor readout, availability tooltip, conditional loading/error text, and date/number formatting in all four languages at the minimum Settings width, including the accessible name after selecting or renaming a balance. Translation tests verify key completeness but not live WebView layout.

Check the disabled “Choose a key” placeholder and tutorial finish guidance in all four languages, especially at narrow Settings and guide widths.

Check the new Mouse palette off-state hint at narrow Settings widths in English, Simplified Chinese, Traditional Chinese, and Japanese.

Verify General's Replay tutorial labels and the guide's welcome, steps, and buttons in all four languages. The [tutorial live checklist](../../tutorial/doc/backlog.md#live-guide-acceptance) includes narrow-window layout and language switching.

Check the Interaction activation label and three short choices in all four languages at the minimum Shortcuts width, including screen-reader names and keyboard selection. The frontend translation test checks row completeness but cannot prove WebView layout.

Check Counter Display format and Direction glow labels together in the bottom Appearance card in all four languages, including the minimum Settings width.

Check that the Counter + retains its translated accessible name and tooltip, and every Counter × announces the right balance name in all four languages.

Check the Direction glow label and percentage in Counter Appearance in all four languages at narrow Settings widths.

Check that the Counter Controls heading and Count up/down, Stop, and Reset buttons fit at the minimum Settings width in all four languages.

Check Counter table headings, row controls, running states, and both confirmations with long custom names in all four languages. Confirm the table stays inside its card without a horizontal scrollbar when translated actions need more width, numbering changes language while saved custom names do not, and the Todo Tasks card heading fits.

Check the Counter format select and both choices in all four languages at the fixed Settings size. Confirm the selected format remains readable after switching languages and restarting; the [frontend Counter checklist](../../doc/backlog.md#counter-live-windows-acceptance) covers clock text and persistence.

## Todo live acceptance

- Visually check the focused editor, adaptive clock panel and remaining-task link, confirmation text, and fixed Settings window in all four languages; automated key coverage does not establish layout.

The [parent Clock visibility acceptance](../../doc/backlog.md#clock-visibility-live-acceptance) includes live review of the Clock tab's four languages and accessibility names. Check that the section headings and longer control labels fit the wide layout. The [Settings live acceptance](../../settings/doc/backlog.md#wide-preference-pages-live-acceptance) also checks Timer shortcut rows with no instance, an off instance, and an on instance in every language, including that the removed helper sentence does not reappear.

- [ ] Check the longer Counter Reset warning in the live Settings modal for all four languages at the fixed window size, including focus and button visibility. The message data is bundled and frontend tests pass; visual layout remains unverified.

The [parent frontend backlog](../../doc/backlog.md) tracks the remaining interactive language checks in the Windows webviews, including template insertion and long labels. No further folder-specific implementation item is open.
Live-check notification cards, status symbols, add-on badges, settings selectors, and Timer popup text in English, Simplified Chinese, Traditional Chinese, and Japanese. Confirm long labels fit the native popup and the narrow Settings window.

- [ ] **Todo List live acceptance:** Review four-language overflow and accessible labels in the running Windows UI. The frontend build and automated tests cover static contracts, but cannot prove native WebView behavior.

- [ ] Check new Todo selector labels at narrow width in all four languages.

- [ ] Check the revised heading and On-top Display controls in all four languages.

- [ ] Check Description summary and Details label in all four languages.
