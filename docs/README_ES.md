<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Mejora nativa y ultraligera en Rust para PrintScreen en Windows 11: añade Selección Inteligente (clic para ventana, arrastrar para área) y funciones prácticas para superar a la herramienta integrada.</b></p>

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

## Por qué creé este programa

Después de años tomando decenas de miles de capturas de pantalla por trabajo y probando casi todas las aplicaciones de captura gratuitas y de pago más conocidas, me cansé de la herramienta integrada de Windows y escribí **Win PrintScreen Enhance** en Rust, reuniendo solo lo que realmente aporta valor en el día a día.

La aplicación es ultraligera y se siente totalmente nativa en Windows 11, incorporando la función clave que a Windows aún le falta: **Selección Inteligente (Smart Select)**. Basta con pulsar capturar y el programa detecta automáticamente tu intención: **un clic izquierdo** captura la ventana bajo el cursor, y **mantener pulsado y arrastrar** selecciona un área libre, sin elegir modos de antemano.

¿Por qué mantenerlo tan fiel a la aplicación original de Windows? Porque la herramienta nativa de Windows 11 solo falla *al capturar*, mientras que **después de la captura ya es excelente**, con un OCR muy preciso y una edición básica limpia. Por eso **Win PrintScreen Enhance** conserva intacta toda la etapa posterior nativa de Windows y mejora el momento de captura con Selección Inteligente y funciones prácticas, tal como indica su nombre.

> [!TIP]
> Totalmente gratuito, de código abierto (MIT), sin anuncios y 100% sin conexión a internet. Todo cabe en un único archivo portátil `WinPrintScreenEnhance.exe` de `~1.2 MB` que funciona sin instalación.

## Selección Inteligente (Smart Select)

El punto más fuerte del programa es la **Selección Inteligente**. Al pulsar `PrintScreen` o `Win + Shift + S`, actúas directamente en pantalla sin elegir un modo por adelantado:

- Al mover el cursor, el marco detecta automáticamente la ventana visible superior en esa posición. Haz clic izquierdo una vez para capturar esa ventana al instante.
- Gira la rueda del ratón para ajustar el marco al área interna o a subpaneles de la ventana; gira en sentido contrario para volver a la ventana principal.
- Mantén pulsado el botón izquierdo y arrastra en cualquier lugar si prefieres recortar una región rectangular personalizada.
- Al capturar ventanas con esquinas redondeadas en Windows 11, las 4 esquinas oscuras del fondo se limpian automáticamente a fondo transparente (o blanco), con opción para mantener o quitar la sombra de la ventana.

## Otras funciones

- Abre la capa de captura en menos de `5 ms` y muestra una notificación nativa de Windows al terminar para abrir la imagen directamente en Snipping Tool (OCR, anotaciones, recorte).
- Botón directo en la barra superior para cambiar al grabador de vídeo nativo de Windows conservando el área seleccionada.
- Atajos de teclado independientes para cada modo: Selección Inteligente, Rectángulo, Ventana, Pantalla completa, Forma libre y Grabación de vídeo. Funciona incluso sobre ventanas con permisos de Administrador.
- Dos flujos tras seleccionar el área: copiar directamente al Portapapeles, o copiar y mostrar 8 puntos de ajuste para retocar los bordes.
- Cuatro estilos de barra de herramientas tras la captura y opción para recordar su posición.
- Selector de color `#HEX` integrado con lupa de píxeles.
- Guardado automático en PNG con 4 formatos de nombre sin sobrescritura: fecha con número en duplicados (`2026-12-02.png`, `2026-12-02 (2).png`), fecha y hora completas (`2026-12-02_14-30-05.png`), `Screenshot + Fecha y hora` o numeración secuencial (`Screenshot (1).png`).
- Sincronización automática con el modo Claro / Oscuro de Windows.
- Residente ligero en la bandeja del sistema (`~8 - 14 MB` RAM) y restauración automática de todos los atajos de Windows al cerrar la aplicación.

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
