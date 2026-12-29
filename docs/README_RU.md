<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Щёлкните по окну или выделите область мышью. Размывайте текст, добавляйте пометки и записывайте экран в Windows 11.</b></p>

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
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11 x64" />
    <img src="https://img.shields.io/badge/Core-Rust%20Win32%20%2F%20DWM-CE422B?style=flat-square&logo=rust&logoColor=white" alt="Rust Win32" />
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-MIT-64748B?style=flat-square" alt="MIT License" /></a>
  </p>

  <br />

  <p>
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe">
      <img src="../assets/download-en.svg" height="52" alt="Скачать WinPrintScreenEnhance.exe" />
    </a>
    <br />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest">Последняя версия</a> ·
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/SHA256SUMS.txt">SHA-256</a>
  </p>

  <br />

  <p>
    <a href="#о-программе">О программе</a> ·
    <a href="#основные-возможности">Основные возможности</a> ·
    <a href="#скриншоты-интерфейса">Скриншоты интерфейса</a> ·
    <a href="#сочетания-клавиш-ocr">Сочетания клавиш OCR</a> ·
    <a href="#установка-и-сборка">Установка и сборка</a>
  </p>

  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../assets/hero-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="../assets/hero-light.png" />
    <img src="../assets/hero-dark.png" width="100%" alt="Win PrintScreen Enhance" />
  </picture>
</div>

<br />

## О программе

Нажмите `Print Screen` и наведите указатель на окно. Чтобы снять его целиком, щёлкните мышью. Чтобы снять фрагмент, выделите его мышью. В **Win PrintScreen Enhance** не нужно заранее переключать режим.

Размывайте текст и добавляйте пометки прямо на снимке. Для дальнейшего редактирования откройте изображение в **Snipping Tool** или обрежьте запись в **Video Trim**.

Бесплатная программа с открытым исходным кодом на Rust. Один переносимый EXE-файл размером около 13 МБ со встроенным автономным OCR. [Скачать](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe)

## Основные возможности

- **Smart Select.** Светящаяся рамка выделяет окно под указателем. Колёсиком можно выбрать вложенную панель, а мышью — произвольную область. Работает для снимков и видео.
- **Размытие текста с помощью OCR.** Чтобы скрыть адрес электронной почты в профиле, включите OCR перед съёмкой. В режиме **Auto text blur** выделите область. Программа размывает распознанные буквы и цифры, а не всю область с изображениями и значками. Перед отправкой проверьте снимок и закрасьте пропущенный текст кистью, удерживая правую кнопку мыши.
- **Несколько окон на одном снимке.** В режиме Smart Select или захвата окна удерживайте Ctrl, выберите нужные окна и нажмите Enter. Например, можно показать сообщение об ошибке вместе с настройками. Остальной фон будет прозрачным.
- **Скруглённые углы и тени.** Уберите остатки фона в углах окна, выберите белый или прозрачный фон, сохраните или отключите тень.
- **Быстрые пометки.** Обведите деталь, нарисуйте рамку или линию от руки, протяните выноску от нужной точки. Панель доступна прямо из инструментов размытия.
- **Запись MP4.** Выберите окно с помощью Smart Select. Записывайте системный звук, микрофон или оба источника, меняйте видимость указателя и ставьте запись на паузу.
- **Дополнительные инструменты.** Определяйте HEX-код цвета с помощью лупы, задавайте сочетания клавиш для каждого режима и формат имён файлов при автосохранении.

**Совет:** для усиления размытия проведите по тексту до **пяти раз**. В режиме **Manual text blur** настройте размер кисти. В разделе **Настройки → OCR** выберите отдельные слова или блоки текста, плавное размытие или пикселизацию (4, 8, 12 или 16 пикселей).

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

## Сочетания клавиш OCR

| Действие | Результат |
| --- | --- |
| **Unblur text** | До завершения редактирования проведите кистью по размытой области, чтобы восстановить исходные пиксели |
| **Blur image** | Скрыть любую область. **Frame** — выделить прямоугольник, **Brush** — закрасить кистью. **Unblur image** возвращает изображение и не затрагивает размытый текст |
| Вести мышью с зажатой правой кнопкой | Временная кисть. Отпустите кнопку, чтобы вернуться в прежний режим. |
| `Shift` + выделение мышью в Auto text blur | Скрыть всю область, включая изображения и значки |
| `Ctrl+Z` / `Ctrl+Shift+Z` | Отменить / Повторить |
| `Enter` / `Esc` | Завершить / Отменить |

## Установка и сборка

### 1. Переносимая версия (рекомендуется)

1. Скачать: [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) · [GitHub Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest)
2. Запустите файл. Установка и права администратора не требуются.

### 2. Сборка из исходного кода

Требования: Windows 11 (x64) + [Rust (`stable-x86_64-pc-windows-msvc`)](https://rustup.rs/)

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

# Rust 1.94+
cargo test --locked
cargo build --release --locked --bin WinPrintScreenEnhance
```

Вывод Cargo: `target/release/WinPrintScreenEnhance.exe` (`CARGO_TARGET_DIR` → `$CARGO_TARGET_DIR/release/`).

- Опубликованные версии: `dist/WinPrintScreenEnhance.exe` + `dist/SHA256SUMS.txt`
- Тестовые сборки: `dist/test/<build>/WinPrintScreenEnhance.exe`
- [PowerShell · Dropbox](../ARCHITECTURE.md#ss-workspace)

<details>
<summary><b>Параметры командной строки и локальные данные</b></summary>

- **Без параметров**: Открывает настройки или запускается в фоне, если включён запуск в свёрнутом виде.
- `--startup` / `--tray` / `--silent`: Запускается в области уведомлений.
- `--capture` / `-c`: Сразу открывает интерфейс захвата.

**Локальные данные (без фоновой телеметрии)**

- Настройки JSON: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\config.json`
- Настройки реестра: `HKCU\Software\PitroyTech\WinPrintScreenEnhance`
- Кэш миниатюр уведомлений: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\Cache`
- Автозагрузка Windows (если включена): `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\WinPrintScreenEnhance`
- Архитектура и история изменений: [`CHANGELOG.md`](../CHANGELOG.md) · [`FEATURE_MAP.md`](FEATURE_MAP.md) · [`UI_FLOW_STATE_GRAPH.md`](UI_FLOW_STATE_GRAPH.md)

</details>

## Лицензия

Распространяется бесплатно по лицензии [MIT License](../LICENSE). Copyright (c) 2026 PitroyTech.

[PP-OCRv6 Tiny + PP-OCRv5 VI Synth · Apache 2.0](../assets/OCR_MODELS.md)
