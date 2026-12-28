# Add-on Appearance design guide

All add-ons use the Appearance card in [addons.html](../../windows/settings/addons.html). Its shared controls and registered add-on controls form one full-width row list styled by [settings-workspace.css](../../src/settings/settings-workspace.css). The [Counter](../../src/addons/views/counter-appearance.html), [Timer](../../src/addons/views/timer-appearance.html), and [Progress](../../src/addons/views/progress-appearance.html) fragments show how to add a type-specific row.

## Row contract

- Put each control in a direct child with `class="setting-row addon-appearance-row"` inside `.addon-inspector-common`. Use a `.control-title` on the left and the switch, select, or slider on the right. Keep the card heading and disclosure in the shared parent.
- Rows span the card width, have at least 64px height, use 12px vertical padding and 16px between label and control, and have a divider except after the final row. Allow long translated labels to wrap. Keep the control reachable at the minimum Settings width.
- Use the shared `switch`, `select-control`, and `range-control` styles and give each interactive control a translated accessible name. Preserve its existing save handler and serialized field. Do not add a nested fixed-width form or a grid-spanning slider inside an Appearance row.
- Add a type-specific row through its registered Appearance fragment. Keep the default row CSS shared across add-ons; explain any necessary exception here before adding a selector.

When an Appearance control changes, append a dated expansion note with the control's purpose, row position, layout at narrow widths, and any intentional exception. Update the owning folder's documentation and check the assembled Settings page. For visual changes, compare the minimum and default Windows Settings widths and all four languages.

## Expansion notes

### 2026-12-28 — Timer finished auto-hide

Timer places Hide 30 seconds after finish directly below Show only after Start, after the shared Modifier only and Text size rows. The second switch appears only when the first is on and is off by default. Both labels can wrap at narrow Settings widths while their switches remain right aligned; no row layout exception is needed.

### 2026-12-26 — Progress bar presentation

Progress adds Bar length, Bar thickness, and Show percentage after the shared Modifier only and Text size rows. The two sliders and switch use the existing option setters and shared row spacing. At narrow Settings widths, labels can wrap while controls remain right aligned. No row layout exception is needed; the percentage switch is the final row.

### 2026-12-24 — Timer display visibility

Timer added its first visibility switch after the shared Modifier only and Text size rows. The control was renamed Show only after Start on 2026-12-28 when the conditional finish switch was added. Its label wraps at narrow Settings widths while the switch remains on the right. The row uses the shared spacing and divider rules without an exception; the switch is off for new and older Timers.

### 2026-12-23 — Shared Appearance rows

Modifier only and Text size lead every add-on Appearance card, followed by registered type-specific rows. The shared Text size slider now sits to the right of its label; Counter adds Display format, the on-top today switch, and Direction glow below it. Labels wrap on narrow windows while controls stay at the right edge. The final row has no divider.
