# TopClock spacing guide

This guide applies [Material Design 2 spacing methods](https://m2.material.io/design/layout/spacing-methods.html#spacing) to TopClock's compact Windows surfaces. Material separates **padding** (space inside a component), **dimensions** (the component's size), and **alignment** (where its parts sit). An 8dp layout grid and 4dp steps for small elements keep measurements consistent; they do not decide how much room a group needs. In TopClock CSS, use the corresponding pixel values as design targets and allow text and windows to grow.

## Choose space by relationship

| Relationship | Starting distance | Use in the Todo UI |
| --- | ---: | --- |
| Icon to its label or two pieces of one value | 8px | Project dot and name, project chip and due text |
| Title to supporting metadata | 8px | Task name above project, due date, and status |
| Two controls in one group | 8–12px | Search, sort, and Add controls; action buttons |
| Supporting disclosure below a task summary | 12–16px | Details below task metadata |
| Related control rows | 16px | A wrapped search field above Sort/Add at narrow widths |
| Separate content groups | 24px | Project navigation to Search/Sort/Add; controls to results |
| Major sections or dialogs | 32px | Task list to archive controls; dialog heading to form |

Use 4px for optical adjustments inside small components, not as the default gap between separate controls. If two elements look crowded at a valid grid value, move to the next step instead of adding a few arbitrary pixels.

## Padding and dimensions

- Give a Tasks list row **16–20px vertically** and **20–24px horizontally**. Keep text, metadata, and actions inside that inset. A row's height must grow for long names or translated text.
- Use at least **16px** between the Todo controls and the list surface. A larger **24px** separation makes the results read as a new group.
- Give search, sort, and Add controls a consistent **48px** height when the Settings width permits. Their visible shapes and focus rings must fit inside the available area.
- Give task action buttons a **48px target** with **8px** between targets where practical. Material recommends 48 × 48dp touch targets and 8dp between them. Keep compact desktop icons centered inside those targets.
- Use **24px** dialog padding and at least **16px** between dialog fields. Keep dialogs within the window with internal scrolling when necessary.
- Set component widths from the available window space. Use `minmax(0, 1fr)` and wrapping text rather than fixed widths that clip long names.

## Alignment and keylines

Material's keylines align content at a predictable distance from the container edge. In the Todo Tasks card:

1. Align the project strip, Search/Sort/Add row, list border, and archive actions on one outer left edge.
2. Inside each task row, align the name, metadata, and Details disclosure on one text keyline. Keep completion at the left and move/delete actions on a stable right keyline.
3. Center icons inside their controls, except align the completion circle's glyph with the first title line while keeping its 48px target. Let task text wrap and increase row height; do not squeeze the text column to keep a fixed row height.
4. Align the row action group with the task summary, not the Details disclosure.

## Todo Tasks layout recipe

At the current Settings width, use **24px** between the project strip and the Search/Sort/Add row, and **24px** from those controls to the list. Use **12px** between search, sort, and Add; use **8px** between the + glyph and Project label. In each task row, use **20px vertical** and **24px horizontal** padding, a **16px** column gap, **8px** from title to metadata, and **12px** from the summary to Details. Use **8px** between 48px action targets. The Todo child page owns one scrollbar for the list and surrounding controls.

The floating Todo panel and focused editor may use denser values because their windows are smaller. Their content should still use the same relationship order: small gaps inside a value, medium gaps inside a task or form group, and larger gaps between sections.

In the focused 500×600 Todo editor, give the Task name, Project, and Due date group a **24px** separation from the section list. Use **12px** between Project and Due date, **16px** between fields inside an expanded section, and **24px** between major field groups. Keep each section toggle at least **48px** high and the Save button in a footer outside the scrolling field area. Section summaries describe existing values; explanatory helper sentences do not need space in this form.

## Progress Controls layout recipe (2026-12-27)

The [Material baseline grid](https://m2.material.io/design/layout/spacing-methods.html#baseline-grid) calls for 8dp component rhythm and 4dp alignment for icons and type. Its [layout principles](https://m2.material.io/design/layout/understanding-layout.html#principles) call for predictable regions, consistent keylines, and responsive grouping. TopClock applies those relationships in pixels inside its existing Windows Settings shell:

- Keep the Progress Controls body at up to 880px. Align the mode surface, mode-specific heading, Daily time grid, Add action, and auto-hide row to that body edge instead of stretching each to a different width.
- Use 24px between the mode surface and the next section, 16px within date and heading groups, and 8px between a 20px icon and its label. The mode surface uses 24px horizontal padding and a restrained border to group the switch with its current percentage.
- Keep mode buttons, Add, date inputs, and weekday targets at least 48px high. Center 20px or smaller icons within those targets; the date arrow sits between Start and End without becoming another control.
- In the Daily time editor, give Start and End equal-width fields with 24px separation, then place the 48px trash action at the far right of its own footer. Stack the fields at narrow widths.
- At narrow Settings widths, stack mode buttons and date fields while leaving the percentage beside the switch. Below 500px, place the percentage beneath the switch so mode labels remain readable. Let the Daily time table scroll horizontally rather than shrinking day targets or clipping translated labels.

These values describe the current Progress Controls implementation in [the view](../../src/addons/views/progress.html) and [Settings CSS](../../src/settings/settings-workspace.css). They are not a global replacement for the compact Clock or Todo surfaces.

## Review checklist

- At the narrowest Settings window, no title, chip, translated option, action, or focus ring is cut off.
- Task rows show clear space above and below the title, metadata, and Details control.
- The project strip, Search/Sort/Add row, list, and archive actions have a visible hierarchy of gaps.
- Long names wrap; row height grows; action targets remain reachable.
- Keyboard focus and the open Details content remain readable while the task list scrolls.

Source: [Material Design 2 — Spacing methods](https://m2.material.io/design/layout/spacing-methods.html#spacing), especially Padding, Dimensions, Alignment, Keylines, and Touch targets.
