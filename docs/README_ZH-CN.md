<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>单击截取窗口，拖动选择区域。在 Windows 11 上模糊文字、添加标注和录制屏幕。</b></p>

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
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11 x64" />
    <img src="https://img.shields.io/badge/Core-Rust%20Win32%20%2F%20DWM-CE422B?style=flat-square&logo=rust&logoColor=white" alt="Rust Win32" />
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-MIT-64748B?style=flat-square" alt="MIT License" /></a>
  </p>

  <br />

  <p>
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe">
      <img src="../assets/download-en.svg" height="52" alt="下载 WinPrintScreenEnhance.exe" />
    </a>
    <br />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest">最新版本</a> ·
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/SHA256SUMS.txt">SHA-256</a>
  </p>

  <br />

  <p>
    <a href="#简介">简介</a> ·
    <a href="#主要功能">主要功能</a> ·
    <a href="#界面截图">界面截图</a> ·
    <a href="#ocr-快捷键">OCR 快捷键</a> ·
    <a href="#安装与构建">安装与构建</a>
  </p>

  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../assets/hero-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="../assets/hero-light.png" />
    <img src="../assets/hero-dark.png" width="100%" alt="Win PrintScreen Enhance" />
  </picture>
</div>

<br />

## 简介

按下 `Print Screen`，将鼠标指针移到目标窗口上。单击即可截取整个窗口，拖动则只截取选定区域。使用 **Win PrintScreen Enhance** 无需预先切换模式。

可以直接在截图上模糊文字、添加标注，也可以将图片发送到 **Snipping Tool** 继续编辑，或在 **Video Trim** 中裁剪录屏。

免费开源，使用 Rust 编写。单个便携式 EXE 文件约 13 MB，内置离线 OCR。 [下载](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe)

## 主要功能

- **智能选择（Smart Select）**：发光边框会标出指针下的窗口。滚动滚轮可选择内部面板，拖动可自定义范围。截图和录屏均支持。
- **OCR 文字模糊**：分享账户页面前，如需隐藏邮箱地址，请先启用 OCR 再截图。在 **Auto text blur** 模式下拖选区域，程序会针对检测到的文字和数字进行模糊处理，而非覆盖整片区域内的图片和图标。分享前请检查结果，按住鼠标右键拖动即可用画笔处理遗漏的文字。
- **多窗口合并截图**：在智能选择或窗口模式下，按住 Ctrl 依次单击各窗口，再按 Enter。例如，可以同时截取错误提示和设置窗口，其余背景保持透明。
- **圆角与阴影**：清除窗口圆角处残留的背景，选择白色或透明背景，并决定是否保留阴影。
- **快速标注**：画圈、画框、徒手绘制，或从需要说明的位置拖出气泡注释。可直接从模糊工具栏打开。
- **MP4 录屏**：用 Smart Select 按窗口选择录制区域。可单独或同时录制系统声音和麦克风，切换指针显示，并随时暂停。
- **实用工具**：使用放大镜获取 HEX 色值，为各模式分配快捷键，设置自动保存时的文件命名规则。

**提示**：对同一段文字最多可重复涂抹 **5 次**以增强模糊效果。在 **Manual text blur** 模式下调整画笔大小。在 **设置 → OCR** 中可按单词或文本块处理，选择平滑模糊或马赛克（4、8、12、16 像素）。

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

## OCR 快捷键

| 操作 | 效果 |
| --- | --- |
| **Unblur text** | 完成编辑前，用画笔涂抹已模糊的区域即可恢复原始像素 |
| **Blur image** | 遮盖任意区域。**Frame** 用于拖出矩形，**Brush** 用于自由涂抹。**Unblur image** 可恢复图片，已模糊的文字保持不变 |
| 按住右键拖动 | 临时使用画笔，松开后恢复原模式 |
| `Shift` + 在 Auto text blur 模式下拖动 | 遮盖整个区域，包括图片和图标 |
| `Ctrl+Z` / `Ctrl+Shift+Z` | 撤销 / 重做 |
| `Enter` / `Esc` | 完成 / 取消 |

## 安装与构建

### 1. 便携版（推荐）

1. 下载: [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) · [GitHub Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest)
2. 直接运行文件，无需安装或管理员权限。

### 2. 从源码构建

环境要求: Windows 11 (x64) + [Rust (`stable-x86_64-pc-windows-msvc`)](https://rustup.rs/)

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

# Rust 1.94+
cargo test --locked
cargo build --release --locked --bin WinPrintScreenEnhance
```

Cargo 输出: `target/release/WinPrintScreenEnhance.exe` (`CARGO_TARGET_DIR` → `$CARGO_TARGET_DIR/release/`).

- 正式版: `dist/WinPrintScreenEnhance.exe` + `dist/SHA256SUMS.txt`
- 测试版: `dist/test/<build>/WinPrintScreenEnhance.exe`
- [PowerShell · Dropbox](../ARCHITECTURE.md#ss-workspace)

<details>
<summary><b>命令行参数与本地存储位置</b></summary>

- **无参数**: 打开设置窗口；若已启用最小化启动，则在后台运行。
- `--startup` / `--tray` / `--silent`: 直接启动到系统托盘。
- `--capture` / `-c`: 直接打开截图界面。

**本地存储（无后台遥测）**

- JSON 配置: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\config.json`
- 注册表配置: `HKCU\Software\PitroyTech\WinPrintScreenEnhance`
- 通知缩略图缓存: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\Cache`
- Windows 启动项（仅启用时创建）: `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\WinPrintScreenEnhance`
- 架构与更新日志: [`CHANGELOG.md`](../CHANGELOG.md) · [`FEATURE_MAP.md`](FEATURE_MAP.md) · [`UI_FLOW_STATE_GRAPH.md`](UI_FLOW_STATE_GRAPH.md)

</details>

## 开源协议

基于 [MIT License](../LICENSE) 免费开源。Copyright (c) 2026 PitroyTech.

[PP-OCRv6 Tiny + PP-OCRv5 VI Synth · Apache 2.0](../assets/OCR_MODELS.md)
