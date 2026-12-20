<div align="center">
  <img src="assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Upgrades Windows 11's built-in screenshot and screen recording to be faster and smarter, while keeping the familiar native interface and post-capture workflow intact.</b></p>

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
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest"><img src="https://img.shields.io/badge/Release-v1.0.2-107C10?style=flat-square&logo=github" alt="Release v1.0.2" /></a>
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11 x64" />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe"><img src="https://img.shields.io/badge/Portable-1.5%20MB%20EXE-0F766E?style=flat-square" alt="Portable 1.5 MB" /></a>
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
    <a href="#key-upgrades">Key Upgrades</a> ·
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

Windows 11's built-in tools already handle post-processing really well (**Snipping Tool** offers accurate text OCR and clean basic markup, while **Video Trim** cuts recordings quickly and simply). Their only real weakness is the lack of smart object selection, multi-window capture, and practical customization options.

**Win PrintScreen Enhance** solves all of those gaps while keeping Windows' great native post-capture workflow intact.

Written in Rust, SmartSnip runs from a single portable Windows executable with both OCR models included.

## Key Upgrades

**v1.0.2 · Offline text blur:** Click the gray mosaic OCR icon next to the eyedropper in photo mode, then select a window or region. Drag across words on the frozen preview. Repeat as needed, Ctrl+Z to undo, Enter to continue after masking at least one word, Esc to cancel. Inspect the preview: OCR can miss words or misidentify image details.

**Auto / Manual:** A second pass over text adds another blur pass or doubles the mosaic tile size. In Manual, left-drag over words to apply the same blur or mosaic as Auto. Adjust the brush diameter (8–64 DIP) with the slider next to Manual. Right-drag in either mode to brush temporarily. Release to return to the previous mode; Ctrl+Z undoes one stroke. M switches modes. Drag the six-dot grip or hint to move the tray, or use Tab. Full-screen captures place it at the bottom. Check the result before pressing Enter; complex backgrounds may be skipped.

**Settings → OCR:** Auto (default on fresh installs) locates text without transcription first. Select RustO Tiny or VI Synth for explicit recognition. Choose separate words or nearby words grouped on the same line, smooth blur or 4/8/12/16 px mosaic, start in OCR mode and toggle instructions. [Local measurements](docs/OCR_BENCHMARK.md).

- **Smart Select (for both Screenshots & Screen Recording):** Hover anywhere to snap windows automatically — left-click once to select a window, scroll the wheel to step into inner panels, or drag to select a custom area without switching modes first.
- **`Ctrl + Click` Multi-Window Capture:** Hold `Ctrl` and click multiple windows, then press `Enter` — everything outside the selected windows becomes 100% transparent.
- **Clean Rounded-Corner Matting:** Strips the 4 dark background corners on Windows 11 rounded windows into a transparent (or white) background, with optional clean drop shadow.
- **Quick Post-Capture Annotations:** Draw rectangle, ellipse, or freehand highlights right after selecting an area, add pointer-anchored **Thinking Box** callout notes, and undo/redo edits with `Ctrl + Z` / `Ctrl + Shift + Z`.
- **Built-in MP4 Screen Recorder:** Hardware H.264/AAC encoding (system audio + microphone, zero-drift pause/resume, optional mouse cursor); stopping a recording auto-saves to `Videos\Screen Recordings`, copies to the Clipboard, and opens **Video Trim** directly.
- **Practical Customization:** Optional mouse cursor capture in screenshots, 6 independent per-mode shortcuts (working over Admin windows), `#HEX` color picker, 4 auto-save naming formats, separate border colors/dashed lines/glow for photo and video, and instant restoration of default Windows shortcuts whenever paused or closed.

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
| **Memory footprint** | `40 - 90 MB` background RAM | Single `~12.07 MiB` `.exe`, `~8 - 14 MB` RAM, `0%` idle CPU |

## Installation & Build

### 1. Portable Executable (Recommended)

1. Download [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) from [Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest).
2. Run the file directly. No installation or Administrator privileges required.

### 2. Build from Source

Requires Windows 11 (x64) and [Rust (`stable-x86_64-pc-windows-msvc`)](https://rustup.rs/).

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

# Rust 1.94+
cargo test --locked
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

[PP-OCRv6 Tiny + PP-OCRv5 VI Synth · Apache 2.0](assets/OCR_MODELS.md)
