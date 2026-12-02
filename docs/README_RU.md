<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Сверхлёгкое нативное улучшение на Rust для PrintScreen в Windows 11: добавляет «Умное выделение» (клик — окно, перетаскивание — область) и практичные функции, делая штатный инструмент лучше.</b></p>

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

## Почему появилась эта программа

За годы работы мне пришлось сделать десятки тысяч скриншотов и перепробовать почти все известные платные и бесплатные программы захвата экрана. Устав от неудобств стандартного средства Windows, я написал **Win PrintScreen Enhance** на Rust, собрав в нём только самые удачные решения.

Утилита весит совсем немного, ощущается полностью нативной в Windows 11 и добавляет главное, чего до сих пор нет в самой Windows: **Умное выделение (Smart Select)**. Достаточно нажать клавишу снимка, и программа сама поймёт, что вам нужно: **один клик левой кнопкой** снимает окно под курсором, а **зажатие и перетаскивание** выделяет произвольную область без предварительного выбора режима.

Почему программа так близка к штатному приложению Windows? Потому что встроенное средство Windows 11 неудобно лишь *в момент захвата*, тогда как **после снимка оно уже работает отлично**: точное распознавание текста (OCR) и чистый, удобный базовый редактор. Поэтому **Win PrintScreen Enhance** полностью сохраняет штатные возможности Windows после снимка и улучшает сам процесс захвата с помощью Умного выделения и полезных функций, полностью оправдывая своё название.

> [!TIP]
> Полностью бесплатно, с открытым исходным кодом (MIT), без рекламы и на 100 % офлайн. Вся программа упакована в один портативный файл `WinPrintScreenEnhance.exe` размером около `1.2 МБ` и работает без установки.

## Умное выделение (Smart Select)

Главная возможность программы: режим **Умное выделение**. Нажмите `PrintScreen` или `Win + Shift + S` и сразу действуйте на экране без предварительного переключения режимов:

- Наведите курсор в любую точку: рамка автоматически определит верхнее видимое окно под курсором. Один клик левой кнопкой мыши мгновенно сделает снимок этого окна.
- Прокрутите колесо мыши, чтобы сузить выделение до внутренней рабочей области или дочерних панелей окна; прокрутите обратно, чтобы вернуться к родительскому окну.
- Зажмите левую кнопку мыши и потяните в любом месте, если вместо целого окна нужно выделить произвольную прямоугольную область.
- При захвате окон со скруглёнными углами в Windows 11 программа автоматически очищает 4 тёмных угла фона до прозрачности (или белого цвета) и позволяет сохранить либо убрать тень окна.

## Другие возможности

- Открытие экрана захвата менее чем за `5 мс` и мгновенное системное уведомление Windows для открытия снимка в Snipping Tool (OCR, пометки, обрезка).
- Прямое переключение в штатную видеозапись экрана Windows прямо с верхней панели с сохранением выбранной области.
- Отдельные горячие клавиши для каждого режима: Умное выделение, Прямоугольник, Окно, Весь экран, Произвольная область и Запись экрана. Перехват клавиш работает даже поверх окон с правами Администратора.
- Два сценария после выбора области: мгновенное копирование в буфер обмена либо копирование с показом 8 маркеров для точной подгонки границ.
- Четыре стиля панели инструментов после захвата и запоминание её позиции.
- Встроенная пипетка цветов `#HEX` с попиксельной лупой.
- Автоматическое сохранение PNG с 4 форматами имени файла без перезаписи: дата + номер при совпадении (`2026-12-02.png`, `2026-12-02 (2).png`), полные дата и время (`2026-12-02_14-30-05.png`), `Screenshot + Дата и время` или сквозная нумерация (`Screenshot (1).png`).
- Автоматическая синхронизация со светлой и тёмной темой Windows.
- Тихая работа в системном трее (`~8 - 14 МБ` ОЗУ) и автоматический возврат всех стандартных клавиш системе при выходе из программы.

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
