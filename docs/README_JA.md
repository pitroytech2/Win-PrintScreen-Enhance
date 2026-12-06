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

長年の業務で何万回ものスクリーンショット撮影と画面録画を行い、数多くの無料・有料キャプチャツールを試してきた経験から、**Windows 11 標準のシンプルで効率的な操作フローと使い慣れた UI はそのまま維持しつつ、スクリーンショットと画面録画をより速くスマートに強化する**ために Rust で **Win PrintScreen Enhance** を開発しました。

`PrintScreen` または `Win + Shift + S` を押すと `5 ms` 未満で画面が開き、写真と録画の両方で**スマート選択（Smart Select）**が使えます。モードを事前に切り替えることなく、**左クリック 1 回**でウィンドウを選択、**`Ctrl` を押しながらクリック**で複数ウィンドウを同時に選択（外側の背景は自動透過）、**左ボタンドラッグ**で自由な範囲を指定できます。

撮影・録画が完了した後は、Windows 11 標準の優れた編集ツールへそのまま繋がります。スクリーンショットはクリップボードへのコピーと `Pictures\Screenshots` への保存に加えて **Snipping Tool**（高精度 OCR 文字抽出・注釈）で開け、画面録画はハードウェア `.mp4` で `Videos\Screen Recordings` に保存・クリップボードコピーされ、Windows 標準の**動画トリミング（Video Trim）**エディターが自動で開きます。

> [!TIP]
> 完全無料・オープンソース（MIT）・広告なし・バックグラウンド通信ゼロです。約 `1.4 MB` の単一ファイル `WinPrintScreenEnhance.exe` のみで、インストール不要ですぐに使えます。

## スマート選択（Smart Select）

**スマート選択**は**スクリーンショット `[📷]`** と**画面録画 `[🎥]`** の両方に対応しており、選択範囲を保ったまま瞬時に切り替えられます。

- カーソルを動かすと、その位置にある最前面のウィンドウを自動認識し、左クリック 1 回で撮影（または録画範囲に設定）できます。
- **`Ctrl` + 左クリック**（スマート選択・ウィンドウ撮影モード時）で**複数のウィンドウを同時に選択**（`#1`、`#2`…）できます。`Ctrl` を離して確認し `Enter` を押すと、ウィンドウ同士の重なりはそのまま残し、選択したウィンドウ以外の背景を **100% 透明**にして出力します。
- マウスホイールを回すとウィンドウ内部の領域や子パネルへ絞り込め、逆回転で親ウィンドウに戻ります。
- 任意の場所で左ボタンを押してドラッグすれば、そのまま矩形範囲の選択になります。
- Windows 11 の角丸ウィンドウ撮影時、四隅の暗い背景を自動で透過（または白背景）に処理し、影の有無も選べます。

## 主な強化ポイント

- **`5 ms` 未満の即時起動＆ネイティブ通知：** 撮影・録画直後にプレビュー付きの Windows 11 通知を表示し、ワンクリックで Snipping Tool（OCR・書き込み）や動画トリミング画面を開けます。
- **ハードウェア MP4 画面録画：** Media Foundation と WASAPI により `30 FPS` H.264 映像＋`48 kHz` ステレオ AAC 音声を録画。システム音声とマイクのリアルタイム切り替え、音ズレなしの一時停止／再開、マウスカーソル表示のオン／オフに対応し、フローティング操作バーは録画映像に映り込みません。
- **写真と動画の個別保存先＆後処理：** 画像は `Pictures\Screenshots`、動画は `Videos\Screen Recordings` に分けて保存（4 種類の重複防止ファイル名形式）。スクリーンショットで Snipping Tool 自動起動をオフにしていても、録画後は自動で **Video Trim** を開けます。
- **モード別ショートカット＆複数ウィンドウ切り替え：** 6 つの撮影・録画モードごとに独立したショートカットを設定可能（管理者権限ウィンドウ上でも動作）。「ショートカット」タブから `Ctrl + クリック` 複数ウィンドウ選択のオン／オフも切り替えられます。
- **枠線スタイル＆ `#HEX` カラーピッカー：** 写真用（`#0078D4`）と録画用（`#F43F5E`）の枠線色を個別に設定でき、実線／破線と発光グロー（既定 `40%`）を共有。4 種類の撮影後ツールバーとピクセル拡大鏡付き `#HEX` スポイトを内蔵。
- **軽量設計＆標準キーの完全復元：** システムトレイ常駐時は約 `8 - 14 MB` RAM（`^` 隠れインジケーターへの格納設定を維持）。ポータブル `.exe` を別フォルダーへ移動してもスタートアップ登録パスを自動更新し、一時停止や終了時には `PrintScreen` / `Win + Shift + S` を即座に Windows 標準へ戻します。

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
