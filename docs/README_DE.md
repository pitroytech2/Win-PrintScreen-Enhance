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

Nach Jahren mit zehntausenden beruflichen Screenshots und Bildschirmaufnahmen sowie Tests fast aller bekannten Gratis- und Kaufprogramme habe ich **Win PrintScreen Enhance** in Rust entwickelt – mit einem klaren Ziel: **die integrierte Screenshot- und Bildschirmaufnahme von Windows 11 schneller und intelligenter zu machen und dabei den gewohnt einfachen, effizienten Standard-Ablauf samt vertrauter nativer Oberfläche vollständig beizubehalten**.

Beim Drücken von `PrintScreen` oder `Win + Shift + S` öffnet sich das Overlay in unter `5 ms` mit **Intelligenter Auswahl (Smart Select)** für Fotos und Videos gleichermaßen: **ein Linksklick** wählt ein Fenster, **`Ctrl` + Klick** erfasst mehrere Fenster gleichzeitig mit transparentem Außenbereich, und **Gedrückthalten und Ziehen** markiert einen freien Bereich ohne vorherigen Moduswechsel.

Nach der Aufnahme geht es nahtlos mit den bewährten Windows-11-Bordmitteln weiter: Screenshots landen in der Zwischenablage sowie unter `Pictures\Screenshots` und öffnen sich bei Bedarf im **Snipping Tool** (präzise OCR-Texterkennung und Markierungen); Bildschirmaufnahmen werden per Hardware in `.mp4` codiert, in die Zwischenablage kopiert, separat unter `Videos\Screen Recordings` gespeichert und direkt im nativen **Videoschnitt (Video Trim)** von Windows 11 geöffnet.

> [!TIP]
> Komplett kostenlos, Open Source (MIT), werbefrei und ohne Hintergrund-Netzwerkzugriffe. Das gesamte Programm besteht aus einer einzigen portablen `WinPrintScreenEnhance.exe` (`~1,4 MB`) und läuft sofort ohne Installation.

## Intelligente Auswahl (Smart Select)

**Smart Select** funktioniert sowohl für **Screenshots `[📷]`** als auch für **Bildschirmaufnahmen `[🎥]`**; zwischen beiden Modi lässt sich verzögerungsfrei wechseln, ohne den gewählten Rahmen zu verlieren:

- Bewegen Sie den Mauszeiger auf ein Fenster: Der Rahmen erkennt automatisch das oberste sichtbare Fenster an dieser Position. Ein Linksklick nimmt es sofort auf (oder legt es als Aufnahmebereich fest).
- **`Ctrl` + Linksklick** (im Modus Intelligente Auswahl oder Fenster) ermöglicht die **gleichzeitige Auswahl mehrerer Fenster** (`#1`, `#2`…); lassen Sie `Ctrl` zur Kontrolle los und drücken Sie `Enter` – die reale Fenster-Überlappung bleibt erhalten, während alles außerhalb der gewählten Fenster **100 % transparent** freigestellt wird.
- Mit dem Mausrad grenzen Sie den Rahmen auf innere Inhaltsbereiche oder Unterfenster ein; in Gegenrichtung geht es zurück zum Hauptfenster.
- Halten Sie die linke Maustaste gedrückt und ziehen Sie an beliebiger Stelle, um einen freien rechteckigen Bereich auszuwählen.
- Bei abgerundeten Windows-11-Fenstern werden die 4 dunklen Hintergrund-Ecken automatisch transparent (oder weiß) bereinigt; der Fensterschatten kann optional beibehalten werden.

## Wichtigste Verbesserungen

- **Start in `< 5 ms` & native Benachrichtigungen:** Zeigt direkt nach Foto- oder Videoaufnahme eine native Windows-11-Vorschaubenachrichtigung zum direkten Öffnen im Snipping Tool (OCR, Markierungen) oder im Video-Trim-Editor.
- **Hardwarebeschleunigter MP4-Bildschirmrekorder:** Nimmt `30 FPS` H.264-Video + `48 kHz` Stereo-AAC-Audio über Media Foundation & WASAPI auf – mit Live-Schaltern für Systemton und Mikrofon, synchroner Pause/Fortsetzung, optionalem Mauszeiger und einer im Video unsichtbaren schwebenden Steuerleiste.
- **Getrennte Foto- & Video-Ordner und Abläufe:** Speichert Bilder unter `Pictures\Screenshots` und Videos unter `Videos\Screen Recordings` (4 überschreibsichere Namensformate); **Video Trim** öffnet sich nach Aufnahmen standardmäßig automatisch, unabhängig von den Screenshot-Einstellungen.
- **Modus-Tastenkürzel & Mehrfenster-Schalter:** 6 unabhängige Tastenkürzel (auch über Administrator-Fenstern wirksam) sowie ein eigener Schalter für die `Ctrl + Klick`-Mehrfensterauswahl direkt im Reiter Tastenkürzel.
- **Rahmen-Stile & `#HEX`-Farbpipette:** Eigene Rahmenfarben für Foto (`#0078D4`) und Video (`#F43F5E`), durchgezogene oder gestrichelte Linie, einstellbares Leuchten (`40 %` Standard), 4 Werkzeugleisten-Stile und `#HEX`-Pipette mit Pixel-Lupe.
- **Saubere Systemintegration:** Nur `~8 - 14 MB` RAM im System-Tray (respektiert das Ablegen im ausgeblendeten `^`-Menü), automatische Pfadanpassung des Windows-Autostarts beim Verschieben der portablen `.exe`, manueller SHA-256-Updater sowie sofortige Rückgabe der Standardtasten `PrintScreen` / `Win + Shift + S` an Windows beim Pausieren oder Beenden.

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
