# Windows platform services

[activity.rs](../activity.rs) is a reusable read-only Windows presence observer. It reads the session's last-input tick and screen saver flag and receives suspend, session lock, and display-off messages through one hidden window. It sends only times and reason codes to Counter, with no input content, app names, or activity log.

This folder contains small OS-facing services that do not own the clock, display, or add-on state. The [Rust application architecture](../../doc/architecture.md) covers their callers and Tauri command registration.

| File | Responsibility |
| --- | --- |
| [webview_runtime.rs](../webview_runtime.rs) | Check Evergreen WebView2 before Tauri creates Webviews |
| [locale.rs](../locale.rs) | Read the Windows user UI language and resolve a supported app language |
| [fonts.rs](../fonts.rs) | Enumerate installed Windows font families |
| [startup.rs](../startup.rs) | Route sign-in launch state to MSIX StartupTask or the current-user Run key |
| [store_updates.rs](../store_updates.rs) | Check and request Microsoft Store package updates for packaged builds |
| [mod.rs](../mod.rs) | Module declarations |

The services preserve the existing direct-build versus packaged-build boundary. `startup::is_packaged` detects package identity; `store_updates` rejects a direct build, while `window_commands` permits the release page only for direct builds. `store_updates` uses the Settings window as the Store dialog owner. Fonts and locale are queried on demand. The WebView2 check runs before config load or window creation. The [Tauri package architecture](../../../doc/architecture.md) describes packaging and capabilities.

`startup::enable_on_first_run` reuses the same Windows state and enable command as the Settings switch. After a genuinely new configuration is saved, it leaves an already-enabled task or Run value alone and enables an absent one. Packaged builds keep a disabled manifest declaration so upgrades do not apply a new manifest default to existing users. Windows user-disabled or policy-disabled states remain authoritative. Existing current or legacy settings files skip this initialization. No sign-in preference is stored in JSON; [config store](../../config/doc/architecture.md) owns first-run classification.

These calls cross into local Windows APIs and the Store package service; they do not create an application-owned network client or credential store. Failures return command errors or, for missing WebView2, display native installation guidance. Packaged behavior still requires the installed-app checks in this folder's [backlog](backlog.md).
