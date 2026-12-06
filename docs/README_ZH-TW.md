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

在日常工作中擷取與錄製過數以萬計的螢幕畫面、試遍幾乎所有主流免費與付費截圖工具後，我用 Rust 開發了 **Win PrintScreen Enhance**，目標很明確：**讓 Windows 11 內建的截圖與螢幕錄影更快、更聰明，同時完整保留系統預設簡潔高效的流程與最熟悉的原生介面**。

按下 `PrintScreen` 或 `Win + Shift + S`，選取畫面在 `5 ms` 內瞬間開啟，並為**截圖與錄影**同時提供 **智慧選取（Smart Select）**：**單擊左鍵**立即擷取視窗，**按住 `Ctrl` + 單擊**可同時選取多個視窗並將外部背景自動轉為透明，**按住左鍵並拖曳**即可框選自訂區域，不必事先切換模式。

完成截圖或錄影後，無縫銜接回 Windows 11 原生好用的後製工具：截圖自動複製到剪貼簿、儲存至 `Pictures\Screenshots`，並可在 **Snipping Tool** 中執行精準文字辨識（OCR）與標註；螢幕錄影透過硬體編碼輸出 `.mp4`，複製到剪貼簿、獨立儲存至 `Videos\Screen Recordings`，並直接開啟 Windows 11 內建 **影片剪輯（Video Trim）** 編輯器。

> [!TIP]
> 完全免費、開源（MIT）、無廣告且零背景連線。整個程式只有一個約 `1.4 MB` 的免安裝 `WinPrintScreenEnhance.exe`，下載即可直接執行。

## 智慧選取（Smart Select）

**智慧選取**同時支援**截圖 `[📷]`** 與**螢幕錄影 `[🎥]`**，在兩種模式間即時切換時完整保留已選範圍：

- 滑鼠移到哪裡，邊框自動抓準該位置最上層的可見視窗。單擊左鍵即可擷取該視窗（或設為錄影區域）。
- **按住 `Ctrl` + 單擊左鍵**（智慧選取或視窗截圖模式下）可**同時選取多個視窗**（`#1`、`#2`…）；放開 `Ctrl` 確認後按 `Enter` 完成擷取——保留視窗間真實疊放順序，所選視窗以外的背景全部自動轉為 **100% 透明**。
- 滾動滑鼠滾輪可將選取框縮小至視窗內部內容區或子面板；反向滾動則回到上層父視窗。
- 在任意位置按住左鍵並拖曳，即可自由框選矩形範圍。
- 擷取 Windows 11 圓角視窗時，自動清除四個角落多餘的深色背景並轉為透明（或白色背景），並可選擇保留或移除視窗陰影。

## 核心升級重點

- **`< 5 ms` 極速啟動與原生通知：** 擷取或錄影後立即彈出 Windows 11 原生預覽通知，一鍵開啟 Snipping Tool（OCR、標註）或影片剪輯器。
- **硬體加速 MP4 螢幕錄影：** 透過 Media Foundation 與 WASAPI 錄製 `30 FPS` H.264 影片與 `48 kHz` 立體聲 AAC 音訊，支援即時切換系統聲音與麥克風、零音畫偏移暫停/繼續、自訂是否顯示滑鼠游標，懸浮控制列自動從錄影畫面中隱形。
- **截圖與錄影獨立資料夾與流程：** 截圖預設儲存於 `Pictures\Screenshots`，錄影預設儲存於 `Videos\Screen Recordings`，支援 4 種防覆蓋檔名格式；錄影結束預設自動開啟 **Video Trim**，不受截圖設定影響。
- **各模式獨立快捷鍵與多視窗開關：** 為 6 種截圖與錄影模式分別設定快捷鍵（在系統管理員視窗上同樣有效），並在「快捷鍵」分頁提供 `Ctrl + 單擊` 多視窗截圖開關。
- **自訂邊框與取色器：** 截圖（預設 `#0078D4`）與錄影（預設 `#F43F5E`）擁有獨立邊框顏色，共用實線/虛線與發光厚度滑桿（預設 `40%`），內建 4 種工具列樣式與 `#HEX` 像素放大取色器。
- **輕量純淨與快捷鍵無損歸還：** 常駐系統匣僅占 `~8 - 14 MB` 記憶體（尊重拖入 `^` 隱藏區的設定），搬移免安裝 `.exe` 後自動更新開機啟動路徑，內建手動 SHA-256 驗證更新，暫停或結束時 100% 將系統預設快捷鍵歸還給 Windows。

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
