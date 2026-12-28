# Clock page backlog

## Clock tick acceptance (2026-12-28)

- [ ] In a native build, check second transitions, number animation expiry, format toggle, settings preview and rollback, Timer/Counter/Progress, Ctrl interaction, position restore, and multiple displays. Compare CPU and WebView memory with an equivalent prior build before claiming a measured performance improvement; see [FIX9](../../../doc/FIX.md#fix9-avoid-redundant-clock-digit-rendering).

## Progress live review (2026-12-27)

- [ ] Check the single Progress bar at several font, add-on size, and thickness settings, including mixed DPI, Ctrl click-through, and window position restore; confirm no range name is drawn.

Use `npm run tauri:dev` with a disposable profile, then repeat window and input checks in a packaged build where available. Frontend tests and Vite cannot prove native WebView timing or physical input.

- [ ] **Progress daily ranges:** With two scheduled periods on the same day, confirm one bar before, during, between, and after them; compare the Settings percentage, completion pulse, auto-hide, midnight reset, clock resize, click-through, and position restore.

- [ ] **Counter Today only:** Compare the on-top value with Chart Today through up/down, Stop, Reset, balance selection, restart, and a run crossing local midnight. Force failed history reads: expect a dash, retries after 2/5/15 seconds only, no fifth retry, recovery after a transient failure, and cancellation when the switch turns off or the target changes. Check multiple displays, tray, Ctrl, and position restore.
- [ ] **Clock background:** Toggle with empty and populated above/below stacks at 0/16/100% transparency. Check paint bounds, proximity fade, click-through, digit anchor, drag, persistence, and position restore on normal and mixed-DPI displays.
- [ ] **Clock interaction:** Check Ctrl/Alt/Shift activation, digit drag versus add-on clicks, menu dismissal, settings preview/rollback, tray actions, and saved position after restart on one and multiple displays.

The [frontend backlog](../../doc/backlog.md) owns broader cross-window acceptance.
