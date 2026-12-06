<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Windows 11 標準のスクリーンショット＆画面録画をより速くスマートに強化。標準のシンプルで効率的な操作フローと使い慣れたネイティブ UI はそのまま維持します。</b></p>

  <p>
    <a href="../README.md">English</a> ·
    <a href="README_VI.md">Tiếng Việt</a> ·
    <a href="README_ZH-CN.md">简体中文</a> ·
    <a href="README_ZH-TW.md">繁體中文</a> ·
    <b>日本語</b> ·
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

## はじめに

Windows 11 標準ツールは撮影・録画後の処理がとても優秀です（**Snipping Tool** の高精度な OCR 文字認識、素早く切れる **Video Trim**、シンプルで扱いやすい基本編集）。唯一の弱点は、スマートな対象認識や複数ウィンドウの同時撮影、自分好みに調整できる設定項目が足りないことです。

**Win PrintScreen Enhance** はそれらの不足をすべて解消しつつ、Windows 標準の優れた後処理フローをそのまま活かします。

Rust で書かれた超軽量設計（約 `1.4 MB` の単一ファイル、インストール不要・バックグラウンド通信ゼロ）で高速かつ安定して動作し、Windows 11 標準のスクリーンショット＆画面録画ツールをそのまま置き換えられます。

## 主な強化ポイント

- **スマート選択（写真・録画の両対応）：** カーソルを合わせるだけでウィンドウを自動認識。1 クリックでウィンドウ選択、ホイール回転で内部パネルの絞り込み、ドラッグで自由範囲選択がモード切り替えなしで行えます。
- **`Ctrl + クリック` で複数ウィンドウ撮影：** `Ctrl` を押しながら複数のウィンドウを選んで `Enter` を押すだけで、ウィンドウ以外の余白を自動で 100% 透明化します。
- **角丸ウィンドウの自動透過：** Windows 11 の角丸四隅に残る暗い背景を自動で透過（または白背景）に処理し、影の有無も選べます。
- **MP4 画面録画を内蔵：** ハードウェア H.264/AAC 録画（システム音声＋マイク、音ズレなしの一時停止、カーソル表示切り替え）。停止すると `Videos\Screen Recordings` へ保存・クリップボードコピーされ、そのまま **Video Trim** が開きます。
- **過不足ない実用機能：** モード別の 6 つのショートカット（管理者ウィンドウ上でも有効）、`#HEX` カラーピッカー、4 種類の保存名形式、写真・録画別の枠線色／破線／グロー設定、一時停止・終了時の標準キー即時復元。

## スクリーンショット

<table>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-2.png" alt="Capture" /><br />
      <sub><b>キャプチャ：スマート選択・角丸透過・ウィンドウの影</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-3.png" alt="After capture" /><br />
      <sub><b>撮影後：通知・ファイル名形式・保存先フォルダー</b></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-1.png" alt="Shortcuts" /><br />
      <sub><b>ショートカット：システムキーとモード別設定</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-4.png" alt="Appearance" /><br />
      <sub><b>外観：ライト / ダーク連動と 4 種類のツールバー</b></sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="../image/wpe-eng-5.png" width="52%" alt="General" /><br />
      <sub><b>全般：表示言語・システムトレイ・設定の保存先</b></sub>
    </td>
  </tr>
</table>

## ダウンロードとビルド

[Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest) から [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) をダウンロードしてそのまま実行してください。

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

cargo test
cargo build --release --bin WinPrintScreenEnhance
```

## ライセンス

[MIT License](../LICENSE) のもとで無料公開されています。Copyright (c) 2026 PitroyTech.
