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

Après des années à prendre des dizaines de milliers de captures et d'enregistrements d'écran pour le travail et à tester presque tous les logiciels gratuits et payants existants, j'ai écrit **Win PrintScreen Enhance** en Rust avec un objectif simple : **rendre la capture d'écran et l'enregistrement vidéo intégrés de Windows 11 plus rapides et plus intelligents, tout en gardant le flux simple, efficace et l'interface native familière**.

Dès l'appui sur `PrintScreen` ou `Win + Shift + S`, l'écran s'ouvre en moins de `5 ms` avec la **Sélection Intelligente (Smart Select)** active pour les photos comme pour la vidéo : **un clic gauche** capture une fenêtre, **`Ctrl` + clic** sélectionne plusieurs fenêtres d'un coup sur fond transparent, et **maintenir puis glisser** trace librement une zone sans changer de mode au préalable.

Une fois la capture ou l'enregistrement terminé, tout s'enchaîne directement avec les excellents outils natifs de Windows 11 : les captures sont copiées dans le Presse-papiers, enregistrées dans `Pictures\Screenshots` et s'ouvrent dans **Snipping Tool** (extraction de texte OCR précise et annotations) ; les vidéos sont encodées matériellement en `.mp4`, copiées dans le Presse-papiers, enregistrées dans `Videos\Screen Recordings` et s'ouvrent directement dans l'éditeur de **découpe vidéo (Video Trim)** intégré de Windows 11.

> [!TIP]
> Entièrement gratuit, open-source (MIT), sans publicité et sans aucune activité réseau en arrière-plan. Toute l'application tient dans un seul exécutable portable `WinPrintScreenEnhance.exe` d'environ `1.4 Mo`, prêt à l'emploi sans installation.

## Sélection Intelligente (Smart Select)

**Smart Select** fonctionne aussi bien en **Capture `[📷]`** qu'en **Enregistrement vidéo `[🎥]`**, et permet de basculer instantanément entre les deux tout en conservant la zone sélectionnée :

- Déplacez le curseur : le cadre cible automatiquement la fenêtre visible au premier plan sous la souris. Un clic gauche capture cette fenêtre (ou la définit comme zone d'enregistrement).
- **Maintenez `Ctrl` + clic gauche** (en mode Sélection Intelligente ou Fenêtre) pour **sélectionner plusieurs fenêtres à la fois** (`#1`, `#2`…) ; relâchez `Ctrl` pour vérifier puis appuyez sur `Enter` — la superposition réelle des fenêtres est préservée et tout l'arrière-plan extérieur devient **100 % transparent**.
- Faites tourner la molette de la souris pour restreindre le cadre au contenu interne ou aux sous-panneaux ; tournez dans l'autre sens pour revenir à la fenêtre parente.
- Maintenez le bouton gauche enfoncé et glissez n'importe où pour sélectionner librement une zone rectangulaire.
- Sur les fenêtres aux coins arrondis de Windows 11, les 4 coins sombres sont nettoyés vers un fond transparent (ou blanc), avec option de conserver ou non l'ombre portée.

## Améliorations principales

- **Ouverture en `< 5 ms` et notifications natives :** Affiche une notification Windows 11 avec aperçu juste après la capture ou l'enregistrement afin d'ouvrir d'un clic l'image dans Snipping Tool (OCR, annotations) ou la vidéo dans l'éditeur Trim.
- **Enregistreur vidéo MP4 accéléré matériellement :** Enregistre en H.264 `30 FPS` + audio AAC stéréo `48 kHz` via Media Foundation et WASAPI, avec activation à chaud du son système et du microphone, pause/reprise sans décalage, affichage optionnel du curseur et barre flottante invisible sur la vidéo.
- **Dossiers et réglages photo / vidéo séparés :** Enregistre les captures dans `Pictures\Screenshots` et les vidéos dans `Videos\Screen Recordings` (4 formats de nommage sans écrasement) ; **Video Trim** s'ouvre automatiquement après chaque enregistrement même si l'ouverture automatique de Snipping Tool est désactivée pour les captures rapides.
- **Raccourcis par mode et option multifenêtre :** 6 raccourcis indépendants (actifs même au-dessus des fenêtres Administrateur) et interrupteur dédié pour la capture multifenêtre `Ctrl + clic` dans l'onglet Raccourcis.
- **Personnalisation des bordures et pipette `#HEX` :** Couleurs de bordure distinctes pour la photo (`#0078D4`) et la vidéo (`#F43F5E`), trait plein ou pointillé, halo lumineux réglable (`40 %` par défaut), 4 styles de barre et pipette `#HEX` avec loupe au pixel près.
- **Intégration système propre et légère :** `~8 - 14 Mo` de RAM dans la barre d'état système (respecte le masquage dans le menu `^`), mise à jour automatique du chemin de démarrage Windows si le `.exe` portable est déplacé, mise à jour manuelle vérifiée par SHA-256 et restitution immédiate des raccourcis natifs Windows lors d'une pause ou à la fermeture.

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
