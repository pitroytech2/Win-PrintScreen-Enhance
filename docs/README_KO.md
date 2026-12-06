<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Windows 11 기본 화면 캡처와 화면 녹화를 더 빠르고 스마트하게 업그레이드하면서, 기본의 간결하고 효율적인 흐름과 가장 익숙한 인터페이스를 그대로 유지합니다.</b></p>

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

## 소개

수년간 업무에서 수만 번의 화면 캡처와 녹화를 하며 거의 모든 유·무료 캡처 도구를 써본 뒤, **Windows 11 기본 도구의 간결하고 효율적인 흐름과 익숙한 순정 인터페이스는 그대로 유지하면서 화면 캡처와 녹화를 더 빠르고 스마트하게 업그레이드하기 위해** Rust로 **Win PrintScreen Enhance**를 만들었습니다.

`PrintScreen` 또는 `Win + Shift + S`를 누르면 `5 ms` 이내에 화면이 열리며 사진과 녹화 모두에서 **스마트 선택(Smart Select)**이 작동합니다. 모드를 미리 고를 필요 없이 **왼쪽 클릭 한 번**이면 창 선택, **`Ctrl`을 누른 채 클릭**하면 여러 창 동시 캡처(창 바깥 배경 자동 투명화), **왼쪽 버튼을 누른 채 드래그**하면 원하는 영역 선택이 바로 실행됩니다.

캡처나 녹화가 끝나면 Windows 11의 뛰어난 순정 후처리 도구로 자연스럽게 이어집니다. 스크린샷은 클립보드 복사 및 `Pictures\Screenshots` 저장과 함께 **Snipping Tool**(정확한 OCR 텍스트 추출 및 주석)로 열리고, 화면 녹화는 하드웨어 `.mp4` 인코딩 후 클립보드 복사 및 `Videos\Screen Recordings`에 저장되며 Windows 기본 **비디오 자르기(Video Trim)** 편집기가 바로 열립니다.

> [!TIP]
> 완전 무료 오픈소스(MIT)이며 광고나 백그라운드 네트워크 연결이 전혀 없습니다. 약 `1.4 MB` 크기의 단일 포터블 실행 파일(`WinPrintScreenEnhance.exe`) 하나로 설치 없이 바로 실행됩니다.

## 스마트 선택 (Smart Select)

**스마트 선택**은 **스크린샷 `[📷]`**과 **화면 녹화 `[🎥]`** 모두에서 작동하며, 선택한 영역을 그대로 유지한 채 두 모드를 즉시 오갈 수 있습니다:

- 커서를 움직이면 해당 위치의 최상단 창을 자동으로 감지하며, 왼쪽 클릭 한 번으로 캡처하거나 녹화 영역으로 지정합니다.
- **`Ctrl` + 왼쪽 클릭**(스마트 선택 및 창 캡처 모드)으로 **여러 창을 동시에 선택**(`#1`, `#2`…)할 수 있습니다. `Ctrl`을 떼어 확인한 뒤 `Enter`를 누르면 창들의 실제 겹침 상태는 그대로 유지하고 선택된 창 바깥의 모든 배경을 **100% 투명**하게 처리합니다.
- 마우스 휠을 굴려 창 내부 콘텐츠 영역이나 하위 패널로 범위를 좁히고, 반대로 굴려 상위 창으로 돌아갑니다.
- 아무 곳에서나 왼쪽 버튼을 누른 채 드래그하면 자유로운 사각형 영역 선택으로 전환됩니다.
- Windows 11의 둥근 모서리 창 캡처 시 네 모서리의 어두운 배경을 자동으로 투명(또는 흰색)으로 정리하며, 창 그림자 유지/제거를 선택할 수 있습니다.

## 주요 업그레이드 기능

- **`5 ms` 미만의 즉각적인 실행 및 순정 알림:** 캡처·녹화 직후 미리보기가 포함된 Windows 11 알림을 띄워 클릭 한 번으로 Snipping Tool(OCR, 주석)이나 비디오 자르기 편집기를 엽니다.
- **하드웨어 가속 MP4 화면 녹화:** Media Foundation 및 WASAPI 기반으로 `30 FPS` H.264 영상 + `48 kHz` 스테레오 AAC 오디오를 녹화하며, 시스템 소리 및 마이크 실시간 토글, 싱크 밀림 없는 일시정지/재개, 마우스 커서 표시 설정, 녹화 화면에 찍히지 않는 플로팅 컨트롤 바를 지원합니다.
- **사진·동영상 별도 저장 폴더 및 후처리:** 사진은 `Pictures\Screenshots`, 녹화 영상은 `Videos\Screen Recordings`에 각각 저장되며(4가지 파일명 형식 지원), 스크린샷 자동 열기를 꺼 두어도 녹화 후에는 **Video Trim**이 자동으로 열립니다.
- **모드별 단축키 및 다중 창 토글:** 6가지 캡처·녹화 모드마다 개별 단축키를 지정할 수 있고(관리자 권한 창 위에서도 작동), '단축키' 탭에서 `Ctrl + 클릭` 다중 창 캡처 옵션을 켜고 끌 수 있습니다.
- **테두리 스타일 및 `#HEX` 색상 추출기:** 스크린샷(`#0078D4`)과 화면 녹화(`#F43F5E`) 테두리 색상을 별도로 지정할 수 있으며 실선/점선 및 발광 글로우(기본 `40%`), 4가지 툴바 스타일, 픽셀 돋보기 내장 `#HEX` 스포이드를 제공합니다.
- **가벼운 시스템 통합 및 단축키 완벽 복구:** 시스템 트레이 상주 시 `~8 - 14 MB` RAM만 사용하며(`^` 숨겨진 아이콘 영역 설정 유지), 포터블 `.exe` 파일 위치를 옮겨도 시작프로그램 경로를 자동 갱신하고, 일시정지 또는 종료 시 Windows 기본 단축키를 100% 즉시 복구합니다.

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

## 다운로드 및 빌드

[Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest)에서 [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe)를 내려받아 바로 실행하세요.

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

cargo test
cargo build --release --bin WinPrintScreenEnhance
```

## 라이선스

[MIT License](../LICENSE)에 따라 무료로 배포됩니다. Copyright (c) 2026 PitroyTech.
