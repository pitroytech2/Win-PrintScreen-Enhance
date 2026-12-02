<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Amélioration native ultra-légère en Rust pour PrintScreen sous Windows 11 : ajoute la Sélection Intelligente (clic pour une fenêtre, glisser pour une zone) et des fonctions pratiques qui bonifient l'outil intégré.</b></p>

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

## Pourquoi j'ai écrit ce logiciel

Après avoir pris des dizaines de milliers de captures d'écran pour mon travail pendant des années et testé presque tous les logiciels de capture gratuits et payants connus, je me suis lassé des lourdeurs de l'outil par défaut de Windows et j'ai développé **Win PrintScreen Enhance** en Rust en ne gardant que le meilleur.

L'application est minuscule et offre un ressenti 100 % natif sous Windows 11, tout en ajoutant la fonction essentielle qui manque toujours à Windows : la **Sélection Intelligente (Smart Select)**. Appuyez sur capturer et le logiciel comprend immédiatement votre geste : **un clic gauche** capture la fenêtre pointée, tandis que **maintenir et glisser** sélectionne une zone libre, sans choisir de mode au préalable.

Pourquoi rester aussi proche de l'application native de Windows ? Parce que l'outil intégré de Windows 11 n'est maladroit qu'*au moment* de capturer ; **après la capture, il est déjà excellent**, avec un OCR très précis et une édition de base propre et efficace. **Win PrintScreen Enhance** conserve donc toute l'expérience après-capture native de Windows et améliore l'étape de capture grâce à la Sélection Intelligente et à des outils pratiques, fidèle à son nom.

> [!TIP]
> Entièrement gratuit, open-source (MIT), sans publicité et 100 % hors ligne. Toute l'application tient dans un seul fichier portable `WinPrintScreenEnhance.exe` d'environ `1.2 Mo`, exécutable sans installation.

## Sélection Intelligente (Smart Select)

Le point fort du logiciel est la **Sélection Intelligente**. Dès que vous appuyez sur `PrintScreen` ou `Win + Shift + S`, vous agissez directement à l'écran sans choisir de mode au préalable :

- Déplacez le curseur : le cadre cible automatiquement la fenêtre visible au premier plan sous la souris. Un simple clic gauche capture aussitôt cette fenêtre.
- Faites tourner la molette de la souris pour réduire la sélection au contenu interne ou aux sous-panneaux de la fenêtre ; tournez dans l'autre sens pour revenir à la fenêtre parente.
- Maintenez le bouton gauche enfoncé et glissez n'importe où si vous préférez tracer librement une zone rectangulaire.
- Lors de la capture d'une fenêtre aux coins arrondis sous Windows 11, les 4 coins sombres d'arrière-plan sont automatiquement nettoyés vers un fond transparent (ou blanc), avec possibilité de garder ou de retirer l'ombre portée.

## Autres fonctionnalités

- Ouverture de l'écran de capture en moins de `5 ms` et notification native immédiate permettant d'ouvrir l'image d'un clic dans Snipping Tool (OCR, annotations, recadrage).
- Bascule directe vers l'enregistreur vidéo natif de Windows depuis la barre supérieure tout en conservant la zone déjà sélectionnée.
- Raccourcis clavier dédiés pour chaque mode : Sélection Intelligente, Rectangle, Fenêtre, Plein écran, Forme libre et Enregistrement vidéo. Fonctionne même sur les fenêtres exécutées en tant qu'Administrateur.
- Deux comportements après la sélection : copie directe dans le Presse-papiers, ou copie accompagnée d'un cadre à 8 poignées d'ajustement.
- Quatre styles de barre d'outils après capture et option de mémorisation de leur position.
- Pipette de couleur `#HEX` intégrée avec loupe au pixel près.
- Enregistrement automatique en PNG avec 4 formats de nommage sans écrasement : date + numéro en cas de doublon (`2026-12-02.png`, `2026-12-02 (2).png`), date et heure complètes (`2026-12-02_14-30-05.png`), `Screenshot + Date et heure` ou numérotation séquentielle (`Screenshot (1).png`).
- Synchronisation automatique avec le thème Clair / Sombre de Windows.
- Exécution discrète dans la barre d'état système (`~8 - 14 Mo` de RAM) et restitution automatique de tous les raccourcis Windows à la fermeture.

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
