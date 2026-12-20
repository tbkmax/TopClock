# TopClock spacing guide

This guide applies [Material Design 2 spacing methods](https://m2.material.io/design/layout/spacing-methods.html#spacing) to TopClock's compact Windows surfaces. Material separates **padding** (space inside a component), **dimensions** (the component's size), and **alignment** (where its parts sit). An 8dp layout grid and 4dp steps for small elements keep measurements consistent; they do not decide how much room a group needs. In TopClock CSS, use the corresponding pixel values as design targets and allow text and windows to grow.

## Choose space by relationship

| Relationship | Starting distance | Use in the Todo UI |
| --- | ---: | --- |
| Icon to its label or two pieces of one value | 8px | Project dot and name, project chip and due text |
| Title to supporting metadata | 8px | Task name above project, due date, and status |
| Two controls in one group | 8–12px | Filter and sort controls; action buttons |
| Supporting disclosure below a task summary | 12–16px | Details below task metadata |
| Related control rows | 16px | Search to filters |
| Separate content groups | 24px | Project navigation to search; filters to results |
| Major sections or dialogs | 32px | Task list to archive controls; dialog heading to form |

Use 4px for optical adjustments inside small components, not as the default gap between separate controls. If two elements look crowded at a valid grid value, move to the next step instead of adding a few arbitrary pixels.

## Padding and dimensions

- Give a Tasks list row **16–20px vertically** and **20–24px horizontally**. Keep text, metadata, and actions inside that inset. A row's height must grow for long names or translated text.
- Use at least **16px** between the Todo controls and the list surface. A larger **24px** separation makes the results read as a new group.
- Give search, filter, and Add controls a consistent **48px** height when the Settings width permits. Their visible shapes and focus rings must fit inside the available area.
- Give task action buttons a **48px target** with **8px** between targets where practical. Material recommends 48 × 48dp touch targets and 8dp between them. Keep compact desktop icons centered inside those targets.
- Use **24px** dialog padding and at least **16px** between dialog fields. Keep dialogs within the window with internal scrolling when necessary.
- Set component widths from the available window space. Use `minmax(0, 1fr)` and wrapping text rather than fixed widths that clip long names.

## Alignment and keylines

Material's keylines align content at a predictable distance from the container edge. In the Todo Tasks card:

1. Align the project strip, search field, filter row, list border, and archive actions on one outer left edge.
2. Inside each task row, align the name, metadata, and Details disclosure on one text keyline. Keep completion at the left and move/delete actions on a stable right keyline.
3. Center icons inside their controls. Let task text wrap and increase row height; do not squeeze the text column to keep a fixed row height.
4. Align the row action group with the task summary, not the Details disclosure.

## Todo Tasks layout recipe

At the current Settings width, use **24px** between the project strip and search, **16px** from search to filters, and **24px** from filters to the list. In each row, use a **16px** column gap, **8px** from title to metadata, and **12–16px** from metadata to Details. Use **8px** between action targets. Keep the list's scroll area visually inset from its border and preserve a single list scrollbar.

The floating Todo panel and focused editor may use denser values because their windows are smaller. Their content should still use the same relationship order: small gaps inside a value, medium gaps inside a task or form group, and larger gaps between sections.

## Review checklist

- At the narrowest Settings window, no title, chip, translated option, action, or focus ring is cut off.
- Task rows show clear space above and below the title, metadata, and Details control.
- The project strip, search, filters, list, and archive actions have a visible hierarchy of gaps.
- Long names wrap; row height grows; action targets remain reachable.
- Keyboard focus and the open Details content remain readable while the task list scrolls.

Source: [Material Design 2 — Spacing methods](https://m2.material.io/design/layout/spacing-methods.html#spacing), especially Padding, Dimensions, Alignment, Keylines, and Touch targets.
