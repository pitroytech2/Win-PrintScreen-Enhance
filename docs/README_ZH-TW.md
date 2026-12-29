<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>按一下擷取視窗，拖曳選取範圍。在 Windows 11 上模糊文字、加入註解及錄製螢幕。</b></p>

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
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11 x64" />
    <img src="https://img.shields.io/badge/Core-Rust%20Win32%20%2F%20DWM-CE422B?style=flat-square&logo=rust&logoColor=white" alt="Rust Win32" />
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-MIT-64748B?style=flat-square" alt="MIT License" /></a>
  </p>

  <br />

  <p>
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe">
      <img src="../assets/download-en.svg" height="52" alt="下載 WinPrintScreenEnhance.exe" />
    </a>
    <br />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest">最新版本</a> ·
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/SHA256SUMS.txt">SHA-256</a>
  </p>

  <br />

  <p>
    <a href="#簡介">簡介</a> ·
    <a href="#主要功能">主要功能</a> ·
    <a href="#實際介面">實際介面</a> ·
    <a href="#ocr-快速鍵">OCR 快速鍵</a> ·
    <a href="#安裝與建置">安裝與建置</a>
  </p>

  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../assets/hero-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="../assets/hero-light.png" />
    <img src="../assets/hero-dark.png" width="100%" alt="Win PrintScreen Enhance" />
  </picture>
</div>

<br />

## 簡介

按下 `Print Screen`，將滑鼠指標移到目標視窗。按一下即可擷取整個視窗，拖曳則只擷取選取的範圍。使用 **Win PrintScreen Enhance** 不必事先切換模式。

您可以直接在截圖上模糊文字及加入註解，也可以將圖片送至 **Snipping Tool** 繼續編輯，或在 **Video Trim** 中修剪錄影。

免費且開放原始碼，以 Rust 撰寫。單一可攜式 EXE 檔案約 13 MB，內建離線 OCR。 [下載](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe)

## 主要功能

- **智慧選取（Smart Select）**：發光外框會標示指標下的視窗。捲動滑鼠滾輪可選取內部窗格，拖曳可自訂範圍。螢幕擷取與錄影皆適用。
- **OCR 文字模糊**：分享帳戶頁面時，若要隱藏電子郵件地址，請先啟用 OCR 再擷取畫面。在 **Auto text blur** 模式下拖曳選取範圍，程式會針對偵測到的文字和數字進行模糊處理，而非覆蓋範圍內的所有圖片與圖示。分享前請檢查結果，按住滑鼠右鍵拖曳即可用筆刷處理遺漏的文字。
- **一次擷取多個視窗**：在智慧選取或視窗模式下，按住 Ctrl 依序點選各視窗，再按 Enter。例如，可將錯誤訊息和設定視窗擷取到同一張圖片，其餘背景保持透明。
- **圓角與陰影**：清除視窗圓角處殘留的背景，選擇白色或透明背景，並決定是否保留陰影。
- **快速註解**：畫圈、加框、徒手繪圖，或從要說明的位置拖曳出對話泡泡。可直接從模糊工具列開啟。
- **MP4 螢幕錄影**：用 Smart Select 依視窗選取錄影範圍。可單獨或同時錄製系統音效和麥克風，切換指標顯示並隨時暫停。
- **實用工具**：使用放大鏡取得 HEX 色碼，為各模式設定快速鍵，選擇自動儲存時的檔名格式。

**提示**：同一段文字最多可重複塗抹 **5 次**，以加強模糊效果。在 **Manual text blur** 模式下調整筆刷大小。在 **設定 → OCR** 中可依單字或文字區塊處理，選擇平滑模糊或馬賽克（4、8、12、16 像素）。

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

## OCR 快速鍵

| 操作 | 效果 |
| --- | --- |
| **Unblur text** | 完成編輯前，用筆刷塗抹已模糊的區域即可還原原始像素 |
| **Blur image** | 遮蓋任意區域。**Frame** 用於拖曳出矩形，**Brush** 用於自由塗抹。**Unblur image** 可還原圖片，已模糊的文字維持不變 |
| 按住右鍵拖曳 | 暫時使用筆刷，放開後回到原本的模式 |
| `Shift` + 在 Auto text blur 模式下拖曳 | 遮蓋整個範圍，包含圖片與圖示 |
| `Ctrl+Z` / `Ctrl+Shift+Z` | 復原 / 重做 |
| `Enter` / `Esc` | 完成 / 取消 |

## 安裝與建置

### 1. 可攜版（建議）

1. 下載: [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) · [GitHub Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest)
2. 直接執行檔案，不需安裝或系統管理員權限。

### 2. 從原始碼建置

環境需求: Windows 11 (x64) + [Rust (`stable-x86_64-pc-windows-msvc`)](https://rustup.rs/)

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

# Rust 1.94+
cargo test --locked
cargo build --release --locked --bin WinPrintScreenEnhance
```

Cargo 輸出: `target/release/WinPrintScreenEnhance.exe` (`CARGO_TARGET_DIR` → `$CARGO_TARGET_DIR/release/`).

- 正式版: `dist/WinPrintScreenEnhance.exe` + `dist/SHA256SUMS.txt`
- 測試版: `dist/test/<build>/WinPrintScreenEnhance.exe`
- [PowerShell · Dropbox](../ARCHITECTURE.md#ss-workspace)

<details>
<summary><b>命令列參數與本機儲存位置</b></summary>

- **不帶參數**: 開啟設定視窗；若已啟用最小化啟動，則在背景執行。
- `--startup` / `--tray` / `--silent`: 直接啟動至系統匣。
- `--capture` / `-c`: 直接開啟擷取介面。

**本機儲存（無背景遙測）**

- JSON 設定: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\config.json`
- 登錄設定: `HKCU\Software\PitroyTech\WinPrintScreenEnhance`
- 通知縮圖快取: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\Cache`
- Windows 啟動項目（僅在啟用時建立）: `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\WinPrintScreenEnhance`
- 架構與變更記錄: [`CHANGELOG.md`](../CHANGELOG.md) · [`FEATURE_MAP.md`](FEATURE_MAP.md) · [`UI_FLOW_STATE_GRAPH.md`](UI_FLOW_STATE_GRAPH.md)

</details>

## 授權條款

採用 [MIT License](../LICENSE) 免費開源。Copyright (c) 2026 PitroyTech.

[PP-OCRv6 Tiny + PP-OCRv5 VI Synth · Apache 2.0](../assets/OCR_MODELS.md)
