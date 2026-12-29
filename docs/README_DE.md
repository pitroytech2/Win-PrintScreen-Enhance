<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Fenster anklicken oder Bereich aufziehen. Unter Windows 11 Text unkenntlich machen, Notizen hinzufügen und den Bildschirm aufnehmen.</b></p>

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
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11 x64" />
    <img src="https://img.shields.io/badge/Core-Rust%20Win32%20%2F%20DWM-CE422B?style=flat-square&logo=rust&logoColor=white" alt="Rust Win32" />
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-MIT-64748B?style=flat-square" alt="MIT License" /></a>
  </p>

  <br />

  <p>
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe">
      <img src="../assets/download-en.svg" height="52" alt="Herunterladen WinPrintScreenEnhance.exe" />
    </a>
    <br />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest">Neueste Version</a> ·
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/SHA256SUMS.txt">SHA-256</a>
  </p>

  <br />

  <p>
    <a href="#überblick">Überblick</a> ·
    <a href="#hauptfunktionen">Hauptfunktionen</a> ·
    <a href="#programmoberfläche">Programmoberfläche</a> ·
    <a href="#ocr-tastenkürzel">OCR-Tastenkürzel</a> ·
    <a href="#installation-und-build">Installation und Build</a>
  </p>

  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../assets/hero-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="../assets/hero-light.png" />
    <img src="../assets/hero-dark.png" width="100%" alt="Win PrintScreen Enhance" />
  </picture>
</div>

<br />

## Überblick

Drücken Sie die Drucktaste (`Print Screen`) und zeigen Sie auf ein Fenster. Ein Klick erfasst das ganze Fenster, durch Ziehen wählen Sie einen Ausschnitt. Bei **Win PrintScreen Enhance** müssen Sie vorher keinen Modus wechseln.

Machen Sie Text direkt im Screenshot unkenntlich und fügen Sie Notizen hinzu. Zur weiteren Bearbeitung öffnen Sie das Bild im **Snipping Tool** oder schneiden das Video mit **Video Trim**.

Kostenlos und quelloffen, in Rust geschrieben. Eine portable EXE-Datei mit rund 13 MB und integrierter Offline-OCR. [Herunterladen](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe)

## Hauptfunktionen

- **Smart Select.** Ein leuchtender Rahmen markiert das Fenster unter dem Mauszeiger. Wählen Sie mit dem Mausrad einen Teilbereich oder ziehen Sie einen eigenen Rahmen auf. Das funktioniert für Bilder und Videos.
- **Text per OCR unkenntlich machen.** Um etwa Ihre E-Mail-Adresse im Konto auszublenden, aktivieren Sie vor der Aufnahme OCR. Ziehen Sie im Modus **Auto text blur** über den Bereich. Die Funktion erfasst erkannte Schrift und Zahlen, statt auch Bilder und Symbole flächig zu verwischen. Prüfen Sie das Ergebnis vor dem Teilen und übermalen Sie übersehene Stellen mit gedrückter rechter Maustaste.
- **Mehrere Fenster in einem Bild.** Halten Sie bei Smart Select oder im Fenstermodus Strg gedrückt, klicken Sie etwa auf Fehlermeldung und Einstellungen und drücken Sie die Eingabetaste. Der übrige Desktop bleibt transparent.
- **Runde Ecken und Schatten.** Entfernen Sie Hintergrundreste an Fensterecken. Wählen Sie einen weißen oder transparenten Hintergrund mit oder ohne Schatten.
- **Schnellnotizen.** Kreisen Sie Details ein, zeichnen Sie Rahmen oder Freihandlinien und ziehen Sie Sprechblasen vom Bezugspunkt aus auf. Auch über die OCR-Leiste erreichbar.
- **MP4-Aufnahme.** Wählen Sie mit Smart Select ein Fenster. Nehmen Sie Systemton, Mikrofon oder beides auf, blenden Sie den Zeiger ein oder aus und pausieren Sie bei Bedarf.
- **Weitere Werkzeuge.** Lesen Sie HEX-Farben mit der Lupe aus, legen Sie Tastenkürzel pro Modus fest und wählen Sie das Dateinamensformat.

**Tipp:** Bis zu **fünf Durchgänge** verstärken die Unschärfe. Unter **Manual text blur** stellen Sie die Pinselgröße ein. **Einstellungen → OCR** bietet einzelne Wörter oder Textblöcke sowie Weichzeichnung oder Verpixelung (4, 8, 12 oder 16 px).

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

## OCR-Tastenkürzel

| Aktion | Ergebnis |
| --- | --- |
| **Unblur text** | Vor dem Abschließen über einen weichgezeichneten Bereich streichen, um die Originalpixel wiederherzustellen |
| **Blur image** | Beliebige Bereiche verdecken. Mit **Frame** ein Rechteck ziehen oder mit **Brush** frei malen. **Unblur image** stellt sie wieder her, unkenntlich gemachter Text bleibt unverändert |
| Mit rechter Maustaste ziehen | Vorübergehend pinseln, beim Loslassen zum vorherigen Modus zurückkehren |
| `Shift` + Ziehen im Modus Auto text blur | Ganzen Bereich einschließlich Bildern und Symbolen verdecken |
| `Ctrl+Z` / `Ctrl+Shift+Z` | Rückgängig / Wiederholen |
| `Enter` / `Esc` | Abschließen / Abbrechen |

## Installation und Build

### 1. Portable Version (empfohlen)

1. Herunterladen: [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) · [GitHub Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest)
2. Starten Sie die Datei ohne Installation oder Administratorrechte.

### 2. Aus dem Quellcode erstellen

Voraussetzungen: Windows 11 (x64) + [Rust (`stable-x86_64-pc-windows-msvc`)](https://rustup.rs/)

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

# Rust 1.94+
cargo test --locked
cargo build --release --locked --bin WinPrintScreenEnhance
```

Cargo-Ausgabe: `target/release/WinPrintScreenEnhance.exe` (`CARGO_TARGET_DIR` → `$CARGO_TARGET_DIR/release/`).

- Veröffentlichte Versionen: `dist/WinPrintScreenEnhance.exe` + `dist/SHA256SUMS.txt`
- Testversionen: `dist/test/<build>/WinPrintScreenEnhance.exe`
- [PowerShell · Dropbox](../ARCHITECTURE.md#ss-workspace)

<details>
<summary><b>Befehlszeilenoptionen und lokale Speicherorte</b></summary>

- **Ohne Argumente**: Öffnet die Einstellungen oder startet bei aktiviertem minimiertem Start im Hintergrund.
- `--startup` / `--tray` / `--silent`: Startet im Infobereich.
- `--capture` / `-c`: Öffnet die Aufnahmeoberfläche.

**Lokale Daten (keine Hintergrundtelemetrie)**

- JSON-Konfiguration: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\config.json`
- Registrierung: `HKCU\Software\PitroyTech\WinPrintScreenEnhance`
- Cache für Benachrichtigungsvorschauen: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\Cache`
- Windows-Autostart (falls aktiviert): `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\WinPrintScreenEnhance`
- Architektur und Änderungen: [`CHANGELOG.md`](../CHANGELOG.md) · [`FEATURE_MAP.md`](FEATURE_MAP.md) · [`UI_FLOW_STATE_GRAPH.md`](UI_FLOW_STATE_GRAPH.md)

</details>

## Lizenz

Kostenlos veröffentlicht unter der [MIT License](../LICENSE). Copyright (c) 2026 PitroyTech.

[PP-OCRv6 Tiny + PP-OCRv5 VI Synth · Apache 2.0](../assets/OCR_MODELS.md)
