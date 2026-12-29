<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Haz clic en una ventana o arrastra para seleccionar un área. Difumina texto, añade notas y graba la pantalla en Windows 11.</b></p>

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
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11 x64" />
    <img src="https://img.shields.io/badge/Core-Rust%20Win32%20%2F%20DWM-CE422B?style=flat-square&logo=rust&logoColor=white" alt="Rust Win32" />
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-MIT-64748B?style=flat-square" alt="MIT License" /></a>
  </p>

  <br />

  <p>
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe">
      <img src="../assets/download-en.svg" height="52" alt="Descargar WinPrintScreenEnhance.exe" />
    </a>
    <br />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest">Última versión</a> ·
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/SHA256SUMS.txt">SHA-256</a>
  </p>

  <br />

  <p>
    <a href="#introducción">Introducción</a> ·
    <a href="#funciones-principales">Funciones principales</a> ·
    <a href="#capturas-de-la-interfaz">Capturas de la interfaz</a> ·
    <a href="#atajos-de-ocr">Atajos de OCR</a> ·
    <a href="#instalación-y-compilación">Instalación y compilación</a>
  </p>

  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../assets/hero-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="../assets/hero-light.png" />
    <img src="../assets/hero-dark.png" width="100%" alt="Win PrintScreen Enhance" />
  </picture>
</div>

<br />

## Introducción

Pulsa Impr Pant (`Print Screen`) y apunta a una ventana. Haz clic para capturarla entera o arrastra para seleccionar solo una parte. **Win PrintScreen Enhance** permite elegir sin cambiar antes de modo.

Difumina texto y añade notas directamente en la captura. Puedes abrir la imagen en **Snipping Tool** para seguir editándola o recortar la grabación en **Video Trim**.

Gratis y de código abierto. Escrito en Rust, con OCR sin conexión incluido en un único EXE portátil de unos 13 MB. [Descargar](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe)

## Funciones principales

- **Smart Select.** Un borde luminoso resalta la ventana bajo el puntero. Usa la rueda para elegir un panel o arrastra para delimitar un área, tanto en capturas como en grabaciones.
- **Difuminado de texto con OCR.** Para ocultar tu correo al mostrar tu cuenta, activa el OCR antes de capturar. En **Auto text blur**, arrastra sobre el área. Se difuminan las letras y cifras detectadas en lugar de cubrir también las imágenes y los iconos. Revisa el resultado antes de compartirlo y repasa el texto omitido con el botón derecho pulsado.
- **Varias ventanas en una imagen.** En Smart Select o Ventana, mantén pulsada Ctrl, selecciona las ventanas y pulsa Enter. Así puedes mostrar un error junto a la configuración con el resto del escritorio transparente.
- **Esquinas redondeadas y sombras.** Elimina los restos de fondo en las esquinas, elige un fondo blanco o transparente y conserva o quita la sombra.
- **Notas rápidas.** Rodea detalles, dibuja recuadros o trazos libres y arrastra desde un punto para añadir un globo de texto. También puedes acceder desde la barra de difuminado.
- **Grabación en MP4.** Encuadra una ventana con Smart Select. Graba el audio del sistema, el micrófono o ambos, muestra u oculta el puntero y pausa cuando lo necesites.
- **Utilidades.** Obtén colores HEX con la lupa, asigna atajos a cada modo y elige el formato de los nombres de archivo.

**Consejo:** repasa el mismo texto hasta **cinco veces** para intensificar el efecto. Ajusta el tamaño del pincel en **Manual text blur**. En **Configuración → OCR**, elige palabras o bloques y aplica desenfoque suave o pixelado (4, 8, 12 o 16 px).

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

## Atajos de OCR

| Acción | Resultado |
| --- | --- |
| **Unblur text** | Pasa el pincel sobre la zona difuminada para restaurar los píxeles originales antes de terminar |
| **Blur image** | Ocultar cualquier zona. Con **Frame** arrastras un rectángulo y con **Brush** pintas libremente. **Unblur image** la recupera sin tocar el texto difuminado |
| Arrastrar con el botón derecho | Usar el pincel hasta soltar el botón y volver al modo anterior |
| `Shift` + arrastrar en Auto text blur | Cubrir toda el área, incluidas imágenes e iconos |
| `Ctrl+Z` / `Ctrl+Shift+Z` | Deshacer / Rehacer |
| `Enter` / `Esc` | Finalizar / Cancelar |

## Instalación y compilación

### 1. Versión portátil (recomendada)

1. Descargar: [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) · [GitHub Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest)
2. Ejecuta el archivo sin instalación ni permisos de administrador.

### 2. Compilar desde el código fuente

Requisitos: Windows 11 (x64) + [Rust (`stable-x86_64-pc-windows-msvc`)](https://rustup.rs/)

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

# Rust 1.94+
cargo test --locked
cargo build --release --locked --bin WinPrintScreenEnhance
```

Salida de Cargo: `target/release/WinPrintScreenEnhance.exe` (`CARGO_TARGET_DIR` → `$CARGO_TARGET_DIR/release/`).

- Versiones publicadas: `dist/WinPrintScreenEnhance.exe` + `dist/SHA256SUMS.txt`
- Versiones de prueba: `dist/test/<build>/WinPrintScreenEnhance.exe`
- [PowerShell · Dropbox](../ARCHITECTURE.md#ss-workspace)

<details>
<summary><b>Opciones de línea de comandos y almacenamiento local</b></summary>

- **Sin argumentos**: Abre la configuración o se inicia en segundo plano si se ha activado el inicio minimizado.
- `--startup` / `--tray` / `--silent`: Se inicia en la bandeja del sistema.
- `--capture` / `-c`: Abre la interfaz de captura.

**Datos locales (sin telemetría en segundo plano)**

- Configuración JSON: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\config.json`
- Registro: `HKCU\Software\PitroyTech\WinPrintScreenEnhance`
- Caché de miniaturas de notificaciones: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\Cache`
- Inicio con Windows (si se activa): `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\WinPrintScreenEnhance`
- Arquitectura e historial de cambios: [`CHANGELOG.md`](../CHANGELOG.md) · [`FEATURE_MAP.md`](FEATURE_MAP.md) · [`UI_FLOW_STATE_GRAPH.md`](UI_FLOW_STATE_GRAPH.md)

</details>

## Licencia

Publicado bajo la licencia [MIT License](../LICENSE). Copyright (c) 2026 PitroyTech.

[PP-OCRv6 Tiny + PP-OCRv5 VI Synth · Apache 2.0](../assets/OCR_MODELS.md)
