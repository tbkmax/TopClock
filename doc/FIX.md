### FIX 1: Not always on top situation:
- Native recovery implemented on 2026-11-06; original-app acceptance remains open. See [investigation, solutions and risks](report/TOPMOST_RECOVERY.md). True exclusive fullscreen is a separate limitation.
- [x] when some game when fullscreen size clock will not always on top

### FIX 2: each time app start the start position not exactly in correct position
- [x] the position of clock will always a little bit right than where I stop

### FIX 3: have a little space on top which prevent clock to place closer to the topside of screen
- [x] removed top padding from `#app` and `.clock-container` so the clock can be positioned flush with the top edge of the screen
- [x] tightened native window bounds to hug the clock container (removing ~85px invisible vertical buffer)
- [x] replaced OS titlebar drag (`startDragging`) with direct pointer coordinate drag, eliminating Windows caption boundary clamping and bounce-back entirely

### FIX 4: when open program first time press ctrl, all clock invisible background will became white color (only first ctrl for every launch), when release ctrl will back to normal, but if holding ctrl will keep that white background
- [x] fix

### FIX 5: delete live layout in both Add-ons tab and Clock tab since the on-top preview is possible
-[x] fix

### FIX6: in Shortcut tab, hide the shortcut of disabled add-on, only show when the related add-on is turn on
-[x] fix

### FIX8: crash when pressing alt for open palette
- [x] write a local source-location report for Rust panics; native crashes require Windows crash evidence
- [x] investigate and try to fix this crash issues, which start from git (feat(add-on, TODO): add todo list addon)
- [x] go over add-on relate code files, and spot if there is any memory issues or any other potentially can cause issues and list the solution 
- [x] for TODO add-on the background shade will be cut (also for sub menu) fix this
- [x] when TODO add-on is on and in 'Only show while holding Interaction Modifier' mod every time press ctrl will cause reposition for clock (because of some longer text? tested word: 'TopClock Fix8') (after release ctrl will back to original position)

## Performance follow-up (one FIX per commit)

The [crash investigation](report/TOPCLOCK_CRASH_INVESTIGATION.md) found possible CPU, memory, and startup costs, but no proven crash cause. Compare direct release and Store builds under the same workload where possible. Do not label an optimization a Partner Center crash fix without matching failure evidence.

### FIX9: Avoid redundant clock digit rendering

- [x] Keep the 200 ms tick for live add-ons, visibility, and day rollover, but rebuild digit parts only when the displayed second or settings change or a number animation ends. Avoid repeated temporary add-on arrays in the same tick.
- [x] Run frontend tests and `npm run build`.
- [x] Check the clock, animations, Timer/Counter/Progress, settings preview, Ctrl interaction, position restore, and multiple displays in a native build. This FIX is a separate commit from every item below.

### FIX10: Instrument and check WebView memory

- [x] Record per-process WebView role, private bytes and CPU, and make short captures comparable without overlapping first/last windows.
- [x] Run the requested ten-minute direct release capture and document its [results and limits](report/TOPCLOCK_MEMORY_SHORT_RUN.md).
- [x] Leave app behavior unchanged because the short trace does not identify a leak or crash mechanism.

### FIX11: Reduce native completion-poll allocations

- [x] Keep the 30 ms native monitor behavior but avoid routine Timer rollback copies and temporary Progress countdown maps on its main-clock pass.
- [x] Run the Rust test suite. This is an allocation reduction; its CPU benefit has not been measured.
- [x] In a native build, verify Timer and Progress completion, notices, second-display behavior, tray, Ctrl interactions, click-through, settings persistence, and position restore before committing this FIX.

### FIX12: Review hidden WebView startup cost

- [ ] Measure startup time and memory for the hidden Settings, menu, tutorial, Todo editor, and palette WebViews. Present design options and get a user decision before deferring creation or changing their lifecycle; first-open behavior, tray actions, and position restore must be verified. Keep this as a separate commit.

### FIX13: Correct confirmed WebView memory growth, if observed

- [ ] If a delayed or Store-specific issue remains a priority, capture matched direct and Store workloads for at least an hour each, including one/two-display and add-on scenarios. This requires a separate commit only if a measured cause leads to an app change; ask for a design decision first for window-lifecycle or animation-cadence changes. Do not infer a leak or crash fix from FIX10's ten-minute trace.

### FIX14: Review native input polling architecture, if needed

- [ ] Measure the remaining 30 ms per-clock input cost under one and multiple displays with menu, palette, Todo panel, and notifications active. If it is material, present cadence and ownership designs with pros, cons, and risks for a user decision before changing them. Preserve click-through and modifier response; keep this architecture change separate from FIX11.
