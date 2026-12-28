# Native input polling review (2026-12-28)

## Evidence

The [clock interaction monitor](../../src-tauri/src/input/interaction.rs) polls each visible clock every 30 ms to maintain click-through, modifier activation, menu dismissal, proximity, following panels, popup placement, and completion checks. The [palette monitor](../../src-tauri/src/input/palette.rs) and [hotkey worker](../../src-tauri/src/input/hotkeys.rs) have separate 20 ms loops. FIX11 removed routine Timer rollback copies and temporary Progress maps from the clock monitor without changing any cadence.

The earlier [ten-minute direct-build capture](TOPCLOCK_MEMORY_SHORT_RUN.md) recorded 14.59 CPU seconds in the entire native host over 606 seconds: 2.4% of one core on average. A one-minute quiet capture of a subsequently rebuilt direct release executable (SHA-256 `C1B63C0539952993FE0A00FF1CB71898E77F6240C2E5160AC63D382BD419FAF2`) recorded 2.33% of one core in the entire host and 13.4% in its matched WebView2 children (8.4% GPU, 5.0% renderers). It had 14 samples over 59.7 seconds and 12 descendant WebView2 processes. Raw local samples are ignored by Git under `.tools/fix14-idle-20261228.csv`.

These are different capture durations and workloads, and neither isolates the input thread. The newer sample does **not** prove a CPU improvement from FIX11. The whole-host 2.33% is an upper bound for the 30 ms clock poll's average cost in that idle sample; the true input share is smaller because Tauri and other native workers also run there. It does not bound spikes during menus, multiple displays, notifications, or user input.

## Decision

No native-host cost was demonstrated that justifies an input architecture change for the sampled workload. Increasing poll intervals or consolidating monitor ownership would add timing and lifecycle risk to click-through, short modifier holds, menu dismissal, and panel following. Keep the current architecture. If a reproducible workload shows high host CPU, profile the native threads and compare one/two displays and active UI surfaces before requesting a cadence or ownership decision. The clock CSS includes an optional continuous colon animation and other visual effects, but these aggregate GPU figures cannot attribute cost to any one effect. Changing that visual behavior needs a controlled comparison and design decision. No Partner Center crash cause follows from these CPU samples.
