<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Torna a captura de tela e a gravação de vídeo nativas do Windows 11 mais rápidas e inteligentes, mantendo o fluxo simples, eficiente e a interface familiar padrão.</b></p>

  <p>
    <a href="../README.md">English</a> ·
    <a href="README_VI.md">Tiếng Việt</a> ·
    <a href="README_ZH-CN.md">简体中文</a> ·
    <a href="README_ZH-TW.md">繁體中文</a> ·
    <a href="README_JA.md">日本語</a> ·
    <a href="README_KO.md">한국어</a> ·
    <a href="README_ES.md">Español</a> ·
    <a href="README_FR.md">Français</a> ·
    <a href="README_DE.md">Deutsch</a> ·
    <b>Português</b> ·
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

## Apresentação

As ferramentas padrão do Windows 11 já mandam muito bem no pós-captura (o **Snipping Tool** tem OCR preciso e edição básica fácil de usar, e o **Video Trim** corta vídeos de forma rápida e simples); o único ponto fraco é a falta de seleção inteligente de objetos, captura de várias janelas e opções para personalizar do seu jeito.

O **Win PrintScreen Enhance** resolve todos esses pontos e mantém intacta a excelente etapa de pós-edição nativa do Windows.

Escrito em Rust, o programa é extremamente leve (`~1.4 MB` portátil, sem instalação nem conexões em segundo plano), rápido e estável, pronto para substituir por completo o capturador nativo do Windows 11.

## Principais melhorias

- **Smart Select (para Captura e Gravação):** Detecta automaticamente as janelas sob o cursor — um clique seleciona a janela, a roda do mouse foca em painéis internos e arrastar recorta uma área livre sem precisar mudar de modo antes.
- **Captura multijanela com `Ctrl + clique`:** Segure `Ctrl`, clique em várias janelas e aperte `Enter` — todo o fundo externo fica 100% transparente automaticamente.
- **Cantos arredondados limpos:** Remove os 4 cantos escuros das janelas do Windows 11 para fundo transparente (ou branco), com opção de manter ou tirar a sombra.
- **Gravador MP4 integrado:** Codificação por hardware H.264/AAC (áudio do sistema + microfone, pausa sem atraso, exibir/ocultar cursor); ao parar, salva em `Videos\Screen Recordings`, copia para a Área de Transferência e abre o **Video Trim** na hora.
- **Personalização na medida certa:** 6 atalhos independentes por modo (funcionam sobre janelas de Administrador), conta-gotas `#HEX`, 4 formatos de nome de arquivo, cores de borda/tracejado/brilho separados para foto e vídeo, e devolução imediata dos atalhos do Windows ao pausar ou sair.

## Capturas da interface

<table>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-2.png" alt="Capture" /><br />
      <sub><b>Captura: Seleção Inteligente, cantos e sombra</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-3.png" alt="After capture" /><br />
      <sub><b>Após capturar: Notificações e formatos de arquivo</b></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-1.png" alt="Shortcuts" /><br />
      <sub><b>Atalhos: Teclas do sistema e 6 atalhos por modo</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-4.png" alt="Appearance" /><br />
      <sub><b>Aparência: Tema Claro / Escuro e 4 barras</b></sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="../image/wpe-eng-5.png" width="52%" alt="General" /><br />
      <sub><b>Geral: Idioma, bandeja do sistema e armazenamento</b></sub>
    </td>
  </tr>
</table>

## Download e compilação

Baixe [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) em [Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest) e execute diretamente.

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

cargo test
cargo build --release --bin WinPrintScreenEnhance
```

## Licença

Distribuído gratuitamente sob a licença [MIT License](../LICENSE). Copyright (c) 2026 PitroyTech.
