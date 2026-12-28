# Hidden WebView startup decision (2026-12-28)

## Current behavior and local measurement

The [Tauri configuration](../../src-tauri/tauri.conf.json) lists six `create: false` windows: `main`, `menu`, `settings`, `tutorial`, `todo-editor`, and `palette`. [Startup](../../src-tauri/src/lib.rs) explicitly builds all six after it installs managed settings state, although five begin hidden. Other clocks and Todo or notification panels can be created at runtime. Building a hidden WebView still starts its frontend page; `visible: false` alone does not defer that work.

A twenty-second capture of the current direct release executable began about eight seconds after process launch. All 16 samples found 12 descendant WebView2 processes, including seven renderer processes. The first sample measured 538.6 MiB of total private memory; the last measured 445.2 MiB, including 433.0 MiB in WebView2 descendants. The initial 93 MiB decline shows why a single startup sample is misleading. The capture missed the earliest launch and did not measure time to first clock paint. WebView2 can share processes across pages, so seven renderers do not establish the memory cost of each configured window. Raw local samples are under `.tools/fix12-startup-20261228.csv` and are ignored by Git. No Store-installed build was tested.

## First-open dependencies

| Window | Current first-open dependency |
| --- | --- |
| Settings | Tray, menu, shortcut, and palette can open it. Startup installs the native aspect-sizing hook on its handle. Showing it fits to the current monitor and reports a tutorial action. |
| Tutorial | A fresh profile must show it at startup. Replay sends `tutorial-restart` after showing it, and other windows send tutorial-action events. |
| Todo editor | Opening sets a pending task request and emits `todo-editor-open`. Its frontend can read the pending request if the first event arrives before its listener. |
| Menu | Clock and palette confirmation paths set a request then emit `clock-menu-open`; input polling observes dismissal. A newly created page would need a way to consume the pending request after it is ready. |
| Palette | The 20 ms monitor takes its WebView handle once at startup and exits if it is absent. First key hold needs prompt show/open/release handling. |

## Options for a separate implementation commit

| Option | Pros | Cons and risks |
| --- | --- | --- |
| **A. Keep eager creation** | Keeps current first-open response and event ordering; no lifecycle migration. | Keeps the startup WebView footprint. A future profiling pass would still be needed to attribute memory to pages. |
| **B. Lazy shared factory for Settings, Todo editor, and replay tutorial; keep menu/palette eager** | Reuses one native creation path and can defer infrequently used pages; keeps pointer-driven menu and palette response on the existing path. A fresh-profile tutorial would still be created immediately. | Medium implementation and maintenance risk: first open may pause, Settings must install its sizing hook after creation, and tutorial/editor requests must survive page readiness. The memory saving is not yet quantified. |
| **C. Lazy factory for all five auxiliary windows** | Largest possible reduction in initial page work and renderer demand. | High input and lifecycle risk: menu/palette open requests need readiness handshakes, palette monitor ownership changes, and short key holds could be missed. More state and error paths must be maintained. |

**Decision (2026-12-28): Option A.** The owner prioritized immediate first-open response and avoiding lifecycle complexity over an unmeasured startup saving. The existing eager creation remains in place; no application lifecycle code change follows from FIX12. If a later, controlled capture establishes material startup pressure, reconsider the options with a measured target and the same first-open checks.
