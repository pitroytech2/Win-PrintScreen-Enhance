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

Depois de anos fazendo dezenas de milhares de capturas e gravações de tela no trabalho e testando praticamente todos os programas gratuitos e pagos disponíveis, criei o **Win PrintScreen Enhance** em Rust com um foco direto: **deixar a captura de tela e a gravação de vídeo do Windows 11 mais rápidas e inteligentes, mantendo exatamente o fluxo simples, eficiente e a interface nativa familiar do sistema**.

Ao pressionar `PrintScreen` ou `Win + Shift + S`, a tela abre em menos de `5 ms` com **Seleção Inteligente (Smart Select)** tanto para fotos quanto para vídeo: **um clique esquerdo** captura uma janela, **segurar `Ctrl` + clique** seleciona várias janelas de uma só vez com fundo externo transparente, e **segurar e arrastar** recorta qualquer área personalizada sem precisar trocar de modo antes.

Ao finalizar, tudo segue direto para as ótimas ferramentas nativas do Windows 11: as capturas vão para a Área de Transferência, salvam em `Pictures\Screenshots` e abrem no **Snipping Tool** (OCR preciso e anotações); as gravações são codificadas via hardware em `.mp4`, copiadas para a Área de Transferência, salvas em `Videos\Screen Recordings` e abertas direto no editor nativo de **corte de vídeo (Video Trim)** do Windows 11.

> [!TIP]
> Totalmente gratuito, de código aberto (MIT), sem anúncios e sem conexões em segundo plano. O aplicativo inteiro cabe em um único executável portátil `WinPrintScreenEnhance.exe` de cerca de `1.4 MB` que roda sem instalação.

## Seleção Inteligente (Smart Select)

O **Smart Select** funciona tanto em **Captura `[📷]`** quanto em **Gravação de tela `[🎥]`**, permitindo alternar entre os dois instantaneamente mantendo a região escolhida:

- Mova o cursor para qualquer ponto e a borda identifica automaticamente a janela visível no topo. Um clique esquerdo captura essa janela na hora (ou a define como área de gravação).
- **Segure `Ctrl` + clique esquerdo** (nos modos Seleção Inteligente ou Janela) para **selecionar várias janelas ao mesmo tempo** (`#1`, `#2`…); solte `Ctrl` para conferir e aperte `Enter` — a sobreposição real entre as janelas é mantida e tudo fora delas fica **100% transparente**.
- Gire a roda do mouse para restringir o quadro ao conteúdo interno ou a subpainéis da janela; gire ao contrário para retornar à janela principal.
- Segure o botão esquerdo e arraste em qualquer lugar para traçar livremente uma área retangular.
- Em janelas de cantos arredondados do Windows 11, os 4 cantos escuros do fundo são limpos automaticamente para transparente (ou branco), com opção de manter ou remover a sombra.

## Principais melhorias

- **Abertura em `< 5 ms` e notificações nativas:** Exibe uma notificação nativa do Windows 11 com prévia logo após capturar ou gravar para abrir a imagem no Snipping Tool (OCR, anotações) ou o vídeo no editor Trim com um clique.
- **Gravador de tela MP4 acelerado por hardware:** Grava vídeo H.264 a `30 FPS` + áudio AAC estéreo a `48 kHz` via Media Foundation e WASAPI, com botões ao vivo para áudio do sistema e microfone, pausa/retomada sem atraso de som, opção de exibir ou ocultar o cursor e barra flutuante invisível na gravação.
- **Pastas e ajustes independentes para foto e vídeo:** Salva capturas em `Pictures\Screenshots` e gravações em `Videos\Screen Recordings` (4 formatos de nome sem sobrescrita); o **Video Trim** abre automaticamente após gravar sem interferir nas capturas rápidas da Área de Transferência.
- **Atalhos por modo e captura multijanela:** 6 atalhos independentes (funcionam inclusive sobre janelas de Administrador) e chave dedicada para a seleção multijanela `Ctrl + clique` na aba Atalhos.
- **Estilo de bordas e conta-gotas `#HEX`:** Cores de borda separadas para foto (`#0078D4`) e vídeo (`#F43F5E`), linha sólida ou tracejada, brilho ajustável (`40%` por padrão), 4 estilos de barra e conta-gotas `#HEX` com lupa de pixels.
- **Integração leve e limpa:** Usa apenas `~8 - 14 MB` de RAM na bandeja do sistema (respeita quando o ícone é guardado no menu oculto `^`), corrige automaticamente o caminho de inicialização com o Windows ao mover o `.exe` portátil, inclui atualizador manual verificado por SHA-256 e devolve imediatamente os atalhos originais do Windows ao pausar ou sair.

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
