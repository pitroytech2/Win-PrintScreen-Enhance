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

Después de años realizando decenas de miles de capturas y grabaciones de pantalla por trabajo y probando casi todas las herramientas gratuitas y de pago del mercado, creé **Win PrintScreen Enhance** en Rust con un objetivo claro: **hacer que la captura y grabación de pantalla integradas en Windows 11 sean más rápidas e inteligentes, manteniendo intacto el flujo sencillo, eficaz y la interfaz nativa de siempre**.

Al pulsar `PrintScreen` o `Win + Shift + S`, la pantalla se abre en menos de `5 ms` con **Selección Inteligente (Smart Select)** tanto para fotos como para vídeo: **un clic izquierdo** captura una ventana, **`Ctrl` + clic** selecciona varias ventanas a la vez dejando el exterior transparente, y **mantener pulsado y arrastrar** recorta cualquier área libre sin elegir un modo de antemano.

Al terminar, todo conecta directamente con las herramientas nativas de Windows 11: las capturas se copian al Portapapeles, se guardan en `Pictures\Screenshots` y se abren en **Snipping Tool** (OCR preciso y anotaciones); las grabaciones se codifican por hardware en `.mp4`, se copian al Portapapeles, se guardan en `Videos\Screen Recordings` y abren directamente el editor nativo de **recorte de vídeo (Video Trim)** de Windows 11.

> [!TIP]
> Totalmente gratuito, de código abierto (MIT), sin anuncios y sin actividad de red en segundo plano. Todo cabe en un único ejecutable portátil `WinPrintScreenEnhance.exe` de `~1.4 MB` que funciona sin instalación.

## Selección Inteligente (Smart Select)

**Smart Select** funciona tanto en **Captura `[📷]`** como en **Grabación de pantalla `[🎥]`**, permitiendo cambiar entre ambos al instante conservando el área elegida:

- Al mover el cursor, el marco detecta automáticamente la ventana superior visible en esa posición. Haz clic izquierdo una vez para capturarla (o seleccionarla para grabar vídeo).
- **Mantén `Ctrl` + clic izquierdo** (en Selección Inteligente o Captura de ventana) para **elegir varias ventanas a la vez** (`#1`, `#2`…); suelta `Ctrl` para revisar y pulsa `Enter` — se respeta la superposición real entre ventanas y todo el fondo exterior queda **100 % transparente**.
- Gira la rueda del ratón para ajustar el marco al contenido interno o a subpaneles de la ventana; gira en sentido contrario para volver a la ventana principal.
- Mantén pulsado el botón izquierdo y arrastra en cualquier lugar para seleccionar libremente una región rectangular.
- Al capturar ventanas con esquinas redondeadas en Windows 11, las 4 esquinas oscuras se limpian automáticamente a fondo transparente (o blanco), con opción de mantener o quitar la sombra.

## Mejoras principales

- **Apertura en `< 5 ms` y notificaciones nativas:** Muestra una notificación nativa de Windows 11 con vista previa tras capturar o grabar para abrir la imagen en Snipping Tool (OCR, anotaciones) o el vídeo en el editor Trim con un clic.
- **Grabador de pantalla MP4 por hardware:** Graba vídeo H.264 a `30 FPS` + audio AAC estéreo a `48 kHz` mediante Media Foundation y WASAPI, con controles en vivo para audio del sistema y micrófono, pausa/reanudación sin desfase, opción de mostrar u ocultar el cursor y barra flotante invisible en la grabación.
- **Carpetas y flujo independientes para foto y vídeo:** Guarda capturas en `Pictures\Screenshots` y grabaciones en `Videos\Screen Recordings` (con 4 formatos de nombre sin sobrescritura); **Video Trim** se abre automáticamente al terminar de grabar sin afectar la configuración de capturas rápidas.
- **Atajos por modo y opción multiventana:** 6 ranuras independientes de atajos (funcionan incluso sobre ventanas de Administrador) e interruptor para la captura multiventana con `Ctrl + clic` en la pestaña Atajos.
- **Estilo de bordes y selector `#HEX`:** Colores de borde independientes para captura (`#0078D4`) y grabación (`#F43F5E`), línea continua o discontinua, brillo ajustable (`40 %` por defecto), 4 estilos de barra y selector de color `#HEX` con lupa de píxeles.
- **Integración limpia en el sistema:** Solo `~8 - 14 MB` de RAM en la bandeja del sistema (respeta si el icono se oculta en el menú `^`), autorreparación de la ruta de inicio con Windows al mover el `.exe` portátil, actualizador manual con verificación SHA-256 y restauración inmediata de las teclas nativas de Windows al pausar o salir.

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
