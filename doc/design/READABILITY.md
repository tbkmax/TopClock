# Dark UI readability proposal

This direction is illustrated in [the Todo readability prototype](../../design-prototypes/todo-readability/index.html). The Todo Tasks list inside Settings now uses these text and surface colors. The on-top panel and other Settings pages retain their existing palettes pending separate review.

[Material's dark theme guidance](https://m2.material.io/design/color/dark-theme.html/) uses lower-emphasis light text on dark surfaces, including 87% white for primary text, and reserves bright accent color for small areas. [Fluent 2 typography](https://fluent2.microsoft.design/typography) recommends a clear hierarchy of neutral text tones. [WCAG 2.2 contrast guidance](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum) requires at least 4.5:1 for ordinary text and 3:1 for large text. Contrast is a floor, not a reason to use pure white everywhere.

## Proposed tokens for dark Todo surfaces

| Role | Proposed value | Use |
| --- | --- | --- |
| Main text | `#d9dcdf` | Task names and control labels |
| Supporting text | `#adb3bb` | Dates, project labels, and details |
| List surface | `#171a1f` | Todo Tasks list inside Settings |
| Hairline | `#30343a` | Section and row separators |
| Project dot fallback | `#96999e` | Tasks without a project |

Keep the existing yellow accent for focus and primary actions. Avoid opacity on an entire completed row because that dims all text and controls together; adjust its text tones specifically. Check the Settings task list in the native WebView at the smallest supported text size. A future on-top panel palette would need contrast checks over bright desktop content and may require a more opaque backdrop.
