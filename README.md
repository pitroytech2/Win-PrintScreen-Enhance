<div align="center">
  <img src="assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Click a window or drag a region. Blur text, add notes and record your screen on Windows 11.</b></p>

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
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11 x64" />
    <img src="https://img.shields.io/badge/Core-Rust%20Win32%20%2F%20DWM-CE422B?style=flat-square&logo=rust&logoColor=white" alt="Rust Win32" />
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-64748B?style=flat-square" alt="MIT License" /></a>
  </p>

  <br />

  <p>
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe">
      <img src="assets/download-en.svg" height="52" alt="Download WinPrintScreenEnhance.exe" />
    </a>
    <br />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest">Latest release</a> ·
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/SHA256SUMS.txt">SHA-256</a>
  </p>

  <p>
    <a href="#introduction">Introduction</a> ·
    <a href="#key-features">Key features</a> ·
    <a href="#screenshots">Screenshots</a> ·
    <a href="#ocr-shortcuts">OCR shortcuts</a> ·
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

Press `Print Screen` and point at a window. Click to capture the whole window, or drag to grab just the part you need. **Win PrintScreen Enhance** lets you decide as you go, without switching capture modes first.

Blur text and add notes right on the screenshot. If you prefer the familiar Windows editors, you can send the result to **Snipping Tool** or open a recording in **Video Trim**.

**Free and open source.** [Download one portable EXE](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) (about 13 MB). Built in Rust for Windows 11, with offline OCR included.

## Key features

- **Smart Select for screenshots and recordings.** A glowing outline follows the window under your pointer. Scroll to select a smaller pane or drag to define your own region.
- **OCR text blur.** Sharing an account dashboard but want to hide your email? Turn on OCR before capturing. In **Auto text blur**, drag across the whole area. The app targets detected text and numbers rather than blurring the entire image, including avatars and icons. Check the result before sharing and right-drag over any missed text.
- **Multiple windows in one screenshot.** Need to show an error dialog alongside your settings? In Smart Select or Window mode, hold `Ctrl`, click each window and press `Enter`. The surrounding desktop becomes transparent.
- **Rounded corners and shadows.** Remove stray background pixels around Windows 11 corners, choose a white or transparent background, and keep or drop the window shadow.
- **Quick notes.** Circle a detail, draw a box, sketch freehand or drag a speech bubble from the spot you want to explain. You can open Quick notes directly from the blur toolbar.
- **MP4 recording.** Use Smart Select to frame a window. Record system audio, your microphone or both, toggle the pointer and pause as needed.
- **Everyday tools.** Pick a HEX color with the magnifier, set a shortcut for each capture mode, and choose how saved files are named.

**Tip:** Go over the same text up to **five times** for stronger blur. Choose **Manual text blur** to resize the brush. In **Settings → OCR**, blur individual words or blocks of text and choose smooth blur or pixelation (4, 8, 12 or 16 px).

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

## OCR shortcuts

| Action | Result |
| --- | --- |
| **Unblur text** | Brush over a blurred area to restore the original pixels before finishing |
| **Blur image** | Hide any area. Choose **Frame** to drag a rectangle or **Brush** to paint freely. **Unblur image** brings it back and leaves blurred text alone |
| Right-drag | Use the brush temporarily; release to return to the previous mode |
| `Shift` + drag in Auto text blur | Mask the entire region, including images and icons |
| `Ctrl+Z` / `Ctrl+Shift+Z` | Undo / redo |
| `Enter` / `Esc` | Finish / cancel |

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
cargo build --release --locked --bin WinPrintScreenEnhance
```

Cargo output: `target/release/WinPrintScreenEnhance.exe` (`CARGO_TARGET_DIR` → `$CARGO_TARGET_DIR/release/`).

- Published builds: `dist/WinPrintScreenEnhance.exe` + `dist/SHA256SUMS.txt`
- Test builds: `dist/test/<build>/WinPrintScreenEnhance.exe`
- [PowerShell · Dropbox](ARCHITECTURE.md#ss-workspace)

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
