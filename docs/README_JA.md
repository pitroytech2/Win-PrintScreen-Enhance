<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Rust 製の超軽量な Windows 11 標準スクリーンショット強化ツール：スマート選択（クリックでウィンドウ、ドラッグで範囲指定）と実用的な機能を追加し、標準ツールをさらに使いやすくします。</b></p>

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

## 開発のきっかけ

長年の仕事で何万枚ものスクリーンショットを撮り続け、有名な有料・無料のキャプチャソフトをほぼすべて試してきた結果、Windows 標準の撮影手順の不便さに我慢できなくなり、本当に役立つ要素だけを厳選して Rust で **Win PrintScreen Enhance** を作りました。

アプリは非常に軽量で Windows 11 標準ツールそのままの自然な操作感を保ちながら、標準機能に欠けている決定的な機能である**スマート選択（Smart Select）**を追加しています。キャプチャキーを押すだけで、ウィンドウを撮りたいのか範囲を切り取りたいのかを自動判別します。**左クリック 1 回**でウィンドウを撮影でき、**左ボタンを押してドラッグ**すればそのまま自由な範囲選択になります。

標準ツールに近い設計にしている理由はシンプルです。今の Windows 11 標準ツールは「撮影する瞬間」だけが不便なだけで、**撮影後の機能はとても優秀**だからです（高精度な OCR 文字認識やシンプルで使いやすい基本編集）。そのため **Win PrintScreen Enhance** は Windows 標準の撮影後体験をそのまま活かし、名前の通りスマート選択と実用的な機能で撮影体験そのものを強化しています。

> [!TIP]
> 完全無料・オープンソース（MIT）・広告なし・100% オフライン動作です。約 `1.2 MB` の単一ファイル `WinPrintScreenEnhance.exe` のみで、インストール不要ですぐに使えます。

## スマート選択（Smart Select）

最大の特徴は**スマート選択**モードです。`PrintScreen` または `Win + Shift + S` を押したら、事前にモードを選ぶことなく画面上でそのまま操作できます。

- カーソルを動かすと、その位置にある最前面のウィンドウを自動認識します。左クリック 1 回でそのウィンドウを即座に撮影します。
- マウスホイールを回すと、ウィンドウ内部のコンテンツ領域や子パネルへ選択枠を絞り込めます。逆方向に回すと親ウィンドウへ戻ります。
- ウィンドウ全体ではなく任意の矩形範囲を切り取りたい場合は、そのまま左ボタンを押してドラッグするだけで矩形選択に切り替わります。
- Windows 11 の角丸ウィンドウを撮影する際、四隅に残る黒い背景を自動で透過（または白背景）に処理し、ウィンドウの影を残すか消すかも選択できます。

## その他の機能

- キー押下から `5 ms` 未満でキャプチャ画面を表示。撮影直後に Windows ネイティブ通知を表示し、ワンクリックで Snipping Tool（OCR 文字抽出・書き込み・トリミング）を開けます。
- 上部バーから Windows 標準の画面録画モードへ直接切り替え可能。写真と録画を行き来しても選択範囲を維持します。
- 6 つのモード（スマート選択、矩形、ウィンドウ、全画面、フリーフォーム、画面録画）ごとに個別のショートカットキーを設定可能。管理者権限（Admin）のウィンドウ上でも確実に反応します。
- 範囲選択後の動作を 2 通りから選択可能：そのままクリップボードへコピー、またはコピーしつつ 8 つのハンドルで範囲を微調整。
- 4 種類の撮影後ツールバースタイルと、ツールバー位置の記憶オプションを搭載。
- ピクセル拡大鏡付きの `#HEX` カラーピッカーを内蔵。
- 重複上書きを防ぐ 4 種類の PNG 自動保存ファイル名形式に対応：日付＋重複時連番（`2026-12-02.png`、`2026-12-02 (2).png`）、日時秒フル表記（`2026-12-02_14-30-05.png`）、`Screenshot + 日時`、連番（`Screenshot (1).png`）。
- Windows のライト / ダークモードに自動連動。
- システムトレイに常駐（メモリ約 `8 - 14 MB`）し、終了時にはすべての標準ショートカットキーを Windows に自動で戻します。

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
