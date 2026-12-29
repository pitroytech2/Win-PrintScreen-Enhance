<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Cliquez sur une fenêtre ou faites glisser la souris pour sélectionner une zone. Floutez du texte, annotez et enregistrez votre écran sous Windows 11.</b></p>

  <p>
    <a href="../README.md">English</a> ·
    <a href="README_VI.md">Tiếng Việt</a> ·
    <a href="README_ZH-CN.md">简体中文</a> ·
    <a href="README_ZH-TW.md">繁體中文</a> ·
    <a href="README_JA.md">日本語</a> ·
    <a href="README_KO.md">한국어</a> ·
    <a href="README_ES.md">Español</a> ·
    <b>Français</b> ·
    <a href="README_DE.md">Deutsch</a> ·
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
      <img src="../assets/download-en.svg" height="52" alt="Télécharger WinPrintScreenEnhance.exe" />
    </a>
    <br />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest">Dernière version</a> ·
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/SHA256SUMS.txt">SHA-256</a>
  </p>

  <br />

  <p>
    <a href="#présentation">Présentation</a> ·
    <a href="#fonctionnalités-principales">Fonctionnalités principales</a> ·
    <a href="#aperçu-de-linterface">Aperçu de l'interface</a> ·
    <a href="#raccourcis-ocr">Raccourcis OCR</a> ·
    <a href="#installation-et-compilation">Installation et compilation</a>
  </p>

  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../assets/hero-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="../assets/hero-light.png" />
    <img src="../assets/hero-dark.png" width="100%" alt="Win PrintScreen Enhance" />
  </picture>
</div>

<br />

## Présentation

Appuyez sur Impr. écran (`Print Screen`) et pointez une fenêtre. Cliquez pour la capturer en entier ou faites glisser la souris pour en délimiter une partie. Avec **Win PrintScreen Enhance**, inutile de changer de mode au préalable.

Floutez le texte et annotez la capture directement. Pour poursuivre la retouche, ouvrez l’image dans **Snipping Tool** ou coupez la vidéo dans **Video Trim**.

Gratuit et open source, écrit en Rust. Un seul fichier EXE portable d’environ 13 Mo, avec OCR hors ligne intégré. [Télécharger](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe)

## Fonctionnalités principales

- **Smart Select.** Un contour lumineux suit la fenêtre pointée. Utilisez la molette pour cibler un volet ou faites glisser la souris pour choisir une zone, en photo comme en vidéo.
- **Floutage du texte par OCR.** Pour masquer une adresse e-mail sur une page de compte, activez l’OCR avant la capture. En mode **Auto text blur**, sélectionnez la zone : seuls les caractères détectés sont ciblés, plutôt que l’ensemble des images et icônes. Vérifiez avant de partager et passez le pinceau sur les oublis avec le bouton droit enfoncé.
- **Plusieurs fenêtres sur une image.** En mode Smart Select ou Fenêtre, maintenez Ctrl, cliquez sur les fenêtres puis appuyez sur Entrée. Vous pouvez ainsi montrer une erreur et les paramètres associés sur fond transparent.
- **Coins arrondis et ombres.** Nettoyez les coins des fenêtres, choisissez un fond blanc ou transparent et conservez ou retirez l’ombre.
- **Annotations rapides.** Entourez un détail, tracez un cadre, dessinez à main levée ou tirez une bulle depuis le point à commenter. Accès direct depuis la barre de floutage.
- **Vidéo MP4.** Cadrez une fenêtre avec Smart Select. Enregistrez le son du système, le micro ou les deux, affichez ou masquez le pointeur et faites une pause au besoin.
- **Outils pratiques.** Relevez une couleur HEX à la loupe, définissez les raccourcis par mode et choisissez le format des noms de fichiers.

**Astuce :** répétez le geste jusqu’à **cinq fois** pour accentuer le flou. Réglez la taille du pinceau en mode **Manual text blur**. Dans **Paramètres → OCR**, choisissez des mots ou des blocs, un flou lisse ou une pixellisation (4, 8, 12 ou 16 px).

## Aperçu de l'interface

<table>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-2.png" alt="Capture" /><br />
      <sub><b>Capture : Sélection Intelligente, coins arrondis et ombre</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-3.png" alt="After capture" /><br />
      <sub><b>Après capture : Notifications et formats de nommage</b></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-1.png" alt="Shortcuts" /><br />
      <sub><b>Raccourcis : Touches système et 6 raccourcis dédiés</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-4.png" alt="Appearance" /><br />
      <sub><b>Apparence : Thème Clair / Sombre et 4 barres d'outils</b></sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="../image/wpe-eng-5.png" width="52%" alt="General" /><br />
      <sub><b>Général : Langue, barre d'état système et stockage</b></sub>
    </td>
  </tr>
</table>

## Raccourcis OCR

| Action | Résultat |
| --- | --- |
| **Unblur text** | Avant de terminer, passez le pinceau sur la zone floutée pour restaurer les pixels d’origine |
| **Blur image** | Masquer n’importe quelle zone. **Frame** trace un rectangle, **Brush** permet de peindre librement. **Unblur image** la rétablit sans toucher au texte flouté |
| Glisser avec le bouton droit | Pinceau temporaire, retour au mode précédent au relâchement |
| `Shift` + glisser en mode Auto text blur | Masquer toute la zone, images et icônes comprises |
| `Ctrl+Z` / `Ctrl+Shift+Z` | Annuler / Rétablir |
| `Enter` / `Esc` | Terminer / Abandonner |

## Installation et compilation

### 1. Version portable (recommandée)

1. Télécharger: [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) · [GitHub Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest)
2. Exécutez le fichier sans installation ni droits d’administrateur.

### 2. Compiler les sources

Prérequis: Windows 11 (x64) + [Rust (`stable-x86_64-pc-windows-msvc`)](https://rustup.rs/)

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

# Rust 1.94+
cargo test --locked
cargo build --release --locked --bin WinPrintScreenEnhance
```

Sortie de Cargo: `target/release/WinPrintScreenEnhance.exe` (`CARGO_TARGET_DIR` → `$CARGO_TARGET_DIR/release/`).

- Versions publiées: `dist/WinPrintScreenEnhance.exe` + `dist/SHA256SUMS.txt`
- Versions de test: `dist/test/<build>/WinPrintScreenEnhance.exe`
- [PowerShell · Dropbox](../ARCHITECTURE.md#ss-workspace)

<details>
<summary><b>Options de ligne de commande et stockage local</b></summary>

- **Sans argument**: Ouvre les paramètres ou démarre en arrière-plan si le démarrage réduit est activé.
- `--startup` / `--tray` / `--silent`: Démarre dans la zone de notification.
- `--capture` / `-c`: Ouvre directement la capture.

**Stockage local (sans télémétrie en arrière-plan)**

- Configuration JSON: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\config.json`
- Registre: `HKCU\Software\PitroyTech\WinPrintScreenEnhance`
- Cache des vignettes de notification: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\Cache`
- Démarrage avec Windows (si activé): `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\WinPrintScreenEnhance`
- Architecture et historique: [`CHANGELOG.md`](../CHANGELOG.md) · [`FEATURE_MAP.md`](FEATURE_MAP.md) · [`UI_FLOW_STATE_GRAPH.md`](UI_FLOW_STATE_GRAPH.md)

</details>

## Licence

Distribué gratuitement sous licence [MIT License](../LICENSE). Copyright (c) 2026 PitroyTech.

[PP-OCRv6 Tiny + PP-OCRv5 VI Synth · Apache 2.0](../assets/OCR_MODELS.md)
