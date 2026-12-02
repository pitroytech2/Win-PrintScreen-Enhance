<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>基于 Rust 打造的轻量级原生 Windows 11 截图增强工具：补齐智能选区（单击截窗口、拖拽截区域）与实用增强特性，让系统自带截图更好用。</b></p>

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
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest"><img src="https://img.shields.io/badge/Release-v0.9.3-107C10?style=flat-square&logo=github" alt="Release v0.9.3" /></a>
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
    <img src="../assets/hero-dark.png" width="100%" alt="Win PrintScreen Enhance" />
  </picture>
</div>

<br />

## 开发初衷

过去几年在日常工作中截过数以万计的屏幕截图，也用遍了市面上几乎所有主流的免费与付费截图软件。因为实在厌倦了 Windows 自带截图在唤起时的笨拙操作，我用 Rust 写了 **Win PrintScreen Enhance**，只把真正高频好用的功能提炼进来。

软件体积极小，手感与 Windows 11 原生应用完全一致，同时补上了系统自带截图一直缺失的核心能力：**智能选区（Smart Select）**。按下截图键即可直接操作，程序会自动判断你的意图：**单击左键**直接截取窗口，**按住左键拖动**直接框选任意区域，无需提前切换模式。

为什么保留和系统原版一致的风格？因为 Windows 11 自带截图只是在“按下截图时”不够聪明，而**截图完成之后其实已经非常出色**，无论是精准的文字识别（OCR）还是清爽的基础标注都足够好用。因此 **Win PrintScreen Enhance** 完整保留了系统原生的截后体验，专注于用智能选区与实用特性把截图这一步做到极致，正如软件名字所表达的那样。

> [!TIP]
> 软件完全免费、开源（MIT）、无广告且 100% 离线运行。整个程序只有一个约 `1.2 MB` 的便携式 `WinPrintScreenEnhance.exe`，下载即可直接运行，无需安装。

## 智能选区（Smart Select）

本工具最核心的功能是**智能选区**。按下 `PrintScreen` 或 `Win + Shift + S` 后，无需提前切换模式即可直接在屏幕上操作：

- 鼠标移到哪里，选框就会按显示层级自动吸附最顶层的可见窗口。单击左键即可直接截取该窗口。
- 滚动鼠标滚轮可将选框缩小至窗口内部的内容区或子面板；反向滚动则恢复到父窗口。
- 如果想自由框选任意矩形区域，只需在任意位置按住左键并拖动即可直接转为矩形框选。
- 截取 Windows 11 圆角窗口时，程序会自动去除四个圆角外的黑色残留背景并转为透明背景（或白色背景），同时支持选择保留或去除窗口阴影。

## 其他功能

- 按键后 `5 ms` 内立即打开截图层；截图后立刻弹出系统原生通知，点击即可在 Snipping Tool 中进行 OCR 文字提取、涂鸦标注或裁剪。
- 顶部工具栏可直接切换至 Windows 原生屏幕录像模式，来回切换截图与录屏时完整保留已选区域。
- 支持为每种模式单独绑定快捷键：智能选区、矩形、窗口、全屏、自由形状与屏幕录制。即使当前焦点位于管理员权限（Admin）窗口也能正常触发。
- 选定区域后提供两种流程：松开鼠标直接复制到剪贴板，或复制到剪贴板的同时保留 8 控制点边框以便微调。
- 内置 4 套选区后工具栏样式，支持记忆上次工具栏拖动位置。
- 内置带像素放大镜的 `#HEX` 屏幕取色器。
- 支持自动保存 PNG 文件，提供 4 种防覆盖命名格式：日期加重复序号（`2026-12-02.png`、`2026-12-02 (2).png`）、完整日期时间（`2026-12-02_14-30-05.png`）、`Screenshot + 日期时间` 或连续编号（`Screenshot (1).png`）。
- 自动跟随 Windows 浅色 / 深色主题。
- 安静常驻系统托盘（内存占用仅 `~8 - 14 MB`），启动不转圈，退出时自动将所有系统快捷键归还给 Windows。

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
