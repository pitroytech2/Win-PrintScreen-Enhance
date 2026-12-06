<div align="center">
  <img src="assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Upgrades Windows 11's built-in screenshot and screen recording to be faster and smarter, while keeping the simple, efficient default workflow and familiar native interface.</b></p>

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
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest"><img src="https://img.shields.io/badge/Release-v0.10.1-107C10?style=flat-square&logo=github" alt="Release v0.10.1" /></a>
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11 x64" />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe"><img src="https://img.shields.io/badge/Portable-1.4%20MB%20EXE-0F766E?style=flat-square" alt="Portable 1.4 MB" /></a>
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

After years of taking tens of thousands of screenshots and screen recordings for work and trying almost every free and paid capture tool out there, I built **Win PrintScreen Enhance** in Rust to upgrade Windows 11's built-in capture experience without losing its simplicity.

The goal is straightforward: make Windows screenshot and screen recording **faster and smarter**, while keeping the **exact familiar interface and simple, efficient workflow** of stock Windows 11. Press `PrintScreen` or `Win + Shift + S` and the overlay opens in under `5 ms` with **Smart Select** enabled for both photos and video — **left-click once** to grab a window, **hold `Ctrl` + click** to capture multiple windows at once with a transparent background, or **press and drag** to select any custom area without picking a mode beforehand.

Once you finish capturing or recording, everything flows straight into the native Windows tools you already know: screenshots copy to the Clipboard, save to `Pictures\Screenshots`, and open in **Snipping Tool** for accurate OCR text extraction and quick markup; screen recordings encode directly to `.mp4`, copy to the Clipboard, save to `Videos\Screen Recordings`, and open right in Windows 11's built-in **Video Trim** editor.

> [!TIP]
> Completely free, open-source (MIT), ad-free, and zero background network activity. The entire app is a single `~1.4 MB` portable `WinPrintScreenEnhance.exe` that runs immediately without installation.

## Smart Select

**Smart Select** works across both **Screenshot** and **Screen Recording** modes, and you can switch between `[📷]` and `[🎥]` instantaneously while keeping your selected region:

- Move the cursor anywhere and the highlight frame snaps to the topmost visible window at that spot. Left-click once to capture that window (or select it for video recording).
- **Hold `Ctrl` + Left-click** in Smart Select or Window screenshot mode to pick **multiple windows at once** (`#1`, `#2`...); release `Ctrl` to review and press `Enter` — every pixel outside the selected windows becomes 100% transparent.
- Scroll the mouse wheel to narrow the frame to inner content areas or child panels inside the window; scroll back to expand to the parent window.
- Press and drag the left mouse button anywhere to select a custom rectangular region instead of a full window.
- When capturing a rounded Windows 11 window, the 4 dark background corners are automatically cleaned into a transparent background (or white background), with an option to remove or keep the window drop shadow.

## Key Upgrades

- **Instant `< 5 ms` overlay & native notifications:** Shows a native Windows 11 hero notification right after capturing or recording so one click opens screenshots in Snipping Tool (OCR, markup, crop) or videos in the Video Trim editor.
- **Hardware-accelerated MP4 screen recorder:** Records `30 FPS` H.264 video + `48 kHz` stereo AAC audio via Media Foundation & WASAPI, with live toggles for system audio and microphone, zero-drift pause/resume, optional mouse cursor capture, and a floating control bar excluded from the recording itself.
- **Independent photo & video post-processing:** Separate settings and default Windows folders for screenshots (`Pictures\Screenshots`) and recordings (`Videos\Screen Recordings`). Video Trim can open automatically after every recording even when Snipping Tool auto-open is turned off for quick clipboard screenshots.
- **Per-mode & modifier shortcuts:** Assign independent hotkeys for Smart Select, Rectangle, Window, Full Screen, Freeform, and Screen Recording (working reliably even over Administrator windows), plus an easy toggle for **`Ctrl + Click` multi-window capture** right in the Shortcuts tab.
- **Flexible selection & border styling:** Copy straight to the Clipboard on release, or keep an 8-handle frame open to fine-tune edges. Separate border colors for Screenshot (`#0078D4`) and Screen Recording (`#F43F5E`), solid or dashed lines, optional border glow (`0% - 100%`, default `40%`), and 4 post-capture toolbar styles.
- **Built-in `#HEX` color picker** with a live pixel magnifier, plus 4 collision-safe filename formats (`Date + sequence`, `Full date & time`, `Screenshot/Recording + Date & time`, or sequential numbering).
- **Clean system integration:** Manual 1-click SHA-256 verified updater on the Settings sidebar, portable `.exe` autostart path self-healing when moved to another folder, automatic Light / Dark theme and English / Vietnamese language sync, lightweight system tray mode (`~8 - 14 MB` RAM, respects hidden `^` overflow), and guaranteed restoration of default Windows `PrintScreen` / `Win + Shift + S` shortcuts whenever paused or closed.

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
| **Selecting capture / record area** | Forces manual rectangle drag or mode switch first | **Smart Select** for both photo & video: click for window, scroll for sub-panel, drag for custom region |
| **Multi-window capture** | Not supported | **Hold `Ctrl` + Click** to select multiple windows; everything outside them becomes 100% transparent |
| **Screen recording (`MP4`)** | Manual region draw only | Smart Select window/region snap + hardware H.264/AAC + system/mic audio + cursor toggle + direct **Video Trim** handoff |
| **Window rounded corners & shadow** | Often captures dark background pixels at the 4 corners | Cleans all 4 corners to transparent or white; optional clean drop shadow |
| **Adjust selection & border styling** | Fixed border, no post-release resize | Separate photo/video border colors, solid/dashed line, `40%` glow, optional 8-handle resize |
| **Per-mode shortcuts** | General trigger keys only | 6 independent shortcut slots + 1-click Pause/Restore to stock Windows |
| **Save folders & naming** | Single fixed naming pattern | Separate `Pictures\Screenshots` & `Videos\Screen Recordings` folders + 4 naming formats |
| **Color picker (`#HEX`)** | Not included | Built into the top capture bar with pixel zoom |
| **Memory footprint** | `40 - 90 MB` background RAM | Single `~1.4 MB` `.exe`, `~8 - 14 MB` RAM, `0%` idle CPU |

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
- Source architecture & changelog: [`CHANGELOG.md`](CHANGELOG.md) · [`docs/FEATURE_MAP.md`](docs/FEATURE_MAP.md) · [`docs/UI_FLOW_STATE_GRAPH.md`](docs/UI_FLOW_STATE_GRAPH.md)

</details>

## License

Released under the [MIT License](LICENSE). Copyright (c) 2026 PitroyTech.
