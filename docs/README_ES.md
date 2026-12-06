<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Mejora la captura y grabación de pantalla integradas en Windows 11 para hacerlas más rápidas e inteligentes, manteniendo el flujo sencillo, eficaz y la interfaz nativa de siempre.</b></p>

  <p>
    <a href="../README.md">English</a> ·
    <a href="README_VI.md">Tiếng Việt</a> ·
    <a href="README_ZH-CN.md">简体中文</a> ·
    <a href="README_ZH-TW.md">繁體中文</a> ·
    <a href="README_JA.md">日本語</a> ·
    <a href="README_KO.md">한국어</a> ·
    <b>Español</b> ·
    <a href="README_FR.md">Français</a> ·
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

## Introducción

Las herramientas integradas de Windows 11 gestionan muy bien la etapa posterior (**Snipping Tool** ofrece un OCR preciso y edición básica cómoda, mientras que **Video Trim** recorta vídeos de forma rápida y sencilla); su único punto débil es la falta de selección inteligente de objetos, captura multiventana y opciones de personalización a gusto del usuario.

**Win PrintScreen Enhance** resuelve todas esas carencias y mantiene intacta la excelente etapa de edición nativa de Windows.

Escrito en Rust, es ultraligero (`~1.4 MB` portátil, sin instalación ni actividad en red), rápido y estable, listo para sustituir por completo al capturador original de Windows 11.

## Mejoras principales

- **Smart Select (para Captura y Grabación):** Detecta automáticamente las ventanas bajo el cursor — un clic selecciona la ventana, la rueda ajusta a paneles internos y arrastrar recorta un área libre sin cambiar de modo antes.
- **Captura multiventana con `Ctrl + clic`:** Mantén `Ctrl`, selecciona varias ventanas y pulsa `Enter` — todo el fondo exterior queda 100 % transparente automáticamente.
- **Bordes redondeados limpios:** Limpia las 4 esquinas oscuras de las ventanas de Windows 11 a fondo transparente (o blanco), con opción de mantener o quitar la sombra.
- **Grabador MP4 integrado:** Codificación por hardware H.264/AAC (audio del sistema + micrófono, pausa sin desfase, mostrar/ocultar cursor); al detener guarda en `Videos\Screen Recordings`, copia al Portapapeles y abre **Video Trim** directamente.
- **Personalización práctica:** 6 atajos independientes por modo (funcionan sobre ventanas de Administrador), selector de color `#HEX`, 4 formatos de nombre de archivo, colores de borde/línea discontinua/brillo separados para foto y vídeo, y restauración inmediata de los atajos de Windows al pausar o salir.

## Capturas de la interfaz

<table>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-2.png" alt="Capture" /><br />
      <sub><b>Captura: Selección Inteligente, esquinas y sombra</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-3.png" alt="After capture" /><br />
      <sub><b>Después de capturar: Notificaciones y formatos de nombre</b></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-1.png" alt="Shortcuts" /><br />
      <sub><b>Atajos: Teclas del sistema y 6 atajos por modo</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-4.png" alt="Appearance" /><br />
      <sub><b>Apariencia: Tema Claro / Oscuro y 4 barras</b></sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="../image/wpe-eng-5.png" width="52%" alt="General" /><br />
      <sub><b>General: Idioma, bandeja del sistema y configuración</b></sub>
    </td>
  </tr>
</table>

## Descarga y compilación

Descarga [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) desde [Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest) y ejecútalo directamente.

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

cargo test
cargo build --release --bin WinPrintScreenEnhance
```

## Licencia

Publicado bajo la licencia [MIT License](../LICENSE). Copyright (c) 2026 PitroyTech.
