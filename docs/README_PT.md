<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Clique em uma janela ou arraste para selecionar uma área. Desfoque textos, adicione notas e grave a tela no Windows 11.</b></p>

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
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11 x64" />
    <img src="https://img.shields.io/badge/Core-Rust%20Win32%20%2F%20DWM-CE422B?style=flat-square&logo=rust&logoColor=white" alt="Rust Win32" />
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-MIT-64748B?style=flat-square" alt="MIT License" /></a>
  </p>

  <br />

  <p>
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe">
      <img src="../assets/download-en.svg" height="52" alt="Baixar WinPrintScreenEnhance.exe" />
    </a>
    <br />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest">Versão mais recente</a> ·
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/SHA256SUMS.txt">SHA-256</a>
  </p>

  <br />

  <p>
    <a href="#apresentação">Apresentação</a> ·
    <a href="#principais-recursos">Principais recursos</a> ·
    <a href="#capturas-da-interface">Capturas da interface</a> ·
    <a href="#atalhos-de-ocr">Atalhos de OCR</a> ·
    <a href="#instalação-e-compilação">Instalação e compilação</a>
  </p>

  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../assets/hero-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="../assets/hero-light.png" />
    <img src="../assets/hero-dark.png" width="100%" alt="Win PrintScreen Enhance" />
  </picture>
</div>

<br />

## Apresentação

Pressione `Print Screen` e aponte para uma janela. Clique para capturá-la por inteiro ou arraste para selecionar apenas uma parte. Com o **Win PrintScreen Enhance**, não é preciso mudar de modo antes de começar.

Desfoque textos e adicione notas na própria captura. Para continuar a edição, abra a imagem no **Snipping Tool** ou corte a gravação no **Video Trim**.

Gratuito e de código aberto. Escrito em Rust, com OCR offline em um único EXE portátil de cerca de 13 MB. [Baixar](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe)

## Principais recursos

- **Smart Select.** Uma borda iluminada destaca a janela sob o ponteiro. Use a roda do mouse para selecionar um painel ou arraste para definir a área, tanto em capturas quanto em gravações.
- **Desfoque de texto com OCR.** Para ocultar seu e-mail ao mostrar a conta, ative o OCR antes da captura. Em **Auto text blur**, arraste sobre a área. O recurso procura letras e números em vez de desfocar também as imagens e os ícones. Confira antes de compartilhar e use o botão direito para passar o pincel sobre o texto que restar.
- **Várias janelas na mesma imagem.** Em Smart Select ou Janela, segure Ctrl, clique nas janelas e pressione Enter. Assim, é possível mostrar um erro e as configurações lado a lado, deixando o restante da área de trabalho transparente.
- **Cantos arredondados e sombras.** Remova resíduos do fundo nos cantos, escolha um fundo branco ou transparente e mantenha ou remova a sombra.
- **Notas rápidas.** Circule detalhes, desenhe retângulos ou à mão livre e arraste a partir de um ponto para adicionar um balão de texto. Acesse também pela barra de desfoque.
- **Gravação em MP4.** Enquadre a janela com Smart Select. Grave o áudio do sistema, o microfone ou ambos, mostre ou oculte o ponteiro e pause quando precisar.
- **Utilitários.** Obtenha cores HEX com a lupa, configure atalhos por modo e escolha o padrão dos nomes de arquivo.

**Dica:** passe sobre o texto até **cinco vezes** para aumentar o desfoque. Ajuste o tamanho do pincel em **Manual text blur**. Em **Configurações → OCR**, escolha palavras ou blocos e aplique desfoque suave ou pixelização (4, 8, 12 ou 16 px).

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

## Atalhos de OCR

| Ação | Resultado |
| --- | --- |
| **Unblur text** | Antes de concluir, passe o pincel na área desfocada para restaurar os pixels originais |
| **Blur image** | Ocultar qualquer área. Use **Frame** para arrastar um retângulo ou **Brush** para pintar livremente. **Unblur image** restaura a área sem alterar o texto desfocado |
| Arrastar com o botão direito | Usar o pincel temporariamente e voltar ao modo anterior ao soltar |
| `Shift` + arrastar em Auto text blur | Cobrir toda a área, incluindo imagens e ícones |
| `Ctrl+Z` / `Ctrl+Shift+Z` | Desfazer / Refazer |
| `Enter` / `Esc` | Concluir / Cancelar |

## Instalação e compilação

### 1. Versão portátil (recomendada)

1. Baixar: [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) · [GitHub Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest)
2. Execute o arquivo sem instalação nem privilégios de administrador.

### 2. Compilar a partir do código-fonte

Requisitos: Windows 11 (x64) + [Rust (`stable-x86_64-pc-windows-msvc`)](https://rustup.rs/)

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

# Rust 1.94+
cargo test --locked
cargo build --release --locked --bin WinPrintScreenEnhance
```

Saída do Cargo: `target/release/WinPrintScreenEnhance.exe` (`CARGO_TARGET_DIR` → `$CARGO_TARGET_DIR/release/`).

- Versões publicadas: `dist/WinPrintScreenEnhance.exe` + `dist/SHA256SUMS.txt`
- Versões de teste: `dist/test/<build>/WinPrintScreenEnhance.exe`
- [PowerShell · Dropbox](../ARCHITECTURE.md#ss-workspace)

<details>
<summary><b>Opções de linha de comando e armazenamento local</b></summary>

- **Sem argumentos**: Abre as configurações ou inicia em segundo plano se a inicialização minimizada estiver ativa.
- `--startup` / `--tray` / `--silent`: Inicia na bandeja do sistema.
- `--capture` / `-c`: Abre a interface de captura.

**Dados locais (sem telemetria em segundo plano)**

- Configuração JSON: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\config.json`
- Registro: `HKCU\Software\PitroyTech\WinPrintScreenEnhance`
- Cache de miniaturas de notificações: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\Cache`
- Inicialização com o Windows (se ativada): `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\WinPrintScreenEnhance`
- Arquitetura e histórico de alterações: [`CHANGELOG.md`](../CHANGELOG.md) · [`FEATURE_MAP.md`](FEATURE_MAP.md) · [`UI_FLOW_STATE_GRAPH.md`](UI_FLOW_STATE_GRAPH.md)

</details>

## Licença

Distribuído gratuitamente sob a licença [MIT License](../LICENSE). Copyright (c) 2026 PitroyTech.

[PP-OCRv6 Tiny + PP-OCRv5 VI Synth · Apache 2.0](../assets/OCR_MODELS.md)
