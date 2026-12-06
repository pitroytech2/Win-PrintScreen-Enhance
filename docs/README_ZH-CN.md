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

Windows 11 自带工具在后期处理上已经非常出色（**Snipping Tool** 文字识别 OCR 精准，**Video Trim** 剪辑视频快速简洁，基础标注也十分顺手），唯一的短板在于缺少智能对象识别、多窗口合并截图，以及贴合个人习惯的自定义选项。

**Win PrintScreen Enhance** 补齐了所有这些缺失，同时完整保留了 Windows 原生好用的后期体验。

软件采用 Rust 编写，体积极小（单文件约 `1.4 MB`，免安装、零后台联网），响应极快（`< 5 ms`）且稳定可靠，完全可以替代 Windows 11 默认的截图与录屏唤醒入口。

## 核心升级

- **智能选区（截图与录屏通用）：** 鼠标移到哪就自动吸附窗口——单击选窗口、滚轮缩小到子面板、按住拖动框选任意区域，无需提前切换模式。
- **`Ctrl + 单击` 多窗口合并截图：** 按住 `Ctrl` 依次点选多个窗口后按 `Enter`，窗口以外的多余背景自动变为 100% 透明。
- **圆角窗口自动去背：** 自动清除 Windows 11 圆角窗口四角的深色背景（转为透明或白底），可选保留或去除阴影。
- **内置硬件 MP4 录屏：** H.264/AAC 硬件编码（支持系统声音 + 麦克风、无音画偏移暂停、显示/隐藏鼠标指针）；停止后自动保存至 `Videos\Screen Recordings`、复制剪贴板并直接打开 **Video Trim**。
- **恰到好处的自定义：** 6 项模式独立快捷键（管理员窗口下同样生效）、`#HEX` 取色器、4 种防重名保存格式、截图与录屏独立边框颜色/虚线/发光，暂停或退出立即归还系统原版热键。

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
