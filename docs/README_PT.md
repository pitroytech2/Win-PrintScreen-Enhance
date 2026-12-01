<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Utilitário leve e rápido de captura de tela para Windows 11 com Seleção Inteligente e integração direta com o OCR da Ferramenta de Captura.</b></p>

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
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest"><img src="https://img.shields.io/badge/Release-v0.8.0-107C10?style=flat-square&logo=github" alt="Release v0.8.0" /></a>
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

## Por que criei este programa

Criei este software porque me incomodava muito a lentidão e a falta de praticidade do capturador padrão do Windows, que sempre obriga a escolher o tipo de captura antes e demora para abrir. Por outro lado, gosto muito das etapas seguintes do próprio Windows, principalmente do reconhecimento de texto (OCR) e da interface simples da Ferramenta de Captura (Snipping Tool).

Por isso desenvolvi o **Win PrintScreen Enhance** para corrigir quase todos os pontos fracos da ferramenta nativa: resposta imediata, **Seleção Inteligente**, diversas opções comparáveis a programas pagos e a mesma interface simples e direta do Windows.

> [!TIP]
> Totalmente gratuito, de código aberto, sem anúncios e 100% offline. O aplicativo inteiro é um único arquivo portátil `WinPrintScreenEnhance.exe` de cerca de `1.1 MB` que roda sem instalação.

## Seleção Inteligente (Smart Select)

O recurso mais forte é a **Seleção Inteligente**. Ao pressionar `PrintScreen` ou `Win + Shift + S`, você age direto na tela sem precisar escolher um modo antes:

- Mova o cursor para qualquer lugar e a borda identifica automaticamente a janela visível no topo daquela posição. Clique uma vez com o botão esquerdo para capturar essa janela na hora.
- Gire a roda do mouse para reduzir a seleção ao conteúdo interno ou a subpainéis da janela; gire ao contrário para voltar à janela principal.
- Segure o botão esquerdo e arraste em qualquer ponto caso prefira selecionar livremente uma área retangular.
- Ao capturar janelas com cantos arredondados no Windows 11, os 4 cantos escuros do fundo são limpos automaticamente para transparente (ou branco), com opção de manter ou remover a sombra da janela.

## Outros recursos

- Abre a tela de captura em menos de `5 ms` e exibe uma notificação nativa do Windows logo após capturar para abrir a imagem direto no Snipping Tool (OCR, marcações e corte).
- Alternância direta na barra superior para o gravador de vídeo nativo do Windows mantendo a área selecionada.
- Atalhos exclusivos para cada modo: Seleção Inteligente, Retângulo, Janela, Tela inteira, Forma livre e Gravação de tela. Funciona inclusive sobre janelas abertas como Administrador.
- Dois modos após selecionar a área: copiar direto para a Área de Transferência, ou copiar e exibir 8 alças para ajuste fino.
- Quatro estilos de barra pós-captura com opção para lembrar a posição da barra.
- Conta-gotas de cores `#HEX` integrado com lupa de pixels.
- Salvamento automático em PNG com 4 formatos de nome sem sobrescrita: data + número em duplicados (`2026-12-02.png`, `2026-12-02 (2).png`), data e hora completas (`2026-12-02_14-30-05.png`), `Screenshot + Data e hora` ou numeração sequencial (`Screenshot (1).png`).
- Sincronização automática com o tema Claro / Escuro do Windows.
- Execução leve na bandeja do sistema (`~8 - 14 MB` de RAM) e devolução automática de todas as teclas padrão ao Windows ao fechar o programa.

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
