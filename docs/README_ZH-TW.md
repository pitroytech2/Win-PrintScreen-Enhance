<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>以 Rust 打造的輕量級原生 Windows 11 截圖增強工具：補齊智慧選取（單擊截視窗、拖曳截區域）與實用進階功能，讓系統內建截圖更好用。</b></p>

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

## 開發初衷

過去幾年因工作需求擷取過上萬張螢幕截圖，也幾乎用遍了市面上知名的免費與付費截圖軟體。因為實在厭倦了 Windows 預設截圖在按下擷取時的笨拙流程，我用 Rust 開發了 **Win PrintScreen Enhance**，將各家最實用的精華濃縮進來。

軟體極度輕量，操作感與 Windows 11 原生工具完全一致，並補上系統內建截圖始終缺少的關鍵能力：**智慧選取（Smart Select）**。按下截圖鍵即可直接操作，程式會自動判斷你的需求：**單擊左鍵**立即擷取視窗，**按住左鍵並拖曳**即可框選自訂區域，不必事先切換模式。

為什麼刻意貼近系統內建工具？因為 Windows 11 原版截圖只有在「準備擷取時」不夠順手，而**截圖完成之後其實非常優秀**，內建的文字辨識（OCR）相當精準，基礎編輯也乾淨俐落。因此 **Win PrintScreen Enhance** 完整保留 Windows 原生的截後體驗，專注以智慧選取和實用功能強化擷取當下的體驗，正如軟體名稱所示。

> [!TIP]
> 軟體完全免費、開源（MIT）、無廣告且 100% 離線執行。整個程式只有一個約 `1.2 MB` 的免安裝 `WinPrintScreenEnhance.exe`，下載即可直接執行。

## 智慧選取（Smart Select）

最強大的核心功能是**智慧選取**。按下 `PrintScreen` 或 `Win + Shift + S` 後，無需事先選擇模式即可直接在畫面上操作：

- 滑鼠移到哪裡，邊框就會自動抓準該位置最上層的可見視窗。單擊左鍵一下即可立即擷取該視窗。
- 滾動滑鼠滾輪可將選取框縮小至視窗內部內容區或子區域；反向滾動則回到上層父視窗。
- 若想自行框選矩形範圍，只需在任意位置按住左鍵並拖曳，即可立即切換為矩形擷取。
- 擷取 Windows 11 圓角視窗時，程式會自動清除四個角落多餘的黑色背景並轉為透明背景（或白色背景），並可選擇保留或移除視窗陰影。

## 其他功能

- 按鍵後 `5 ms` 內開啟擷取畫面；擷取後立即顯示 Windows 原生通知，點擊即可直接在 Snipping Tool 中執行 OCR 文字擷取、畫筆標註或裁切。
- 頂部工具列可直接切換至 Windows 原生螢幕錄影模式，在截圖與錄影間切換時完整保留已選範圍。
- 支援為每種模式獨立設定快捷鍵：智慧選取、矩形、視窗、全螢幕、自由形狀與螢幕錄影。即使焦點位於系統管理員（Admin）視窗也能正常觸發。
- 選取範圍後支援兩種流程：放開滑鼠直接複製到剪貼簿，或複製到剪貼簿並保留 8 控制點邊框進行微調。
- 內建 4 種擷取後工具列樣式，支援記憶工具列位置。
- 內建附帶像素放大鏡的 `#HEX` 螢幕取色器。
- 自動儲存 PNG 檔案並支援 4 種防覆蓋命名格式：僅日期加重複序號（`2026-12-02.png`、`2026-12-02 (2).png`）、完整日期與時間（`2026-12-02_14-30-05.png`）、`Screenshot + 日期時間` 或連續編號（`Screenshot (1).png`）。
- 自動跟隨 Windows 淺色 / 深色模式。
- 常駐系統匣（記憶體僅 `~8 - 14 MB`），啟動不轉圈，關閉程式時自動將所有快捷鍵歸還給 Windows。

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
