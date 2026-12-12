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

TopClock is a transparent desktop clock that stays above your windows without getting in the way. Clicks pass through it, and it fades as your pointer approaches. Hold <kbd>Ctrl</kbd> when you want to move or interact with it.

On first launch, a guided tutorial walks through the controls. You can replay it from Settings → General.

## Key Features

- 👻 **Ghost Click-Through** — Clicks pass to the window beneath the clock, so it stays out of your way.
- 💨 **Proximity Fade** — The clock fades as your pointer approaches, keeping content underneath visible.
- 🖥️ **Multiple Displays** — Show the clock on each display and save a separate position for each one.
- ⌨️ **Ctrl-Driven Interaction** — Hold <kbd>Ctrl</kbd> to move the clock, change the time format, or open its menu.
- 🎨 **Clock Customization** — Choose layouts, 12- or 24-hour time, fonts, colors, size, transparency, and animations.
- 🧩 **Built-in Add-ons** — Place a date, region clocks, timer, [counter with away detection](doc/feature/COUNTER_AFK.md), progress bars, or todo list alongside the clock.
- 🖱️ **Optional Shortcuts & Mouse Palette** — Reach common actions by keyboard or a menu around the pointer.
- 🌐 **Language Choices** — Follow Windows or choose English, Simplified Chinese, Traditional Chinese, or Japanese.
- 🔒 **Private & Offline** — Everyday use needs no internet connection, and settings stay on your device.

## Basic Controls

| Action | Control |
| --- | --- |
| Move the clock | Hold <kbd>Ctrl</kbd> and drag |
| Switch between 12- and 24-hour time | <kbd>Ctrl</kbd> + left click |
| Open the clock menu | <kbd>Ctrl</kbd> + right click |
| Open Settings | Left click the tray icon |

## Configuration & Storage

TopClock saves settings and clock positions locally and restores them when you reopen the app. Use **Open settings folder** in Settings to find the files for your installation. For release-specific storage and update behavior, see the [release guide](doc/feature/UPDATE_SYSTEM.md).

## Updates & Releases

Microsoft Store installations receive updates through the Store. Portable builds are available from [GitHub Releases](https://github.com/tbkmax/TopClock/releases) and are updated manually. See the [release guide](doc/feature/UPDATE_SYSTEM.md) for details.

## Uninstalling

For a portable copy, run `Uninstall-TopClock.cmd` beside `TopClock.exe`. See the [release guide](doc/feature/UPDATE_SYSTEM.md) for removal details.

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


