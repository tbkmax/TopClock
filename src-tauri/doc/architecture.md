# Tauri package architecture

The package loads eight bundled [window pages](../../windows/README.md) from `windows/*.html`. [tauri.conf.json](../tauri.conf.json) declares the configured page paths, including an explicit main clock URL; Rust window builders use the same directory for additional clocks, following Todo panels, and notification popups. Window labels and capabilities are unchanged.

Windows API features in [Cargo.toml](../Cargo.toml) support the local Counter AFK observer. No network permission or external service is added.

The tutorial window now uses `decorations: false` so its bundled page renders the same titlebar style as Settings. [tutorial.json](../capabilities/tutorial.json) grants only its additional drag and minimize window operations; native tutorial commands still own first-run, replay, and completion.

[tauri.conf.json](../tauri.conf.json) declares a movable, always-on-top 500 × 580 tutorial WebView, bundled from [tutorial.html](../../windows/tutorial.html). Its larger fixed size fits the guide's action rows in the four bundled languages at normal text size. It is shown on a fresh configuration or from General; the [native tutorial module](../src/tutorial/doc/architecture.md) owns its visibility and first-run flag. The package needs no new dependency or filesystem capability.

The Counter format option is saved with its add-on instance in `settings.json` and validated by [native add-ons](../src/addons/doc/architecture.md). Existing clock window measurement handles extra digits in either format. No package window or capability change is needed.

[tauri.conf.json](../tauri.conf.json) starts Settings at 1280 × 700 with a custom undecorated titlebar and native edge resizing. The [native sizing path](../src/windows/doc/architecture.md) keeps its 64:35 ratio during dragging and monitor fitting. This changes no WebView capability, saved settings field, or clock window definition.

The narrow [panel capability](../capabilities/addon-panel.json) includes runtime `addon-panel-*` WebViews without clock geometry-write permissions. [addon_panel.rs](../src/windows/addon_panel.rs) creates them hidden for enabled clocks and places them in the configured slot when clear, using a side position when blocked; the add-on panel page prepares Todo content before reveal. No new filesystem or network permission is needed.

[tauri.conf.json](../tauri.conf.json) declares a hidden focused `todo-editor` window, while Vite now builds eight pages including the following Todo panel and tutorial. Todo task data is stored in a separate `todo.db` beside `settings.json`; its schema upgrades through v5 on startup and stores projects, graph edges, calendar series, and overdue state. The existing `topclock.db` Counter schema is untouched. The bundled `chrono` dependency handles local calendar recurrence.

The package keeps its existing clock, menu, Settings, and palette windows. New shared visibility preferences are saved by [native configuration](../src/config/doc/architecture.md) and applied only to the [frontend clock content](../../src/doc/architecture.md); no window configuration or capability changes are needed.

The Counter schema now supports a v1-to-v2 migration for destructive Reset. The database retains its singleton state row and latest Reset ID, while Reset deletes all Counter event and run rows. This schema upgrade is handled locally in [counter_db.rs](../src/addons/counter_db.rs).

The [Cargo manifest](../Cargo.toml) bundles SQLite through `rusqlite` for a local `topclock.db` beside `settings.json`. [counter_db.rs](../src/addons/counter_db.rs) owns its schema and first-run import; [config/store.rs](../src/config/store.rs) still owns JSON settings, Timer/Progress sessions, and display positions. The database has no network or shared-file role. Older binaries cannot read Counter state after it moves into SQLite.

The [Cargo manifest](../Cargo.toml) enables Win32 globalization calls for the app's System default language. [locale.rs](../src/platform/locale.rs) reads the current user's preferred Windows UI language for direct and MSIX processes; no extra webview permission or network service is involved. See the [native language flow](../src/doc/workflow_diagram.md).

The executable checks for the Evergreen WebView2 Runtime with [webview_runtime.rs](../src/platform/webview_runtime.rs) before creating native webviews. A missing runtime produces a native install message. The MSIX payload does not bundle WebView2. [Cargo.toml](../Cargo.toml) enables Windows Store and desktop window-owner APIs for the packaged update commands in [store_updates.rs](../src/platform/store_updates.rs). These commands use the Settings window as the owner of the Store permission dialog; direct builds keep their GitHub browser reminder.

This folder defines the native Windows application. Read the [README](../../README.md) for product behavior and [Rust architecture](../src/doc/architecture.md) for implementation details.

| File or folder | Responsibility |
| --- | --- |
| [Cargo.toml](../Cargo.toml), [build.rs](../build.rs) | Rust package, Windows display and GDI bindings, and Tauri build setup |
| [tauri.conf.json](../tauri.conf.json) | Main clock, menu, mouse palette, and Settings window definitions, frontend paths and NSIS bundle |
| [src/](../src/) | Thin binary entry point and grouped configuration, displays, input, windows, platform services, and add-ons; see the [Rust module map](../src/doc/architecture.md) |
| [capabilities/](../capabilities/) | Frontend permissions for Settings, clocks, menu, and palette windows |
| [icons/](../icons/) | Windows application icon, MSIX package logos, and Store listing icon exports |

The configured hidden `palette` WebView is transparent, nonfocused, and nonfocusable; it is shown over the current monitor only while its separate General switch and Shortcuts key are active. [palette.rs](../src/input/palette.rs) also maintains click-through and nonactivating native styles and hides it on key release, while [the frontend palette](../../src/palette/doc/architecture.md) renders current menu actions. The palette is not an add-on instance. Its HTML page is bundled by [Vite](../../vite.config.js) alongside the existing pages.

The `main` window is a transparent always-on-top clock; additional `clock-*` windows are created for enabled displays. The hidden transparent `menu` webview is shown beside a clock anchor and fitted inside the nearest display without moving the clock. `settings` is hidden until opened. Every clock webview runs the same frontend and shared settings, but each has its own position and visibility. [main.rs](../src/main.rs) delegates to [lib.rs](../src/lib.rs), which registers commands and initializes the main, menu, palette, and Settings webviews after managed settings state is ready. [display module](../src/displays/mod.rs) creates secondary clocks as monitors appear. [config store](../src/config/store.rs) reads and writes `settings.json` in Tauri's app config directory, including per-display preferences, validated add-ons and one running Timer session. The physical location of that directory in an installed MSIX still needs verification. Enabled shortcuts are registered once for the application. The modifier controls click-through and dragging on each clock. Direct builds use the current user's Windows Run key for sign-in launch; the MSIX manifest declares a disabled startup task controlled through the Windows StartupTask API. On the first successful settings save for a new profile, [startup.rs](../src/platform/startup.rs) enables the task or Run value; profiles with current or legacy settings keep their Windows choice. The package builds frontend assets from [the Vite project](../../vite.config.js). [Build-Msix.ps1](../../scripts/Build-Msix.ps1) makes an unsigned Store-identity MSIX from the no-bundle executable and [Store icons](../icons/doc/architecture.md). The tag-triggered [GitHub release workflow](../../.github/workflows/release.yml) builds only the portable ZIP; an NSIS installer remains available through a local Tauri build. Generated `target/` and `gen/` are outside maintained source documentation.
Vite builds [notification.html](../../windows/notification.html) as an eighth page. Rust creates its small always-on-top popup WebViews on demand for visible clock displays, using the narrow [notification capability](../capabilities/notification.json). The notification database lives beside `settings.json` and the existing add-on databases. No external audio files are loaded; native code generates three short bundled sound choices.

## Todo List improvements (2026-12-13)

Tauri registers Todo project, tag, dependency, transfer, reorder, recurrence, and notification commands. The focused Todo editor window is taller for the expanded form. `todo.db` migrations are versioned through schema 5 and notification history adds an optional subject.
