# TopClock memory follow-up (2026-12-28)

## Ten-minute direct release capture

At the owner's request, the [FIX10](../FIX.md#fix10-instrument-and-check-webview-memory) direct-build run was stopped after 10.1 minutes instead of the initially planned three hours. The existing `src-tauri/target/release/top_clock.exe` was measured with the current user settings, 21 samples roughly 30 seconds apart, and 12 descendant WebView2 processes throughout. Its SHA-256 was `5227A6FA64242D7D1551D867C09369D73398A9C55BE0889CAA80C81B5513F836`; the exact source commit of this previously built executable is not established. The raw capture and CSV are local, ignored diagnostic files under `.tools/long-run/20261227-203839-b55329cf/`. No matching Windows failure event was collected.

The report uses a two-minute warmup, then compares first and last quarters of the remaining trace. MiB values are medians, not individual endpoint readings.

| Process group | First | Last | Change |
| --- | ---: | ---: | ---: |
| Host | 13.94 | 14.78 | +0.84 |
| All WebView2 descendants | 407.11 | 410.78 | +3.67 |
| Total | 421.04 | 425.52 | +4.48 |

Most of the WebView change was in the GPU process (+3.33 MiB). Renderer processes together changed +0.46 MiB; browser and utility totals were nearly flat. Across 606 seconds, all 12 matched WebView processes consumed 77 CPU seconds (12.7% of one core on average), including 50 GPU and 27 renderer CPU seconds. The host consumed 14.59 CPU seconds (2.4% of one core). These figures include the current workload and cannot isolate a page or distinguish routine cache growth from a leak.

The older, incomplete 1.4-hour capture under `.tools/long-run/20261106-181430-3e355541/` showed +26 MiB of WebView2 private memory. Ten-minute medians from its raw CSV stay near 288–289 MiB through minute 30, jump to about 309 MiB around minute 40, and then reach about 314 MiB near minute 80. Its notes contain no matching action, so the step cannot be assigned to a feature or a failure. The old and new captures used different builds and workloads and are not a controlled before/after comparison.

## Conclusion and next evidence

The short run found no crash or clear monotonic renderer growth. It does not rule out a delayed leak, a Store-only problem, or a device-specific failure. No app-code memory fix is justified by this capture. A longer, matched direct/Store run with recorded Settings, display, and add-on actions is needed if the memory increase remains a priority; [FIX13](../FIX.md#fix13-correct-confirmed-webview-memory-growth-if-observed) tracks that conditional follow-up. Per-process role data in the updated sampler can then narrow a sustained increase; identifying a particular WebView page would require additional tracing. Any change to hidden-window lifecycle or animation cadence needs its own design review because it can affect first-open timing, click-through, and visual behavior.
