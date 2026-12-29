<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>クリックでウィンドウ全体を、ドラッグで指定範囲をキャプチャ。Windows 11 で文字のぼかし、注釈の追加、画面録画ができます。</b></p>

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
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11 x64" />
    <img src="https://img.shields.io/badge/Core-Rust%20Win32%20%2F%20DWM-CE422B?style=flat-square&logo=rust&logoColor=white" alt="Rust Win32" />
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-MIT-64748B?style=flat-square" alt="MIT License" /></a>
  </p>

  <br />

  <p>
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe">
      <img src="../assets/download-en.svg" height="52" alt="ダウンロード WinPrintScreenEnhance.exe" />
    </a>
    <br />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest">最新リリース</a> ·
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/SHA256SUMS.txt">SHA-256</a>
  </p>

  <br />

  <p>
    <a href="#はじめに">はじめに</a> ·
    <a href="#主な機能">主な機能</a> ·
    <a href="#スクリーンショット">スクリーンショット</a> ·
    <a href="#ocr-のショートカット">OCR のショートカット</a> ·
    <a href="#インストールとビルド">インストールとビルド</a>
  </p>

  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../assets/hero-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="../assets/hero-light.png" />
    <img src="../assets/hero-dark.png" width="100%" alt="Win PrintScreen Enhance" />
  </picture>
</div>

<br />

## はじめに

`Print Screen` キーを押し、目的のウィンドウにポインターを合わせます。全体を撮るにはクリック、一部だけを撮るにはドラッグします。**Win PrintScreen Enhance** では、あらかじめモードを切り替える必要はありません。

撮影した画像にその場でぼかしや注釈を追加できます。さらに編集する場合は、画像を **Snipping Tool** で開いたり、録画を **Video Trim** でトリミングしたりできます。

Rust 製の無料オープンソースソフトウェアです。約 13 MB のポータブル EXE ファイルにオフライン OCR を内蔵しています。 [ダウンロード](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe)

## 主な機能

- **Smart Select**：ポインターの下にあるウィンドウを光る枠で示します。ホイールで内部のパネルを選ぶことも、ドラッグで範囲を指定することもできます。静止画と録画の両方に対応します。
- **OCR で文字をぼかす**：アカウント画面のメールアドレスを隠す場合は、撮影前に OCR を有効にします。**Auto text blur** で範囲をドラッグすると、画像やアイコンを含む領域全体ではなく、検出した文字や数字をぼかします。共有前に結果を確認し、残った文字は右ドラッグでなぞってください。
- **複数のウィンドウを 1 枚に**：Smart Select またはウィンドウモードで Ctrl を押しながら各ウィンドウをクリックし、Enter で確定します。エラー画面と設定画面を一緒に撮影でき、それ以外の背景は透明になります。
- **角丸と影**：ウィンドウの四隅に残った背景を取り除きます。背景は白または透明、影はありまたはなしを選べます。
- **クイック注釈**：丸や枠、フリーハンドの線を描いたり、説明したい箇所からドラッグして吹き出しを追加したりできます。ぼかしツールバーからも開けます。
- **MP4 録画**：Smart Select で録画範囲をウィンドウに合わせます。システム音とマイクの片方または両方を録音でき、ポインターの表示切り替えや一時停止も可能です。
- **便利なツール**：拡大鏡で HEX カラーを取得し、モード別のショートカットや自動保存時のファイル名を設定できます。

**ヒント**：同じ文字を最大 **5 回** なぞると、ぼかしが強くなります。**Manual text blur** でブラシのサイズを調整できます。**設定 → OCR** では、単語単位かブロック単位かを指定し、ぼかしまたはモザイク（4、8、12、16 px）を選べます。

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

## OCR のショートカット

| 操作 | 結果 |
| --- | --- |
| **Unblur text** | 編集を完了する前に、ぼかした部分をブラシでなぞると元の画像に戻ります |
| **Blur image** | 好きな部分を隠せます。**Frame** は四角形をドラッグ、**Brush** は自由に塗ります。**Unblur image** で元に戻しても、ぼかした文字はそのまま残ります |
| 右ドラッグ | 一時的にブラシを使用し、ボタンを離すと元のモードに戻る |
| `Shift` + Auto text blur でドラッグ | 画像やアイコンを含む範囲全体を隠す |
| `Ctrl+Z` / `Ctrl+Shift+Z` | 元に戻す / やり直す |
| `Enter` / `Esc` | 完了 / キャンセル |

## インストールとビルド

### 1. ポータブル版（推奨）

1. ダウンロード: [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) · [GitHub Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest)
2. ファイルを直接実行します。インストールや管理者権限は不要です。

### 2. ソースからビルド

必要な環境: Windows 11 (x64) + [Rust (`stable-x86_64-pc-windows-msvc`)](https://rustup.rs/)

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

# Rust 1.94+
cargo test --locked
cargo build --release --locked --bin WinPrintScreenEnhance
```

Cargo の出力: `target/release/WinPrintScreenEnhance.exe` (`CARGO_TARGET_DIR` → `$CARGO_TARGET_DIR/release/`).

- 公開版: `dist/WinPrintScreenEnhance.exe` + `dist/SHA256SUMS.txt`
- テスト版: `dist/test/<build>/WinPrintScreenEnhance.exe`
- [PowerShell · Dropbox](../ARCHITECTURE.md#ss-workspace)

<details>
<summary><b>コマンドラインオプションと保存先</b></summary>

- **引数なし**: 設定画面を開きます。最小化起動が有効な場合は非表示で起動します。
- `--startup` / `--tray` / `--silent`: 通知領域で起動します。
- `--capture` / `-c`: キャプチャ画面を直接開きます。

**ローカル保存先（バックグラウンドでのテレメトリ送信なし）**

- JSON 設定: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\config.json`
- レジストリ設定: `HKCU\Software\PitroyTech\WinPrintScreenEnhance`
- 通知サムネイルのキャッシュ: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\Cache`
- Windows 起動時の自動実行（有効時のみ）: `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\WinPrintScreenEnhance`
- 構成と変更履歴: [`CHANGELOG.md`](../CHANGELOG.md) · [`FEATURE_MAP.md`](FEATURE_MAP.md) · [`UI_FLOW_STATE_GRAPH.md`](UI_FLOW_STATE_GRAPH.md)

</details>

## ライセンス

[MIT License](../LICENSE) のもとで無料公開されています。Copyright (c) 2026 PitroyTech.

[PP-OCRv6 Tiny + PP-OCRv5 VI Synth · Apache 2.0](../assets/OCR_MODELS.md)
