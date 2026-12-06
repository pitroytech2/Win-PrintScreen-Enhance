<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>升级 Windows 11 自带截图与屏幕录制工具：更快、更智能，同时完整保留系统默认简洁高效的流程与最熟悉的原生界面。</b></p>

  <p>
    <a href="../README.md">English</a> ·
    <a href="README_VI.md">Tiếng Việt</a> ·
    <b>简体中文</b> ·
    <a href="README_ZH-TW.md">繁體中文</a> ·
    <a href="README_JA.md">日本語</a> ·
    <a href="README_KO.md">한국어</a> ·
    <a href="README_ES.md">Español</a> ·
    <a href="README_FR.md">Français</a> ·
    <a href="README_DE.md">Deutsch</a> ·
    <a href="README_PT.md">Português</a> ·
    <a href="README_RU.md">Русский</a>
  </p>

  <p>
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest"><img src="https://img.shields.io/badge/Release-v0.10.1-107C10?style=flat-square&logo=github" alt="Release v0.10.1" /></a>
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11 x64" />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe"><img src="https://img.shields.io/badge/Portable-1.4%20MB%20EXE-0F766E?style=flat-square" alt="Portable 1.4 MB" /></a>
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
    <img src="../assets/hero-dark.png" width="100%" alt="Win PrintScreen Enhance" />
  </picture>
</div>

<br />

## 简介

在日常工作中截取和录制过数以万计的屏幕画面、试遍几乎所有主流免费与付费截图软件之后，我用 Rust 开发了 **Win PrintScreen Enhance**，目标很明确：**让 Windows 11 自带的截图与屏幕录制更快、更智能，同时完整保留系统默认简洁高效的流程与最熟悉的原生界面**。

按下 `PrintScreen` 或 `Win + Shift + S`，选区层在 `5 ms` 内瞬间唤起，并为**截图与录屏**同时提供 **智能选区（Smart Select）**：**单击左键**即可捕捉窗口，**按住 `Ctrl` + 单击**可一次选中多个窗口并将外部背景自动镂空为透明，**按住左键拖动**则可框选任意区域，无需提前切换模式。

完成截图或录屏后，一切无缝衔接回 Windows 11 原生好用的后期工具：截图自动复制到剪贴板、保存至 `Pictures\Screenshots`，并可一键在 **Snipping Tool** 中进行精准文字识别（OCR）与标注；录屏硬件编码输出 `.mp4`，自动复制到剪贴板、独立保存至 `Videos\Screen Recordings`，并直接打开 Windows 11 原生 **视频裁剪（Video Trim）** 编辑器。

> [!TIP]
> 完全免费、开源（MIT）、无广告且零后台联网。整个程序只有一个约 `1.4 MB` 的便携式 `WinPrintScreenEnhance.exe`，下载即用，无需安装。

## 智能选区（Smart Select）

**智能选区**同时支持**截图 `[📷]`** 与**屏幕录制 `[🎥]`**，在两种模式间即时切换时完整保留已选区域：

- 鼠标移到哪里，选框自动吸附当前位置最顶层的可见窗口。单击左键即可直接截取该窗口（或设为录屏区域）。
- **按住 `Ctrl` + 单击左键**（智能选区或窗口截图模式下）可**同时选择多个窗口**（`#1`、`#2`…）；松开 `Ctrl` 预览确认后按 `Enter` 完成截图——保留窗口间的真实叠放层级，所选窗口之外的所有背景自动变为 **100% 透明**。
- 滚动鼠标滚轮可将选框缩小至窗口内部内容区或子面板；反向滚动则回到父窗口。
- 在任意位置按住左键并拖动，即可自由框选矩形区域。
- 截取 Windows 11 圆角窗口时，自动清除四个圆角外的深色背景并转为透明（或白色背景），支持选择保留或去除窗口阴影。

## 核心升级特性

- **`< 5 ms` 瞬时响应与原生通知：** 截图或录屏后立即弹出 Windows 11 原生预览通知，一键在 Snipping Tool（OCR、标注）或视频裁剪器中打开。
- **硬件加速 MP4 屏幕录制：** 基于 Media Foundation 与 WASAPI 录制 `30 FPS` H.264 视频与 `48 kHz` 立体声 AAC 音频，支持实时开关系统声音与麦克风、无音画偏移暂停/继续、可选录制鼠标指针，悬浮控制条自动从视频画面中隐身。
- **截图与录屏独立目录与流程：** 截图默认保存至 `Pictures\Screenshots`，录屏默认保存至 `Videos\Screen Recordings`，支持 4 种防重名格式；录屏结束后默认自动打开 **Video Trim**，不受截图是否自动打开 Snipping Tool 的影响。
- **模式独立热键与多窗口开关：** 为智能选区、矩形、窗口、全屏、自由形状与屏幕录制分别绑定快捷键（在管理员权限窗口上同样生效），并在“快捷键”页提供 `Ctrl + 单击` 多窗口截图开关。
- **边框定制与取色器：** 截图（默认 `#0078D4`）与录屏（默认 `#F43F5E`）拥有独立边框颜色，共享实线/虚线与发光厚度滑块（默认 `40%`），内置 4 套截后工具栏与带像素放大镜的 `#HEX` 取色器。
- **轻量纯净与热键无损归还：** 常驻托盘仅占 `~8 - 14 MB` 内存（尊重拖入 `^` 隐藏托盘区的设置），移动便携版 `.exe` 位置后自动修复开机自启路径，内置手动 SHA-256 校验更新，暂停或退出时 100% 将 `PrintScreen` / `Win + Shift + S` 归还给系统。

## 界面截图

<table>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-2.png" alt="Capture" /><br />
      <sub><b>捕获设置：智能选区、圆角处理与窗口阴影</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-3.png" alt="After capture" /><br />
      <sub><b>捕获后：系统通知、文件命名格式与保存目录</b></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-1.png" alt="Shortcuts" /><br />
      <sub><b>快捷键：系统热键与 6 项独立快捷键</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-4.png" alt="Appearance" /><br />
      <sub><b>外观：浅色/深色同步与 4 套工具栏样式</b></sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="../image/wpe-eng-5.png" width="52%" alt="General" /><br />
      <sub><b>常规：界面语言、系统托盘与配置存储</b></sub>
    </td>
  </tr>
</table>

## 下载与源码编译

前往 [Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest) 下载 [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) 直接运行即可。

如需从源码编译（需 Windows 11 x64 与 [Rust 工具链](https://rustup.rs/)）：

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

cargo test
cargo build --release --bin WinPrintScreenEnhance
```

## 开源协议

基于 [MIT License](../LICENSE) 免费开源。Copyright (c) 2026 PitroyTech.
