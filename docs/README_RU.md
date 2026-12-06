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

Сделав за годы работы десятки тысяч скриншотов и записей экрана и перепробовав почти все популярные платные и бесплатные утилиты, я написал **Win PrintScreen Enhance** на Rust с чёткой задачей: **сделать штатные скриншоты и запись экрана Windows 11 быстрее и умнее, полностью сохранив простой, эффективный сценарий работы и привычный нативный интерфейс**.

По нажатию `PrintScreen` или `Win + Shift + S` экран захвата открывается менее чем за `5 мс`, а **Умное выделение (Smart Select)** работает и для фото, и для видео: **один клик левой кнопкой** захватывает окно, **удержание `Ctrl` + клик** выделяет сразу несколько окон с прозрачным фоном вокруг них, а **зажатие и перетаскивание** позволяет выбрать произвольную область без предварительного переключения режимов.

После завершения всё сразу передаётся в удобные встроенные инструменты Windows 11: скриншоты копируются в буфер обмена, сохраняются в `Pictures\Screenshots` и открываются в **Snipping Tool** (точное распознавание текста OCR и пометки), а видео кодируется аппаратно в `.mp4`, копируется в буфер обмена, сохраняется в `Videos\Screen Recordings` и сразу открывается во встроенном редакторе **обрезки видео (Video Trim)** Windows 11.

> [!TIP]
> Полностью бесплатно, с открытым исходным кодом (MIT), без рекламы и фоновых сетевых запросов. Вся программа — один портативный файл `WinPrintScreenEnhance.exe` размером около `1.4 МБ`, работающий сразу без установки.

## Умное выделение (Smart Select)

**Smart Select** работает как в режиме **Скриншота `[📷]`**, так и в режиме **Записи экрана `[🎥]`**, позволяя мгновенно переключаться между ними с сохранением выбранной области:

- Наведите курсор в любую точку: рамка автоматически определяет верхнее видимое окно под курсором. Один клик левой кнопкой делает снимок окна (или выбирает его для записи видео).
- **Удерживайте `Ctrl` + левый клик** (в режимах Умное выделение или Окно), чтобы **выбрать сразу несколько окон** (`#1`, `#2`…); отпустите `Ctrl` для проверки и нажмите `Enter` — реальное перекрытие выбранных окон сохраняется, а весь внешний фон вокруг них становится **на 100 % прозрачным**.
- Прокрутите колесо мыши, чтобы сузить рамку до внутренней области или дочерних панелей окна; прокрутите обратно для возврата к родительскому окну.
- Зажмите левую кнопку мыши и потяните в любом месте, чтобы выделить произвольную прямоугольную область.
- При съёмке окон Windows 11 со скруглёнными углами 4 тёмных угла фона автоматически очищаются до прозрачности (или белого цвета) с возможностью оставить или убрать тень окна.

## Главные улучшения

- **Открытие за `< 5 мс` и системные уведомления:** Сразу после снимка или записи показывает нативное уведомление Windows 11 с превью для быстрого открытия фото в Snipping Tool (OCR, пометки) или видео в редакторе Trim.
- **Аппаратная запись экрана в MP4:** Записывает видео H.264 `30 FPS` + стереозвук AAC `48 кГц` через Media Foundation и WASAPI с переключением системного звука и микрофона на лету, паузой/продолжением без рассинхрона, настройкой показа курсора мыши и плавающей панелью управления, невидимой на самой записи.
- **Раздельные папки и сценарии для фото и видео:** Снимки сохраняются в `Pictures\Screenshots`, видеозаписи — в `Videos\Screen Recordings` (4 формата имени без перезаписи); **Video Trim** открывается после записи автоматически независимо от настроек скриншотов.
- **Горячие клавиши для каждого режима и мультиоконный переключатель:** 6 отдельных горячих клавиш (работают даже поверх окон Администратора) и удобный переключатель мультиоконного захвата `Ctrl + клик` прямо на вкладке Горячие клавиши.
- **Настройка рамки и пипетка `#HEX`:** Отдельные цвета рамки для фото (`#0078D4`) и видео (`#F43F5E`), сплошная или пунктирная линия, регулируемое свечение (`40 %` по умолчанию), 4 стиля панели и пипетка `#HEX` с попиксельной лупой.
- **Чистая интеграция с системой:** Всего `~8 - 14 МБ` ОЗУ в системном трее (сохраняет скрытое положение в меню `^`), автоматическое обновление пути автозапуска при перемещении портативного `.exe`, ручное обновление с проверкой SHA-256 и мгновенный возврат стандартных клавиш `PrintScreen` / `Win + Shift + S` системе при паузе или выходе.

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
