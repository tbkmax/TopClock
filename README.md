# TopClock

![TopClock Banner](src/assets/images/banner.png)

<p align="center">
  <strong>Always On Top. Zero Interruption.</strong><br>
  A transparent, click-through desktop clock for Windows built with Tauri 2, Rust, and Alpine.js.
</p>

<p align="center">
  <a href="https://apps.microsoft.com/detail/9pmlg46pwjll?hl=en-US&amp;gl=US">
    <img src="https://img.shields.io/badge/Download_on-Microsoft_Store-0078D4?style=for-the-badge&amp;logo=microsoftstore&amp;logoColor=white" alt="Download TopClock from Microsoft Store">
  </a>
</p>

<p align="center">
  <strong>Available now on Microsoft Store.</strong> Install TopClock on Windows and get updates through the Store.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Platform-Windows-0078D4?style=flat-square&logo=windows&logoColor=white" alt="Platform" />
  <img src="https://img.shields.io/badge/Tauri-v2-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Tauri" />
  <img src="https://img.shields.io/badge/Rust-2021-DEA584?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Alpine.js-v3-8BC0D0?style=flat-square&logo=alpinedotjs&logoColor=white" alt="Alpine.js" />
  <img src="https://img.shields.io/badge/Network-100%25_Offline-success?style=flat-square" alt="Offline" />
</p>

---

## Download

**[Get TopClock from Microsoft Store →](https://apps.microsoft.com/detail/9pmlg46pwjll?hl=en-US&gl=US)**

The Microsoft Store is the primary way to install TopClock on Windows. Open the listing, select **Get**, and launch TopClock from the Start menu. Hold <kbd>Ctrl</kbd> to move or interact with the clock; click its tray icon to open Settings.

Prefer a portable copy? Download the ZIP from [GitHub Releases](https://github.com/tbkmax/TopClock/releases). Portable builds use a separate GitHub release reminder and are updated manually.

---

## Overview

**TopClock** is a sleek, ultra-lightweight desktop clock that stays pinned above your windows, full-screen games, videos, and IDEs without ever getting in your way. 

By default, the clock is non-intrusive and transparent to input: mouse clicks pass directly through to whatever window is underneath, and approaching the clock with your cursor smoothly fades it out. When you want to adjust or position it, simply hold <kbd>Ctrl</kbd> to unlock full HUD control.

## Key Features

- 👻 **Ghost Click-Through** — Clicks pass straight through the clock window. Play games, click browser tabs, or code without ever misclicking the widget.
- 🖥️ **Multiple Displays** — Show the clock on every connected display by default, choose visible displays in General, and save a separate Ctrl-drag position for each. Clock styling and add-ons stay shared.
- 💨 **Proximity Fade** — As your cursor approaches the clock, it automatically fades to prevent obscuring important UI or text underneath.
- ⌨️ **Ctrl-Driven Interaction** — Hold <kbd>Ctrl</kbd> to drag, reposition, toggle time formats, or open the context menu.
- 🎨 **Deep Customization** — Tailor the clock to your aesthetic:
  - **Layouts**: 6 layout presets (`H:M:S`, `H:M`, `M:S`, `H M S`, `H M`, `M S`).
  - **12 / 24-Hour Modes**: Instant toggle with optional `AM`/`PM` badge.
  - **System Font Picker**: Enumerates fonts installed directly on your Windows PC—works 100% offline.
  - **Styling**: Independent text color, outline color, outline size slider, and font size from 24px to 200px.
  - **Visibility**: Set baseline transparency for the clock and add-ons, or show them for one minute at the start of each hour and optionally at the half hour. Hold the Interaction Modifier to reveal them fully.
  - **Animations**: Independent colon animations and numeric transition effects (fade, slide, flip, pulse, or none).
- 🧩 **Built-in Add-ons** — Add a local date, multiple region clocks, a numeric Countdown/Stopwatch Timer, a signed Counter, multiple Progress bars, or a Todo panel aligned with its above/below Settings slot and following the clock. Counter can hold any number of named balances in one add-on; only the selected balance runs and appears on the clock. Switching balances stops the current run. Counter defaults to `H:MM:SS` at every duration, with an optional manual `D:HH:MM` format shared by all balances in its settings; it can share a row with Date, Region clock, or Timer. Removing Counter hides it without clearing its balances or stopping a running count; re-adding it restores the display. Progress can track a date range, separate time ranges with optional weekdays, or an independent countdown per bar. A compact week grid in Settings shows each range's weekdays. Ranges may overlap on different weekdays; a range with no saved weekday selection runs every day, and unscheduled days show no bars. Bars have no visible captions, an optional percentage, and adjustable length and thickness; daily ranges can hide after finishing. Todo supports due dates, descriptions, daily/weekly/monthly repeats, a configurable future display range (two weeks by default), and an archive. Completed items remain visible for three minutes and can be marked not done again; Settings can delete individual tasks from either list. Reopening an older repeating task leaves later occurrences intact. The Todo panel stays in its configured slot when clear and moves beside the clock when another add-on or screen edge blocks it, without resizing the clock; longer lists scroll and link to Settings. The menu and mouse palette can open a focused quick-add form. Todo appears only while holding the Interaction Modifier by default; every add-on has its own switch for that mode. Set add-on order and relative text size (10%–100%) in Settings, optionally show a short weekday after the date, and choose whether region names appear.
- 🌐 **Language choices** — General can follow the Windows user language or use English, Simplified Chinese, Traditional Chinese, or Japanese. The Date add-on's weekday follows the same choice.
- ⌨️ **Optional System-wide Shortcuts** — Enable individual Open Settings, Quit, Timer Start/Pause, and Timer Reset bindings in the Shortcuts tab. They are off by default; the interaction modifier remains active.
- 🖱️ **Optional Mouse Palette** — Turn it on in General, then hold its key to show the current menu choices around the pointer. Move to a choice and release to select; the first ring pages when many add-ons are configured. It starts off with Alt preselected, and Shortcuts can change the key to Ctrl, Shift, or None. The palette key must differ from the interaction modifier.
- ⚡ **Native Windows Performance** — Written in Rust with direct Win32 API integration, ensuring virtually zero CPU overhead and minimal memory usage.
- 🔒 **Private & Offline** — No network telemetry, no external font CDNs, no web requests. Settings stay on your machine.

---

## Controls & Shortcuts

| Action | Control | Description |
| :--- | :--- | :--- |
| **Move / Reposition** | <kbd>Ctrl</kbd> + **Left Drag** | Drag a clock freely; each display's clock position is saved independently. |
| **Toggle 12 / 24-Hour** | <kbd>Ctrl</kbd> + **Left Click** | Quick-toggle between 12-hour and 24-hour time formats. |
| **Context Menu** | <kbd>Ctrl</kbd> + **Right Click** | Open Settings, Timer, Progress countdown, and Counter controls when enabled; expand **Add-on ▾** to switch configured add-ons on or off; or Quit. Expanded choices stay open after selection, while main action buttons close the menu. |
| **Mouse Palette** | Hold its configured key, move, then release | When enabled, select the same current actions and add-on switches from up to three rings. Labels shrink to fit their sectors. Selecting Settings again closes it after saving pending edits; releasing in the center or outside the rings cancels. |
| **Quit Application** | <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>Q</kbd> | Optional system-wide shortcut, off by default. Enable it in Shortcuts. |
| **Open Settings** | **Left Click Tray Icon** | Open the modern ClickHouse-inspired Settings panel. |
| **Tray Context Menu** | **Right Click Tray Icon** | Access tray options and application exit. |

---

## Configuration & Storage

Direct-download builds store your configuration locally in your Windows user profile:

- **Settings File**: `%APPDATA%\topclock\settings.json`
- **Todo Database**: `todo.db` beside `settings.json` (task history and archive).
- **Auto-Start**: Controlled via the current user's Windows Run registry key (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run\TopClock`).

Settings and desktop positions automatically persist across reboots and app launches. Counter balances and transition history live in a local `topclock.db` beside `settings.json`. On first launch after upgrading, TopClock imports the saved Counter balance once as Default; prior activity has no invented history. Reset deletes only the selected balance and its history while leaving it ready for new counting. During the current compatibility stage, the immediately preceding v2 build can open and edit Default but does not show additional balances. Returning to the new build restores the selected balance and keeps any changes made to Default.
Microsoft Store installations may use Windows' per-package AppData redirection. Use **Open settings folder** in TopClock's Settings window to find the location used by your installation.

---

## Updates & Releases

Microsoft Store installations can check for updates from Settings and request an available Store update. Direct builds check GitHub Releases for newer versions and open the release page for the portable ZIP; TopClock does not install that download. Each new Store version must first be submitted and certified in Partner Center. See the [release guide](doc/feature/UPDATE_SYSTEM.md) for both paths.

## Uninstalling

- **Portable ZIP:** Quit TopClock, then run `Uninstall-TopClock.cmd` from the same extracted folder as `TopClock.exe`. It removes that executable and its matching sign-in entry, then asks separately whether to erase shared settings and cache. Delete the remaining cleanup scripts and extracted folder afterward if they contain nothing else you need.

---

## Building from Source

### Prerequisites

- [Node.js](https://nodejs.org/) (v18+)
- [Rust](https://rustup.rs/) (MSVC toolchain)
- Visual Studio C++ Build Tools with Windows SDK

If the repository's `.tools/` folder is present, the included scripts configure the toolchain paths automatically.

### Development

```powershell
# Install frontend dependencies
npm install

# Run the app in live development mode
npm run tauri:dev

# Check the frontend logic and build
npm run test:frontend
npm run build
```

### Production builds

See the [production build guide](doc/cmd/BUILDING.md) for standalone, NSIS, and Microsoft Store package commands and release details.


