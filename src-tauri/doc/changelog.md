# Tauri package changelog

### 2026-12-26 - Give the guide room for readable steps

- Increased the tutorial WebView to 500 × 580 so the separated instructions fit at normal text size. Its first-run and replay behavior, permissions, and saved configuration are unchanged; no user action is required.

### 2026-12-23 - Default sign-in launch on for new profiles

- New Store and direct-build profiles enable Windows sign-in launch on first run after settings save. Existing users retain their prior Windows setting; the MSIX task declaration stays disabled so an upgrade does not introduce a new manifest default. No user action is required, and installed-package verification remains open.

### 2026-12-23 - Allow proportional Settings resizing

- Enabled native edge resizing for Settings while keeping its 1280 × 700 initial size and custom titlebar. Rust maintains the same ratio during drags and small-monitor fitting. No settings migration or user action is required; a live packaged and mixed-DPI check remains open.

### 2026-12-13 - Improve Todo List

- Tauri registers Todo project, tag, dependency, transfer, reorder, recurrence, and notification commands. The focused Todo editor window is taller for the expanded form. `todo.db` migrations are versioned through schema 5 and notification history adds an optional subject.

### 2026-12-12 - Load pages from the window directory

- Configured WebViews now load bundled `windows/*.html` pages, including an explicit main clock URL. Runtime-created clocks, Todo panels, and notification popups use matching paths. No user data migration is required.

### 2026-12-12 - Enable Counter AFK observation

- Enabled local Windows input, power, session, and display APIs. Existing installs receive the default-on preference; no operator action is required.

### 2026-12-07 - Match tutorial and Settings window chrome

- Made the tutorial window undecorated so its bundled page can show the shared Settings-style titlebar. Its size and first-run lifecycle are unchanged.

### 2026-12-07 - Bundle a first-run guide window

- Added the dedicated tutorial page and native window configuration. Existing installations do not receive an automatic prompt; General can replay it. No operator action is required.

### 2026-12-03 - Carry the Counter format choice

- Counter format is stored in existing add-on settings. The packaged clock continues using its measured window resize, with no capability, package schema, or user migration step.


### 2026-11-29 - Keep Settings fixed for users

- Disabled manual resizing of the wider Settings window. The existing native monitor-fit path still reduces its bounds when a display is smaller than the configured size. No persisted setting changed.

### 2026-11-29 - Enlarge Settings workspace

- Settings now starts at 1280 × 700, can be resized to 760 × 600, and is fitted to the current monitor when opened. No saved settings or capability migration is needed.

### 2026-11-28 - Keep Todo in its clear slot

- The native panel uses clock-reported neighboring row bounds to prefer the configured above/below slot, with a side fallback when space is blocked. Its capability and saved clock position are unchanged.

### 2026-11-28 - Add following Todo panel capability

- Added a dedicated Tauri capability without frontend window geometry writes and bundled the panel page. Native code creates panels per enabled display.

### 2026-11-25 - Upgrade Todo occurrence storage

- Existing Todo databases migrate automatically to schema v2 for repeat-safe undo and deletion. No user action is required; earlier builds cannot open the upgraded Todo database.

### 2026-11-25 - Add Todo List

- Bundled a focused Todo editor page and separate Todo SQLite database. Existing clock, menu, palette, Settings, and Counter database configurations remain compatible.

### 2026-11-19 - Carry Clock visibility preferences

- The packaged app accepts three new optional Clock settings fields for baseline transparency and hourly/half-hourly display. No Tauri window or capability definition changed.

### 2026-11-19 - Upgrade Counter schema for history-clearing Reset

- Existing `topclock.db` files migrate from schema v1 to v2 automatically. Reset now deletes all Counter run and event rows while keeping only the zero state and a latest-Reset retry marker.

### 2026-11-19 - Bundle local Counter database support

- The native package now includes bundled SQLite through `rusqlite` and stores Counter balance/history in `topclock.db` next to the settings file. Existing settings import automatically. An older package cannot read the new Counter balance after downgrade.

### 2026-11-17 - Document grouped Rust backend

- The native source now groups configuration, displays, input, windows, platform services, and add-ons under `src/`. Tauri windows and capabilities, saved settings, and frontend command names are unchanged; no user action is required.

### 2026-11-16 - Recover clock click-through during normal use

- The native monitor now restores a visible clock's click-through style when it differs from the released modifier state, without waiting for a new Ctrl interaction. No package or settings migration is needed. Live reproduction of the intermittent trigger remains open; see the [Rust acceptance item](../src/doc/backlog.md#click-through-recovery-acceptance).

### 2026-11-16 - Keep the palette with native interaction code

- The palette window now uses the native monitor in `src/palette.rs`; its Tauri window definition and capability remain the same.

### 2026-11-16 - Keep palette focus in the foreground app

- Configured the palette window as nonfocused and nonfocusable so Tauri can show it without activating a topmost input surface. Its native monitor still enforces click-through and hides it on release.

### 2026-11-16 - Bundle the optional mouse palette

- Added a hidden transparent `palette` window and capability entry for its WebView. Its page is included in the Vite build; existing installs start with the palette off and require no operator migration. Physical and packaged-window checks remain open.
## Latest update

### 2026-11-08 - Configure a separate menu webview

- Added a hidden transparent `menu` window in Tauri configuration; clock windows retain their existing free placement.


## Added

### 2026-10-31 - Store listing icon exports

- Added 300×300 and 71×71 listing images in [icons/](../icons/doc/changelog.md) for manual Partner Center upload. The MSIX package payload is unchanged; the publisher must upload the new images separately.

### 2026-10-29 - Enable Store update commands in the MSIX build

- The native build now includes Microsoft Store APIs so a packaged Settings window can check for a published update and request Store installation. Direct-build release handling is unchanged. No operator action is required until a Store package is published; a Store-signed two-version check remains open.

### 2026-10-29 - Windows language detection for packaged builds

- Enabled the Win32 globalization API so System default can use the current user's Windows UI language in both direct and MSIX builds. Existing settings use System default when no language is saved. No operator action is required.

## Changed

### 2026-10-29 - GitHub release uses the portable executable

- The tag-triggered [release workflow](../../.github/workflows/release.yml) now skips NSIS bundling and publishes a portable ZIP with its checksum. Local `npm run tauri:build` can still make an NSIS installer. Existing installed copies are unaffected; future GitHub releases require users to extract the portable ZIP.

### 2026-10-29 - Add an MSIX development package path

- Added an unsigned MSIX build that stages the existing Tauri executable and Windows logo assets. The package declares a disabled sign-in task; packaged builds use Windows startup state, while direct builds keep their Run-key behavior. The NSIS release remains current until installed-package acceptance checks pass. No action is required for existing users.
- The executable now explains how to install Evergreen WebView2 if it is missing, before it creates a clock window.

### 2026-10-29 - Keep the native entry point small

- [main.rs](../src/main.rs) now starts the library runtime in [lib.rs](../src/lib.rs), where command registration and startup order remain visible. Native features are grouped into modules under `src/`; no package configuration, capability, or user-data migration is required. No operator action is required.

## Fixed

### 2026-10-27 - Restore startup click-through in release builds

- The main window's native input style is checked again after it is shown, so click-through is available without a first Ctrl interaction. The Win32 style update keeps the layered transparent surface used by the earlier white-background fix. No operator action is required.

### 2026-10-25 - Prevent white background flash on click-through toggle

- Managed native click-through extended styles directly via Win32 `SetWindowLongPtrW` to preserve `WS_EX_LAYERED` while toggling `WS_EX_TRANSPARENT`. This prevents Windows DWM from falling back to an opaque GDI redirection surface when Ctrl is pressed.

### 2026-10-25 - Prevent Aero Snap bounce-back on clock window

- Configured `"maximizable": false` for the `main` window in [tauri.conf.json](../tauri.conf.json) to prevent Windows DWM from triggering Aero Snap and bouncing the borderless window back when dragged near the top or sides of the screen.

## Added

### 2026-10-29 - Runtime clock windows for connected displays

- Added Windows display target identity bindings and runtime clock windows for enabled displays. The configured main and Settings windows remain the startup anchors; secondary clock windows are created as displays connect. No operator action is required.

### 2026-10-27 - Built-in add-on and shortcut runtime

- The native package now persists validated add-on instances and Timer progress, restoring a running session after restart. Enabled action shortcuts use Windows-wide registration while the modifier continues to govern click-through. The package configuration and capability permissions did not need new entries. No operator action is required.

### 2026-10-25 - Lightweight release reminder transition

- Replaced internal updater & process plugins with lightweight GitHub Release reminders, avoiding Defender heuristic dropper alerts.
- Set default development version to `0.0.0` across [tauri.conf.json](../tauri.conf.json) and [Cargo.toml](../Cargo.toml) so any published tag is treated as a valid update during local testing.

### 2026-10-24 - Simplified app identifier to topclock

- Updated [tauri.conf.json](../tauri.conf.json) app identifier from `com.maxtc.topclock` to `topclock`, storing settings under `%APPDATA%\topclock\settings.json`.

### 2026-10-24 - Project rename to TopClock

- Updated [Cargo.toml](../Cargo.toml) package name to `top_clock`.
- Updated [tauri.conf.json](../tauri.conf.json) product name to `TopClock`, app identifier to `com.maxtc.topclock`, and window titles to `TopClock` and `TopClock Settings`.
- Updated [src/main.rs](../src/main.rs) tray tooltip and auto-start registry key identifier to `TopClock`.

### 2026-10-22 - Windows font listing

- Enabled Windows GDI font enumeration for the installed-font dropdown. No operator action is required.

### 2026-10-22 - Clock window sizing permission

- The clock frontend can size its transparent window to a selected font and time layout while the Settings window remains fixed. No operator action is required.

### 2026-10-22 - Recursive folder documentation

- Added this package's documentation and documentation folders for its maintained subfolders.
- No operator action is required.
### 2026-12-11 - Bundle notification popup

- Added the notification page to the Vite build and a narrow capability for its runtime WebViews. The native service stores history separately and generates bundled sounds, so no file-picker or external audio permission is needed.
