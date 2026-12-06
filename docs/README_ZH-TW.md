<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>升級 Windows 11 內建截圖與螢幕錄影工具：更快、更聰明，同時完整保留系統預設簡潔高效的流程與最熟悉的原生介面。</b></p>

  <p>
    <a href="../README.md">English</a> ·
    <a href="README_VI.md">Tiếng Việt</a> ·
    <a href="README_ZH-CN.md">简体中文</a> ·
    <b>繁體中文</b> ·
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

## 簡介

Windows 11 內建工具的後製體驗其實非常優秀（**Snipping Tool** 的 OCR 文字辨識精準、**Video Trim** 剪輯影片快速直覺，基礎標註也相當順手），唯一的缺點是缺少智慧物件選取、多視窗合併截圖，以及讓使用者自由調整的進階設定。

**Win PrintScreen Enhance** 一次解決上述所有痛點，並完整保留 Windows 原本就很好用的後製流程。

軟體以 Rust 開發，極度輕量（單檔約 `1.4 MB`，免安裝、零背景連線），反應迅速（`< 5 ms`）且穩定可靠，完全可以取代 Windows 11 原生的截圖與螢幕錄影入口。

## 核心升級

- **智慧選取（截圖與錄影通用）：** 滑鼠移到哪就自動抓準視窗——單擊選視窗、滾輪縮小至內部子區域、按住拖曳框選自由範圍，無需事先切換模式。
- **`Ctrl + 單擊` 多視窗合併截圖：** 按住 `Ctrl` 點選多個視窗後按 `Enter`，視窗以外的多餘背景自動轉為 100% 透明。
- **圓角視窗自動去背：** 自動清除 Windows 11 圓角視窗四角的深色背景（轉為透明或白底），可選保留或移除陰影。
- **內建硬體 MP4 螢幕錄影：** H.264/AAC 硬體編碼（支援系統聲音 + 麥克風、零音畫偏移暫停、顯示/隱藏滑鼠游標）；結束後自動存至 `Videos\Screen Recordings`、複製剪貼簿並直接開啟 **Video Trim**。
- **恰到好處的自訂選項：** 6 組模式獨立快捷鍵（管理員視窗上同樣有效）、`#HEX` 取色器、4 種防覆蓋檔名格式、截圖與錄影獨立邊框顏色/虛線/發光，暫停或關閉立即歸還系統預設快捷鍵。

## 實際介面

<table>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-2.png" alt="Capture" /><br />
      <sub><b>擷取設定：智慧選取、圓角去背與視窗陰影</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-3.png" alt="After capture" /><br />
      <sub><b>擷取後：系統通知、檔名格式與儲存資料夾</b></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-1.png" alt="Shortcuts" /><br />
      <sub><b>快捷鍵：系統按鍵與 6 組獨立快捷鍵</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-4.png" alt="Appearance" /><br />
      <sub><b>外觀：淺色/深色同步與 4 種工具列樣式</b></sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="../image/wpe-eng-5.png" width="52%" alt="General" /><br />
      <sub><b>一般：顯示語言、系統匣與設定檔儲存位置</b></sub>
    </td>
  </tr>
</table>

## 下載與編譯

前往 [Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest) 下載 [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) 直接執行即可。

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

cargo test
cargo build --release --bin WinPrintScreenEnhance
```

## 授權條款

採用 [MIT License](../LICENSE) 免費開源。Copyright (c) 2026 PitroyTech.
