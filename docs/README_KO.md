<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>창을 클릭하거나 드래그해 영역을 선택하세요. Windows 11에서 텍스트를 흐리게 처리하고 주석을 추가하거나 화면을 녹화할 수 있습니다.</b></p>

  <p>
    <a href="../README.md">English</a> ·
    <a href="README_VI.md">Tiếng Việt</a> ·
    <a href="README_ZH-CN.md">简体中文</a> ·
    <a href="README_ZH-TW.md">繁體中文</a> ·
    <a href="README_JA.md">日本語</a> ·
    <b>한국어</b> ·
    <a href="README_ES.md">Español</a> ·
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
      <img src="../assets/download-en.svg" height="52" alt="다운로드 WinPrintScreenEnhance.exe" />
    </a>
    <br />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest">최신 릴리스</a> ·
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/SHA256SUMS.txt">SHA-256</a>
  </p>

  <br />

  <p>
    <a href="#소개">소개</a> ·
    <a href="#주요-기능">주요 기능</a> ·
    <a href="#인터페이스-미리보기">인터페이스 미리보기</a> ·
    <a href="#ocr-단축키">OCR 단축키</a> ·
    <a href="#설치-및-빌드">설치 및 빌드</a>
  </p>

  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../assets/hero-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="../assets/hero-light.png" />
    <img src="../assets/hero-dark.png" width="100%" alt="Win PrintScreen Enhance" />
  </picture>
</div>

<br />

## 소개

`Print Screen` 키를 누르고 원하는 창에 포인터를 놓습니다. 클릭하면 창 전체를, 드래그하면 선택한 부분만 캡처합니다. **Win PrintScreen Enhance**에서는 미리 모드를 바꿀 필요가 없습니다.

캡처한 이미지에서 바로 텍스트를 흐리게 처리하고 주석을 추가할 수 있습니다. 추가 편집은 **Snipping Tool**에서, 녹화 영상 자르기는 **Video Trim**에서 할 수 있습니다.

Rust로 작성한 무료 오픈 소스 프로그램입니다. 약 13 MB의 휴대용 EXE 파일 하나에 오프라인 OCR이 포함되어 있습니다. [다운로드](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe)

## 주요 기능

- **Smart Select**: 포인터 아래의 창이 밝은 테두리로 표시됩니다. 마우스 휠로 내부 패널을 선택하거나 드래그해 영역을 지정합니다. 캡처와 녹화 모두 지원합니다.
- **OCR 텍스트 흐림 처리**: 계정 화면에서 이메일 주소를 가리려면 캡처 전에 OCR을 켭니다. **Auto text blur**에서 영역을 드래그하면 이미지와 아이콘을 포함한 전체 영역 대신 감지된 문자와 숫자에 흐림 효과를 적용합니다. 공유 전에 결과를 확인하고 빠진 글자는 마우스 오른쪽 버튼으로 드래그해 가립니다.
- **여러 창을 한 이미지로 캡처**: Smart Select 또는 창 모드에서 Ctrl을 누른 채 창을 차례로 클릭하고 Enter를 누릅니다. 오류 대화 상자와 설정 창을 함께 캡처하면 나머지 배경은 투명해집니다.
- **둥근 모서리와 그림자**: 모서리에 남은 배경을 제거합니다. 흰색 또는 투명 배경을 선택하고 그림자를 유지하거나 제거할 수 있습니다.
- **빠른 주석**: 원이나 사각형을 그리거나 자유롭게 선을 긋고, 설명할 지점에서 드래그해 말풍선을 만듭니다. 흐림 도구 모음에서도 열 수 있습니다.
- **MP4 녹화**: Smart Select로 창에 맞춰 녹화 영역을 지정합니다. 시스템 소리와 마이크 중 하나 또는 둘 다 녹음하고 포인터 표시와 일시 정지를 제어합니다.
- **편의 기능**: 돋보기로 HEX 색상 코드를 확인하고 모드별 단축키와 자동 저장 파일 이름 형식을 설정합니다.

**팁**: 같은 텍스트에 최대 **5회**까지 효과를 적용해 더 흐리게 만들 수 있습니다. **Manual text blur**에서 브러시 크기를 조절합니다. **설정 → OCR**에서 단어 또는 블록 단위로 부드러운 흐림이나 모자이크(4, 8, 12, 16 px)를 선택합니다.

## 인터페이스 미리보기

<table>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-2.png" alt="Capture" /><br />
      <sub><b>캡처 설정: 스마트 선택, 둥근 모서리 및 창 그림자</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-3.png" alt="After capture" /><br />
      <sub><b>캡처 후: 알림, 파일 이름 형식 및 저장 폴더</b></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-1.png" alt="Shortcuts" /><br />
      <sub><b>단축키: 시스템 키 및 모드별 개별 단축키</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-eng-4.png" alt="Appearance" /><br />
      <sub><b>모양: 라이트 / 다크 동기화 및 4가지 툴바</b></sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="../image/wpe-eng-5.png" width="52%" alt="General" /><br />
      <sub><b>일반: 표시 언어, 시스템 트레이 및 설정 저장소</b></sub>
    </td>
  </tr>
</table>

## OCR 단축키

| 조작 | 결과 |
| --- | --- |
| **Unblur text** | 편집을 마치기 전에 흐려진 영역을 브러시로 문질러 원본 픽셀을 복원합니다 |
| **Blur image** | 원하는 부분을 가립니다. **Frame**은 사각형을 드래그하고 **Brush**는 자유롭게 칠합니다. **Unblur image**로 되돌려도 흐려진 텍스트는 그대로 유지됩니다 |
| 마우스 오른쪽 버튼으로 드래그 | 임시로 브러시를 사용하고 버튼을 놓으면 이전 모드로 복귀 |
| `Shift` + Auto text blur에서 드래그 | 이미지와 아이콘을 포함한 전체 영역 가리기 |
| `Ctrl+Z` / `Ctrl+Shift+Z` | 실행 취소 / 다시 실행 |
| `Enter` / `Esc` | 완료 / 취소 |

## 설치 및 빌드

### 1. 휴대용 실행 파일(권장)

1. 다운로드: [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) · [GitHub Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest)
2. 설치나 관리자 권한 없이 파일을 직접 실행합니다.

### 2. 소스에서 빌드

필수 환경: Windows 11 (x64) + [Rust (`stable-x86_64-pc-windows-msvc`)](https://rustup.rs/)

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

# Rust 1.94+
cargo test --locked
cargo build --release --locked --bin WinPrintScreenEnhance
```

Cargo 출력: `target/release/WinPrintScreenEnhance.exe` (`CARGO_TARGET_DIR` → `$CARGO_TARGET_DIR/release/`).

- 정식 버전: `dist/WinPrintScreenEnhance.exe` + `dist/SHA256SUMS.txt`
- 테스트 버전: `dist/test/<build>/WinPrintScreenEnhance.exe`
- [PowerShell · Dropbox](../ARCHITECTURE.md#ss-workspace)

<details>
<summary><b>명령줄 옵션 및 로컬 저장 위치</b></summary>

- **인수 없음**: 설정 창을 엽니다. 최소화하여 시작하도록 설정한 경우 창을 숨긴 채 시작합니다.
- `--startup` / `--tray` / `--silent`: 시스템 트레이에서 시작합니다.
- `--capture` / `-c`: 캡처 화면을 바로 엽니다.

**로컬 저장소(백그라운드 원격 분석 없음)**

- JSON 설정: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\config.json`
- 레지스트리 설정: `HKCU\Software\PitroyTech\WinPrintScreenEnhance`
- 알림 썸네일 캐시: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\Cache`
- Windows 시작 시 자동 실행(활성화한 경우): `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\WinPrintScreenEnhance`
- 구조 및 변경 이력: [`CHANGELOG.md`](../CHANGELOG.md) · [`FEATURE_MAP.md`](FEATURE_MAP.md) · [`UI_FLOW_STATE_GRAPH.md`](UI_FLOW_STATE_GRAPH.md)

</details>

## 라이선스

[MIT License](../LICENSE)에 따라 무료로 배포됩니다. Copyright (c) 2026 PitroyTech.

[PP-OCRv6 Tiny + PP-OCRv5 VI Synth · Apache 2.0](../assets/OCR_MODELS.md)
