<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Улучшает штатные скриншоты и запись экрана Windows 11 — быстрее и умнее при сохранении простого, эффективного сценария работы и привычного нативного интерфейса.</b></p>

  <p>
    <a href="../README.md">English</a> ·
    <a href="README_VI.md">Tiếng Việt</a> ·
    <a href="README_ZH-CN.md">简体中文</a> ·
    <a href="README_ZH-TW.md">繁體中文</a> ·
    <a href="README_JA.md">日本語</a> ·
    <a href="README_KO.md">한국어</a> ·
    <a href="README_ES.md">Español</a> ·
    <a href="README_FR.md">Français</a> ·
    <a href="README_DE.md">Deutsch</a> ·
    <a href="README_PT.md">Português</a> ·
    <b>Русский</b>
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

## О программе

Штатные средства Windows 11 отлично справляются с постобработкой (**Snipping Tool** точно распознаёт текст OCR и удобен для базовых пометок, а **Video Trim** быстро и просто обрезает видео); их единственный минус — отсутствие умного выбора объектов, захвата нескольких окон сразу и гибких настроек под себя.

**Win PrintScreen Enhance** решает все эти задачи и полностью сохраняет сильную штатную постобработку Windows.

Написанная на Rust, утилита предельно лёгкая (`~1.4 МБ` портативно, без установки и сетевых запросов), работает быстро и стабильно и способна полностью заменить стандартное средство захвата экрана Windows 11.

## Главные улучшения

- **Smart Select (для фото и видео):** Автоматически определяет окна под курсором — один клик выбирает окно, колесо мыши сужает область до внутренних панелей, а перетаскивание выделяет произвольную зону без переключения режимов.
- **Захват нескольких окон через `Ctrl + клик`:** Удерживайте `Ctrl`, отметьте нужные окна и нажмите `Enter` — весь лишний фон снаружи станет на 100 % прозрачным.
- **Чистые скруглённые углы:** Автоматически убирает 4 тёмных угла у окон Windows 11 в прозрачный (или белый) фон с выбором сохранения тени.
- **Встроенная запись экрана в MP4:** Аппаратное кодирование H.264/AAC (системный звук + микрофон, пауза без рассинхрона, показ/скрытие курсора); после остановки сохраняет в `Videos\Screen Recordings`, копирует в буфер обмена и сразу открывает **Video Trim**.
- **Практичные настройки:** 6 отдельных горячих клавиш по режимам (работают поверх окон Администратора), пипетка `#HEX`, 4 формата имён файлов, отдельные цвета рамки/пунктира/свечения для фото и видео и мгновенный возврат клавиш системе при паузе или выходе.

## Скриншоты интерфейса

<table>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-2.png" alt="Capture" /><br />
      <sub><b>Захват: Умное выделение, скруглённые углы и тень</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-3.png" alt="After capture" /><br />
      <sub><b>После захвата: Уведомления и форматы имени файла</b></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-1.png" alt="Shortcuts" /><br />
      <sub><b>Горячие клавиши: Системные и 6 отдельных клавиш</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-4.png" alt="Appearance" /><br />
      <sub><b>Оформление: Светлая / Тёмная тема и 4 панели</b></sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="../image/wpe-eng-5.png" width="52%" alt="General" /><br />
      <sub><b>Общие: Язык интерфейса, системный трей и настройки</b></sub>
    </td>
  </tr>
</table>

## Скачивание и сборка

Скачайте [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) на странице [Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest) и запустите напрямую.

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

cargo test
cargo build --release --bin WinPrintScreenEnhance
```

## Лицензия

Распространяется бесплатно по лицензии [MIT License](../LICENSE). Copyright (c) 2026 PitroyTech.
