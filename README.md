<div align="center">
  <img src="assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Lightweight native Rust upgrade for Windows 11 PrintScreen: adds Smart Select (click for window, drag for region) and practical capture features to make the built-in tool better.</b></p>

  <p>
    <b>English</b> ·
    <a href="docs/README_VI.md">Tiếng Việt</a> ·
    <a href="docs/README_ZH-CN.md">简体中文</a> ·
    <a href="docs/README_ZH-TW.md">繁體中文</a> ·
    <a href="docs/README_JA.md">日本語</a> ·
    <a href="docs/README_KO.md">한국어</a> ·
    <a href="docs/README_ES.md">Español</a> ·
    <a href="docs/README_FR.md">Français</a> ·
    <a href="docs/README_DE.md">Deutsch</a> ·
    <a href="docs/README_PT.md">Português</a> ·
    <a href="docs/README_RU.md">Русский</a>
  </p>

  <p>
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest"><img src="https://img.shields.io/badge/Release-v0.9.3-107C10?style=flat-square&logo=github" alt="Release v0.9.3" /></a>
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11 x64" />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe"><img src="https://img.shields.io/badge/Portable-1.2%20MB%20EXE-0F766E?style=flat-square" alt="Portable 1.2 MB" /></a>
    <img src="https://img.shields.io/badge/Core-Rust%20Win32%20%2F%20DWM-CE422B?style=flat-square&logo=rust&logoColor=white" alt="Rust Win32" />
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-64748B?style=flat-square" alt="MIT License" /></a>
  </p>

  <br />

  <p>
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe">
      <img src="assets/download-en.svg" height="52" alt="Download WinPrintScreenEnhance.exe" />
    </a>
  </p>

  <p>
    <a href="#introduction">Introduction</a> ·
    <a href="#smart-select">Smart Select</a> ·
    <a href="#screenshots">Screenshots</a> ·
    <a href="#comparison-with-default-windows-11-clipper">Comparison</a> ·
    <a href="#installation--build">Install & Build</a>
  </p>

  <br />

  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/hero-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="assets/hero-light.png" />
    <img src="assets/hero-dark.png" width="100%" alt="Win PrintScreen Enhance Interface" />
  </picture>
</div>

<br />

## Introduction

After years of taking tens of thousands of screenshots for work and using almost every popular free and paid capture tool out there, I got tired of the built-in Windows capture flow and built **Win PrintScreen Enhance** in Rust, keeping only the features that actually matter day to day.

The app is tiny and feels completely native to Windows 11, while adding the one thing stock Windows still misses: **Smart Select**. Press capture once and the app automatically tells whether you want a window or a region. **Left-click once** to grab a window, or **press and drag** to select a custom area, without switching modes beforehand.

Why keep it so close to the built-in Windows app? Because stock Windows 11 is only clumsy *while* capturing. *After* the shot is taken, the built-in Snipping Tool is already great, with accurate text OCR and clean basic editing. Instead of replacing that with a heavy editor, **Win PrintScreen Enhance** keeps the native Windows post-capture experience intact and upgrades the capture step itself with Smart Select and practical quality-of-life features, just as the name says.

> [!TIP]
> Completely free, open-source (MIT), ad-free, and zero background network activity. The entire app is a single `~1.2 MB` portable `WinPrintScreenEnhance.exe` that runs immediately without installation.

## Smart Select

The strongest feature in this tool is **Smart Select**. When you press `PrintScreen` or `Win + Shift + S`, you act directly on screen without picking a capture mode beforehand:

- Move the cursor anywhere and the highlight frame snaps to the topmost visible window at that spot. Left-click once to capture that window right away.
- Scroll the mouse wheel to narrow the frame to the inner content area or child panels inside the window; scroll back to expand to the parent window.
- Press and drag the left mouse button anywhere if you want to select a custom rectangular region instead of a full window.
- When capturing a rounded Windows 11 window, the 4 dark background corners are automatically cleaned into a transparent background (or white background), with an option to remove or keep the window drop shadow.

## Other Features

- Opens the capture screen in under `5 ms`; shows a native Windows notification right after capture so one click opens the shot in Snipping Tool for OCR text extraction, markup, or cropping.
- Includes a direct switch to the native Windows screen video recorder on the top capture bar while preserving your selected region when switching back and forth.
- Supports separate custom shortcuts for each mode: Smart Select, Rectangle, Window, Full Screen, Freeform, and Screen Recording. Shortcuts work even when an Administrator window is focused.
- Two workflows after selecting an area: copy straight to the Clipboard, or copy to the Clipboard and keep an 8-handle frame open to fine-tune the edges.
- Four post-capture toolbar styles, customizable Smart Select border color (6 presets plus full RGB picker), solid or dashed border styles, optional border glow with an adjustable thickness slider (`0% - 100%`), and toolbar position memory.
- Built-in `#HEX` color picker with a pixel magnifier.
- Automatic PNG saving with 4 collision-safe filename formats: date with sequence on duplicate (`2026-12-02.png`, `2026-12-02 (2).png`), full date and time (`2026-12-02_14-30-05.png`), `Screenshot + Date & time`, or sequential numbering (`Screenshot (1).png`).
- Manual 1-click update button on the Settings sidebar that checks GitHub Releases on demand, verifies SHA-256, and replaces the current `.exe` in place (never checks automatically in the background).
- Automatically follows Windows Light / Dark theme and system display language (English / Vietnamese).
- Stays quietly in the system tray (`~8 - 14 MB` RAM), starts instantly without spinning the mouse cursor, and restores all default keys to Windows as soon as you quit.

## Screenshots

<table>
  <tr>
    <td width="50%" align="center">
      <img src="image/wpe-eng-2.png" alt="Capture settings" /><br />
      <sub><b>Capture: Smart Select, Rounded Corners & Drop Shadow</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="image/wpe-eng-3.png" alt="After capture settings" /><br />
      <sub><b>After Capture: Notifications, Filename Formats & Save Folder</b></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="image/wpe-eng-1.png" alt="Shortcuts settings" /><br />
      <sub><b>Shortcuts: System Keys & 6 Per-Mode Custom Hotkeys</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="image/wpe-eng-4.png" alt="Appearance settings" /><br />
      <sub><b>Appearance: Light / Dark Sync & 4 Toolbar Styles</b></sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="image/wpe-eng-5.png" width="52%" alt="General settings" /><br />
      <sub><b>General: Display Language, System Tray & Configuration Storage</b></sub>
    </td>
  </tr>
</table>

## Comparison with Default Windows 11 Clipper

| Aspect | Default Windows 11 Clipper | Win PrintScreen Enhance |
| :--- | :--- | :--- |
| **Overlay startup latency** | `300 - 900 ms` delay | Under `5 ms` from memory |
| **Default capture action** | Forces mode selection first | **Smart Select**: click for window, scroll for sub-panel, drag for custom region |
| **Window rounded corners & shadow** | Often captures dark background pixels at the 4 corners | Cleans all 4 corners to transparent or white; optional clean drop shadow |
| **Adjust selection after release** | Not supported | Optional 8-handle resize frame after capture |
| **Per-mode shortcuts** | General trigger keys only | 6 independent shortcut slots for every capture and recording mode |
| **Auto-save filename formats** | Single fixed naming pattern | 4 formats (`Date + sequence`, `Full date & time`, `Screenshot + Date & time`, `Screenshot (N)`) |
| **Color picker (`#HEX`)** | Not included | Built into the top capture bar with pixel zoom |
| **Memory footprint** | `40 - 90 MB` background RAM | Single `~1.2 MB` `.exe`, `~8 - 14 MB` RAM, `0%` idle CPU |

## Installation & Build

### 1. Portable Executable (Recommended)

1. Download [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) from [Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest).
2. Run the file directly. No installation or Administrator privileges required.

### 2. Build from Source

Requires Windows 11 (x64) and [Rust (`stable-x86_64-pc-windows-msvc`)](https://rustup.rs/).

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

cargo test
cargo build --release --bin WinPrintScreenEnhance
```

The standalone binary is produced at `target\release\WinPrintScreenEnhance.exe`.

<details>
<summary><b>Command-Line Flags & Local Storage Paths</b></summary>

<br />

**Command-Line Flags:**
- *(No arguments)*: Opens the Settings window (or starts hidden if *Start minimized to system tray* is enabled).
- `--startup` / `--tray` / `--silent`: Starts directly in the system tray.
- `--capture` / `-c`: Opens the capture overlay immediately.

**Local Storage (Zero Background Telemetry):**
- JSON config: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\config.json`
- Registry config: `HKCU\Software\PitroyTech\WinPrintScreenEnhance`
- Rolling toast thumbnail cache: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\Cache`
- Windows startup entry (created only when enabled): `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\WinPrintScreenEnhance`
- Source architecture map: [`docs/FEATURE_MAP.md`](docs/FEATURE_MAP.md) · [`docs/UI_FLOW_STATE_GRAPH.md`](docs/UI_FLOW_STATE_GRAPH.md)

</details>

## License

Released under the [MIT License](LICENSE). Copyright (c) 2026 PitroyTech.
