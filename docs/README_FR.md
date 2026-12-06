<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Améliore la capture d'écran et l'enregistrement vidéo intégrés de Windows 11 pour les rendre plus rapides et intelligents, tout en conservant le flux simple, efficace et l'interface native familière.</b></p>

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

## Présentation

Les outils intégrés de Windows 11 gèrent déjà très bien l'après-capture (**Snipping Tool** offre un OCR précis et des annotations simples, tandis que **Video Trim** découpe les vidéos rapidement) ; leur seule vraie limite est l'absence de sélection intelligente d'objets, de capture multifenêtre et d'options personnalisables selon les besoins de chacun.

**Win PrintScreen Enhance** comble toutes ces lacunes tout en conservant intacte l'excellente partie après-capture native de Windows.

Écrit en Rust, le logiciel est ultra-léger (`~1.4 Mo` portable, sans installation ni connexion réseau), rapide et stable, capable de remplacer intégralement l'outil de capture par défaut de Windows 11.

## Améliorations principales

- **Smart Select (Photo et Vidéo) :** Détecte automatiquement les fenêtres sous le curseur — un clic sélectionne la fenêtre, la molette cible un sous-panneau et glisser trace une zone libre sans changer de mode au préalable.
- **Capture multifenêtre `Ctrl + clic` :** Maintenez `Ctrl`, cliquez sur plusieurs fenêtres puis appuyez sur `Enter` — tout l'arrière-plan extérieur devient 100 % transparent.
- **Coins arrondis propres :** Nettoie automatiquement les 4 coins sombres des fenêtres Windows 11 vers un fond transparent (ou blanc), avec maintien ou retrait de l'ombre.
- **Enregistreur MP4 intégré :** Encodage matériel H.264/AAC (son système + micro, pause sans décalage, curseur affiché/masqué) ; à l'arrêt, enregistre dans `Videos\Screen Recordings`, copie dans le Presse-papiers et ouvre directement **Video Trim**.
- **Personnalisation essentielle :** 6 raccourcis indépendants par mode (actifs sur les fenêtres Administrateur), pipette `#HEX`, 4 formats de nommage, couleurs de bordure/pointillés/halo séparés pour photo et vidéo, et restitution immédiate des raccourcis Windows en pause ou à la fermeture.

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

## Téléchargement et compilation

Téléchargez [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) depuis la page [Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest) et lancez-le directement.

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

cargo test
cargo build --release --bin WinPrintScreenEnhance
```

## Licence

Distribué gratuitement sous licence [MIT License](../LICENSE). Copyright (c) 2026 PitroyTech.
