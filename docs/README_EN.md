<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Fast, native screen capture utility for Windows 11 with Smart Window Snap and direct Snipping Tool OCR handoff.</b></p>

  <p>
    <a href="../README.md">Tiếng Việt</a> · <b>English</b>
  </p>

  <p>
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest"><img src="https://img.shields.io/badge/Release-v0.8.0-107C10?style=flat-square&logo=github" alt="Release v0.8.0" /></a>
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11 x64" />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe"><img src="https://img.shields.io/badge/Portable-1.1%20MB%20EXE-0F766E?style=flat-square" alt="Portable 1.1 MB" /></a>
    <img src="https://img.shields.io/badge/Core-Rust%20Win32%20%2F%20DWM-CE422B?style=flat-square&logo=rust&logoColor=white" alt="Rust Win32" />
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-MIT-64748B?style=flat-square" alt="MIT License" /></a>
  </p>

  <br />

  <p>
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe">
      <img src="../assets/download-en.svg" height="52" alt="Download WinPrintScreenEnhance.exe" />
    </a>
  </p>

  <br />

  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../assets/hero-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="../assets/hero-light.png" />
    <img src="../assets/hero-dark.png" width="100%" alt="Win PrintScreen Enhance Preview" />
  </picture>
</div>

<br />

## Why I Built This

I wrote this utility because the default Windows screen clipper frustrated me every day. Every capture forces you to pick a mode first, and the overlay feels slow to open. On the other hand, I really like what happens *after* a capture in Windows, especially text recognition (OCR) and the clean, simple interface inside Snipping Tool.

So I built **Win PrintScreen Enhance** to fix the weak parts of the built-in clipper: faster response time, **Smart Select** capture, rich options comparable to paid screenshot tools, and the same simple Windows interface you already know.

> [!TIP]
> Completely free, open-source, ad-free, and 100% offline. Packaged as a single `~1.1 MB` portable `WinPrintScreenEnhance.exe` with no installation required.

## Smart Select

**Smart Select** is the core mode. Press `PrintScreen` or `Win + Shift + S` and act directly on screen without picking a mode beforehand:

- Move the cursor anywhere to snap to the topmost visible window at that point. Left-click once to capture that window immediately.
- Scroll the mouse wheel to narrow the selection to the client area or child panels inside the window; scroll back up to expand to the parent window.
- Press and drag the left mouse button anywhere if you want to draw a custom rectangular region instead.
- When capturing a rounded Windows 11 window, the 4 dark background corners are automatically matted to transparent (or white), with an option to remove or keep the window drop shadow.

## Other Features

- Opens the capture overlay in under `5 ms`; shows a native Windows notification right after capture so one click opens the image in Snipping Tool (OCR, markup, crop).
- Switches directly to the native Windows 11 screen video recorder from the top capture bar while keeping your selected region intact.
- Supports dedicated hotkeys for each capture mode: Smart Select, Rectangle, Window, Fullscreen, Freeform, and Video Record. Captures hotkeys reliably even when an elevated (Admin) window is focused.
- Two post-selection workflows: copy straight to Clipboard, or copy to Clipboard and keep 8 resize handles open for fine adjustment.
- Four post-capture toolbar styles (Windows 11, macOS, Linux, Huawei) with an option to remember toolbar positions.
- Built-in `#HEX` color eyedropper with pixel magnifier.
- Automatic PNG saving with 4 collision-safe filename formats: date with sequence on duplicate (`2026-12-02.png`, `2026-12-02 (2).png`), full date & time (`2026-12-02_14-30-05.png`), `Screenshot + Date & time`, or Windows sequence (`Screenshot (1).png`).
- Automatic Light / Dark theme and English / Vietnamese language sync with Windows settings.
- Runs quietly in the system tray (`~8 - 14 MB` RAM) with instant startup and restores all Windows hotkeys automatically on exit.

## Download & Build from Source

### Portable Executable

Download [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) from [Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest) and run it directly.

### Build from Source

Requires Windows 11 (x64) and [Rust (`stable-x86_64-pc-windows-msvc`)](https://rustup.rs/).

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

cargo test
cargo build --release --bin WinPrintScreenEnhance
```

## License

Released under the [MIT License](../LICENSE). Copyright (c) 2026 PitroyTech.
