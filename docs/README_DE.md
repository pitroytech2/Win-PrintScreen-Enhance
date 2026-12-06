<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Macht die integrierte Screenshot- und Bildschirmaufnahme von Windows 11 schneller und intelligenter – bei gewohnt einfachem, effizientem Ablauf und vertrauter nativer Oberfläche.</b></p>

  <p>
    <a href="../README.md">English</a> ·
    <a href="README_VI.md">Tiếng Việt</a> ·
    <a href="README_ZH-CN.md">简体中文</a> ·
    <a href="README_ZH-TW.md">繁體中文</a> ·
    <a href="README_JA.md">日本語</a> ·
    <a href="README_KO.md">한국어</a> ·
    <a href="README_ES.md">Español</a> ·
    <a href="README_FR.md">Français</a> ·
    <b>Deutsch</b> ·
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

## Überblick

Die Bordmittel von Windows 11 erledigen die Nachbearbeitung bereits hervorragend (**Snipping Tool** bietet präzise OCR-Texterkennung und einfache Markierungen, **Video Trim** schneidet Aufnahmen schnell und unkompliziert); es fehlen lediglich eine intelligente Objektauswahl, das gleichzeitige Erfassen mehrerer Fenster sowie praxisnahe Einstellungen nach eigenem Bedarf.

**Win PrintScreen Enhance** schließt genau diese Lücken und behält die starke native Nachbearbeitung von Windows vollständig bei.

In Rust geschrieben, ist das Programm extrem schlank (`~1,4 MB` portabel, ohne Installation oder Netzwerkzugriffe), schnell und stabil – bereit, das Standard-Aufnahmewerkzeug von Windows 11 komplett zu ersetzen.

## Wichtigste Verbesserungen

- **Smart Select (für Foto & Video):** Erkennt Fenster automatisch unter dem Mauszeiger – ein Klick wählt das Fenster, das Mausrad grenzt auf Unterbereiche ein, Ziehen markiert frei einen Bereich ohne vorherigen Moduswechsel.
- **`Ctrl + Klick` für mehrere Fenster:** `Ctrl` gedrückt halten, mehrere Fenster anklicken und `Enter` drücken – alles außerhalb der Fenster wird automatisch zu 100 % transparent.
- **Saubere abgerundete Ecken:** Stellt die 4 dunklen Hintergrund-Ecken von Windows-11-Fenstern automatisch transparent (oder weiß) frei, wahlweise mit oder ohne Schatten.
- **Integrierter MP4-Bildschirmrekorder:** Hardware-H.264/AAC-Aufnahme (Systemton + Mikrofon, synchrone Pause, Mauszeiger ein/aus); beim Stoppen wird unter `Videos\Screen Recordings` gespeichert, in die Zwischenablage kopiert und direkt **Video Trim** geöffnet.
- **Sinnvolle Anpassung:** 6 eigene Tastenkürzel pro Modus (auch über Administrator-Fenstern), `#HEX`-Farbpipette, 4 Dateinamen-Formate, getrennte Rahmenfarben/Stricharten/Leuchten für Foto und Video sowie sofortige Rückgabe der Windows-Standardtasten beim Pausieren oder Beenden.

## Programmoberfläche

<table>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-2.png" alt="Capture" /><br />
      <sub><b>Aufnahme: Intelligente Auswahl, Ecken & Schatten</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-3.png" alt="After capture" /><br />
      <sub><b>Nach der Aufnahme: Benachrichtigungen & Dateinamen</b></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-1.png" alt="Shortcuts" /><br />
      <sub><b>Tastenkürzel: Systemtasten & 6 Modus-Kürzel</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-4.png" alt="Appearance" /><br />
      <sub><b>Darstellung: Hell / Dunkel & 4 Werkzeugleisten</b></sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="../image/wpe-eng-5.png" width="52%" alt="General" /><br />
      <sub><b>Allgemein: Sprache, System-Tray & Speicherort</b></sub>
    </td>
  </tr>
</table>

## Download & Kompilierung

Laden Sie [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) unter [Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest) herunter und starten Sie die Datei direkt.

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

cargo test
cargo build --release --bin WinPrintScreenEnhance
```

## Lizenz

Kostenlos veröffentlicht unter der [MIT License](../LICENSE). Copyright (c) 2026 PitroyTech.
