# TODO 5, Add-on 4: Progress bar plan

Status: implemented on 2026-10-30; focused frontend tests, Vite build, Rust tests, and Tauri development startup pass. Interactive Windows layout and persistence checks remain. The existing [add-on system plan](ADDON_SYSTEM_PLAN.md) describes the shared instance layout and persistence boundary.

## Current Settings layout (2026-12-27)

Progress uses Controls and Settings tabs. Controls groups three icon-led mode buttons and one live percentage in a bounded surface, followed by an aligned date, daily-range, or countdown editor and any countdown actions. The date fields have a directional arrow; Daily time aligns its Add action, weekday grid, and auto-hide row. Its editor saves valid time changes on commit, keeps invalid pairs as unsaved drafts until corrected or dismissed, and has a right-aligned trash action. The Daily time value and single clock bar follow the first unfinished range scheduled today, then the final range; a day with no scheduled range and an unstarted countdown show 0%. Settings shows a countdown-only Countdown presets card and an Appearance card for bar length, thickness, and the separate on-clock percentage option. The former add-on Details dialog has been removed. See the [Settings architecture](../../src/settings/doc/architecture.md) and [view architecture](../../src/addons/views/doc/architecture.md) for current ownership; the dated follow-ups below record earlier implementation stages.

## Requested behavior

- Add repeatable progress bars to the Add-ons dashboard and the clock's ordered above/below stacks. A user can keep a date bar and a daily time bar together.
- Date progress uses a selected start date (defaulting to the day the instance is created) and end date. It changes phase color as it advances and has a finished state.
- Daily time progress uses one or more start/end ranges, returns to zero each day, stays finished after the final range, and can hide about one minute after the final finish. It plays a completion animation.
- The Settings preview and desktop clock should show the same value and style. The visual treatment should follow [DESIGN.md](../DESIGN.md) and existing Alpine patterns.

## Decisions applied

| Decision | Selected behavior | Tradeoff |
| --- | --- | --- |
| Multiple time ranges | One bar tracks the first unfinished range scheduled today, then the final range after all finish. | The clock stays the same height when more ranges are added. |
| Saved add-on type | One repeatable `progress` kind with date, daily-time, and countdown modes. Mode-specific values are retained when switching modes. | Rust validates all option sets on every save. |
| Countdown session | Each Progress countdown has an independent persisted session; the existing numeric Timer remains separate. | Adds a session map and native actions. |
| Countdown fill | Empty to full as elapsed time increases. | The bar shows elapsed progress rather than remaining time. |
| Phase colors | Fixed muted gray, yellow, rose, and green phases, with a brief finish pulse when the final daily range completes. | Colors are not individually configurable. |

The implementation uses local calendar dates and local wall-clock times. The end date must follow the start date; each daily range must end on the same day, be ordered, and not overlap. A progress instance can hold 1–8 ranges. The overall add-on limit remains 16. Cross-midnight ranges would need a separate definition for which day owns completion and auto-hide.

## 2026-10-30 appearance follow-up

Progress bars now show no visible date or time captions on the clock; range and date labels remain available to screen readers. A per-instance percentage switch starts off. The length slider spans 50–150% of the previous responsive bar width and defaults to 85%, making bars a little shorter. The thickness slider spans 50–200% of the previous responsive height and defaults to 100%. [progress-display.js](../../src/addons/builtins/progress-display.js) calculates both dimensions from the rendered clock font size. [addons.rs](../../src-tauri/src/addons/mod.rs) accepts the new fields as optional so existing Progress settings still load with these defaults. The live Windows layout check remains open.

The follow-up passed `npm run test:frontend` (15 tests), `npm run build`, and `cargo test --manifest-path src-tauri/Cargo.toml` (17 tests). Visual Tauri window checks remain open.

## 2026-10-30 countdown follow-up

Progress now offers countdown mode with a per-instance duration and saved Start/Pause/Reset session. A countdown has one caption-free bar, fills from empty to full, and briefly pulses when complete. Settings controls each countdown separately; modifier-click on its desktop bar toggles it. The numeric Timer remains available with its original number display and controls. [config model](../../src-tauri/src/config/model.rs) saves a session map keyed by Progress ID, [Timer runtime](../../src-tauri/src/addons/runtime.rs) handles actions and completion, and [config store](../../src-tauri/src/config/store.rs) recovers old settings with no session map. Minutes can change before the first Start and after finish or Reset. Once started, they stay locked through Pause and restart. Removing an instance or leaving countdown mode removes its session. The live Windows interaction check remains open.

The countdown follow-up passed `npm run test:frontend` (17 tests), `npm run build`, and `cargo test --manifest-path src-tauri/Cargo.toml` (19 tests). These checks cover independent fill, completion pulse, duration reset, native validation, and session serialization. Native window interaction has not been inspected yet.

The first-Start lock correction passed the frontend suite (17 tests), production build, and Rust suite (20 tests). A saved `has_started` flag keeps Minutes locked through Pause and restart, including an immediate pause at zero elapsed milliseconds. Finish or Reset unlocks editing. Older saved sessions with running or elapsed time recover the lock on load.

## Implementation and verification

1. [addons.js](../../src/addons/model.js) creates independent Progress instances and [settings-addons.js](../../src/addons/instance-editor.js) edits their modes, dates, ranges, and auto-hide option. Invalid edits are rejected before saving.
2. [addons.rs](../../src-tauri/src/addons/mod.rs) validates the options within the existing `ClockSettings.addons` shape. Countdown Progress instances have independent native sessions and commands; [config store](../../src-tauri/src/config/store.rs) recovers unrelated settings when add-on or session data is invalid.
3. [progress-display.js](../../src/addons/builtins/progress-display.js) calculates local date and the selected daily range percentage, phases, a 1.5-second final finish pulse window, and optional hide one minute after the final range. [index.html](../../windows/index.html) renders the selected row using shared [progress.css](../../src/addons/builtins/progress.css), while Settings reads that row's percentage. Reduced-motion preference removes the animation.
4. [i18n.js](../../src/i18n/index.js) supplies labels in the four supported languages. [frontend.test.js](../../src/frontend.test.js) covers boundaries, gaps, midnight reset, hide, and instance independence; Rust tests cover validation and existing add-on kinds.
5. `npm run test:frontend` passed (14 tests), `npm run build` passed, and `cargo test --manifest-path src-tauri/Cargo.toml` passed (16 tests) on 2026-10-30. `npm run tauri:dev` compiled and launched the desktop process, then was stopped. Build and Rust tests required the installed toolchain environment. The browser-only preview cannot initialize Tauri APIs and native window inspection was unavailable, so clock, Settings, tray, modifier, persistence, and position behavior still need a live Windows check.

The separate TODO 5 items for a TODO-list add-on and per-add-on modifier-only visibility are outside Add-on 4.
