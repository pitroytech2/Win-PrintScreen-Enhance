<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Ultraschlankes natives Rust-Upgrade für Windows 11 PrintScreen: ergänzt Intelligente Auswahl (Klick für Fenster, Ziehen für Bereich) und praktische Funktionen, die das Standard-Werkzeug spürbar verbessern.</b></p>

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

## Hintergrund

Nachdem ich beruflich über Jahre hinweg zehntausende Screenshots gemacht und fast jedes bekannte kostenlose wie kostenpflichtige Screenshot-Programm ausprobiert habe, hatte ich genug von der umständlichen Standard-Aufnahme in Windows und habe **Win PrintScreen Enhance** in Rust geschrieben, reduziert auf das Beste aus der Praxis.

Die Anwendung ist winzig, fühlt sich zu 100 % wie ein natives Windows-11-Werkzeug an und ergänzt genau die Funktion, die Windows bis heute fehlt: **Intelligente Auswahl (Smart Select)**. Nach dem Drücken der Aufnahmetaste erkennt das Programm sofort Ihre Absicht: **ein einzelner Linksklick** erfasst das Fenster unter dem Mauszeiger, **Gedrückthalten und Ziehen** wählt frei einen Bereich aus, ganz ohne vorherigen Moduswechsel.

Warum bleibt alles so nah am Windows-Original? Weil das eingebaute Werkzeug von Windows 11 nur *beim Aufnehmen* unpraktisch ist, **nach der Aufnahme aber bereits hervorragend arbeitet**, mit sehr genauer Texterkennung (OCR) und sauberer Grundbearbeitung. Deshalb behält **Win PrintScreen Enhance** die gesamte native Nachbearbeitung von Windows bei und verbessert gezielt den Aufnahmeschritt durch Intelligente Auswahl und nützliche Zusatzfunktionen, genau wie der Name sagt.

> [!TIP]
> Komplett kostenlos, Open Source (MIT), werbefrei und zu 100 % offline. Das gesamte Programm besteht aus einer einzigen portablen `WinPrintScreenEnhance.exe` (`~1,2 MB`) und läuft sofort ohne Installation.

## Intelligente Auswahl (Smart Select)

Die größte Stärke ist der Modus **Intelligente Auswahl**. Nach dem Drücken von `PrintScreen` oder `Win + Shift + S` arbeiten Sie sofort auf dem Bildschirm, ohne vorher einen Modus auszuwählen:

- Bewegen Sie den Mauszeiger auf ein beliebiges Fenster: Der Rahmen erkennt automatisch das oberste sichtbare Fenster an dieser Stelle. Ein einzelner Linksklick nimmt genau dieses Fenster auf.
- Drehen Sie das Mausrad, um den Rahmen auf den inneren Inhaltsbereich oder Unterbereiche des Fensters einzugrenzen; in die Gegenrichtung kehren Sie zum übergeordneten Fenster zurück.
- Halten Sie die linke Maustaste gedrückt und ziehen Sie einfach, wenn Sie stattdessen einen freien rechteckigen Bereich ausschneiden möchten.
- Bei abgerundeten Windows-11-Fenstern werden die 4 dunklen Hintergrund-Ecken automatisch transparent (oder weiß) freigestellt; der Fensterschatten lässt sich wahlweise beibehalten oder entfernen.

## Weitere Funktionen

- Öffnet die Aufnahme-Ansicht in unter `5 ms` und zeigt direkt danach eine native Windows-Benachrichtigung, über die das Bild mit einem Klick im Snipping Tool (OCR, Markierungen, Zuschnitt) geöffnet wird.
- Direkter Wechsel zur nativen Windows-Bildschirmaufnahme über die obere Leiste unter Beibehaltung des gewählten Bereichs.
- Eigene Tastenkürzel für jeden Modus: Intelligente Auswahl, Rechteck, Fenster, Vollbild, Freihand und Bildschirmaufnahme. Funktioniert zuverlässig auch über Fenstern mit Administratorrechten.
- Zwei Abläufe nach der Auswahl: direkt in die Zwischenablage kopieren oder kopieren und den Bereich über 8 Ziehpunkte nachjustieren.
- Vier Werkzeugleisten-Stile nach der Aufnahme sowie optionale Positions-Speicherung.
- Integrierte `#HEX`-Farbpipette mit Pixel-Lupe.
- Automatisches Speichern als PNG mit 4 überschreibsicheren Dateinamen-Formaten: Datum mit laufender Nummer bei Duplikaten (`2026-12-02.png`, `2026-12-02 (2).png`), vollständiges Datum mit Uhrzeit (`2026-12-02_14-30-05.png`), `Screenshot + Datum & Uhrzeit` oder fortlaufende Nummerierung (`Screenshot (1).png`).
- Automatische Anpassung an das helle und dunkle Windows-Design.
- Ressourcenschonend im System-Tray (`~8 - 14 MB` RAM) und automatische Wiederherstellung aller Windows-Standardtasten beim Beenden.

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
