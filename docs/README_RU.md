<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Быстрая и лёгкая утилита захвата экрана для Windows 11 с «Умным выделением» и прямой передачей снимка в OCR штатного приложения «Ножницы» (Snipping Tool).</b></p>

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

Я написал эту утилиту, потому что устал от медлительности и неудобства стандартного инструмента создания скриншотов в Windows: каждый раз он заставляет заранее выбирать режим захвата и открывается с заметной задержкой. При этом мне очень нравится всё, что происходит в Windows *после* снимка, особенно распознавание текста (OCR) и простой, понятный интерфейс штатного приложения Snipping Tool.

Поэтому я создал **Win PrintScreen Enhance**, чтобы устранить почти все слабые места стандартного средства: ускорить отклик, добавить **Умное выделение**, реализовать гибкие настройки на уровне платных программ и сохранить привычный лаконичный интерфейс Windows.

> [!TIP]
> Полностью бесплатно, с открытым исходным кодом, без рекламы и на 100 % офлайн. Вся программа упакована в один портативный файл `WinPrintScreenEnhance.exe` размером около `1.1 МБ` и работает без установки.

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
