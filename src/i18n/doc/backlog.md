# Frontend localization backlog

Check Counter balance controls and both confirmations with long custom names in all four languages. Confirm numbering changes language while saved custom names do not.

Check the Counter format select and both choices in all four languages at the fixed Settings size. Confirm the selected format remains readable after switching languages and restarting; the [frontend Counter checklist](../../doc/backlog.md#counter-live-windows-acceptance) covers clock text and persistence.

## Todo live acceptance

- Visually check the focused editor, adaptive clock panel and remaining-task link, confirmation text, and fixed Settings window in all four languages; automated key coverage does not establish layout.

The [parent Clock visibility acceptance](../../doc/backlog.md#clock-visibility-live-acceptance) includes live review of the Clock tab's four languages and accessibility names. Check that the section headings and longer control labels fit the wide layout. The [Settings live acceptance](../../settings/doc/backlog.md#wide-preference-pages-live-acceptance) also checks Timer shortcut rows with no instance, an off instance, and an on instance in every language, including that the removed helper sentence does not reappear.

- [ ] Check the longer Counter Reset warning in the live Settings modal for all four languages at the fixed window size, including focus and button visibility. The message data is bundled and frontend tests pass; visual layout remains unverified.

The [parent frontend backlog](../../doc/backlog.md) tracks the remaining interactive language checks in the Windows webviews, including template insertion and long labels. No further folder-specific implementation item is open.
