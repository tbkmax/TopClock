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

### FIX10: Measure and address WebView memory growth

- [ ] Repeat the saved long-run capture with a direct release build and a Store-installed build, using matching one/two-display and add-on workloads. Record host and descendant WebView2 private bytes, CPU, version, and unexpected exits for at least three hours.
- [ ] Attribute any sustained growth to a page or lifecycle before changing code; implement and verify the measured cause in this separate commit. The old 1.4-hour run's 26 MiB WebView2 increase alone does not establish a leak.

### FIX11: Review native input polling cost

- [ ] Measure the 30 ms per-clock input monitor under one and multiple displays, with menu, palette, Todo panel, and notifications active. Present design options and get a user decision before changing polling cadence or consolidating native input ownership; click-through and modifier response are compatibility requirements. Keep this as a separate commit.

### FIX12: Review hidden WebView startup cost

- [ ] Measure startup time and memory for the hidden Settings, menu, tutorial, Todo editor, and palette WebViews. Present design options and get a user decision before deferring creation or changing their lifecycle; first-open behavior, tray actions, and position restore must be verified. Keep this as a separate commit.
