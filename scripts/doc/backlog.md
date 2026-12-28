# Scripts backlog

Add-on HTML composition and its remaining live checks are tracked in the [view backlog](../../src/addons/views/doc/backlog.md). This folder's unfinished work concerns Windows diagnostics and release tooling below.

The code line ranking CLI and guide action localization gate are complete; no follow-up work is currently identified for them.

## Store candidate memory soak

- A ten-minute direct release capture with the extended sampler completed on 2026-12-28; it found no matching failure event and cannot establish a delayed leak. See the [short-run report](../../doc/report/TOPCLOCK_MEMORY_SHORT_RUN.md). A matched Store capture and longer observation remain open if memory growth is pursued.
- **Problem and outcome** — The tools enable local memory, CPU, and process-role measurement. Partner Center now groups some hits as double-free or fail-fast while most remain uncategorized; no source location is established.
- **Scope and acceptance** — Capture hour-long baseline/candidate traces across one/two displays, hidden/open Settings, add-ons and sleep/resume. Collect failure XML after any unexpected exit. Use a Store-delivered candidate to check package-specific conditions.
- **Dependencies and risks** — Requires the affected runtime/environment or a reproducible failure. Long-term Store reliability requires prolonged package testing.
- **Verification** — The [long-run report](../Test-TopClockLongRun.ps1) automates the capture and summarizes host and WebView trends after warmup. Run the eight-hour test with the patched build; compare sustained growth and failure details against a baseline under the same workload. Production attribution still needs those results or a matching diagnostic from an affected PC.
- **Priority** — High for release confidence.

Use this file for verified unfinished work in [the Windows wrapper](../tauri-windows.cmd), [MSIX build](../Build-Msix.ps1), and [portable cleanup scripts](../Uninstall-TopClock.cmd). Follow [the backlog template](../../templates/doc/backlog.md) for scope, acceptance criteria, risks, verification and priority.

## Store-delivered installation validation

- **Title:** Validate Store-signed installation and upgrades.
- **Problem or opportunity:** [Build-Msix.ps1](../Build-Msix.ps1) creates an unsigned package for Partner Center; a loose-registered development package does not prove Store installation or upgrade behavior.
- **Desired outcome:** A Store-delivered candidate installs and upgrades while preserving settings and desktop positions.
- **Scope:** The MSIX package and the [release plan](../../doc/feature/MSIX_STORE_PLAN.md).
- **Acceptance criteria:** The Store identity and publisher match Partner Center; installation and upgrade of two increasing versions succeed; packaged sign-in and settings paths work after upgrade.
- **Dependencies and risks:** Requires Store delivery and signing. The user declined self-signed certificate testing. Keep unsigned artifacts free of private keys.
- **Verification:** Install a Store-delivered candidate on a clean Windows test profile, then run the package acceptance checks in the release plan.
- **Priority:** High for a Store release, but it does not block inspecting or submitting the unsigned package.
