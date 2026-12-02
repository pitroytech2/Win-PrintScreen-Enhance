<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Rust로 제작된 초경량 네이티브 Windows 11 캡처 강화 도구: 스마트 선택(클릭 시 창 캡처, 드래그 시 영역 캡처)과 실용적인 기능을 더해 기본 캡처 도구를 한층 더 좋게 만듭니다.</b></p>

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

## 만든 이유

수년간 업무에서 수만 장의 스크린샷을 찍으며 유명한 유·무료 캡처 프로그램을 거의 다 써본 끝에, Windows 기본 캡처 도구의 답답함을 참지 못하고 가장 핵심적인 장점만 추려 Rust로 **Win PrintScreen Enhance**를 직접 만들었습니다.

앱은 매우 가볍고 Windows 11 순정 앱처럼 자연스럽게 동작하면서, 기본 도구에 끝내 없던 핵심 기능인 **스마트 선택(Smart Select)**을 더했습니다. 캡처 키만 누르면 창을 찍을지 영역을 찍을지 자동으로 인식합니다. 모드를 미리 고를 필요 없이 **왼쪽 클릭 한 번**이면 창 캡처, **왼쪽 버튼을 누른 채 드래그**하면 영역 캡처가 바로 실행됩니다.

순정 앱과 닮은 구조를 유지한 이유는 분명합니다. 요즘 Windows 11 기본 도구는 '캡처하는 순간'만 불편할 뿐, **캡처 직후의 기능은 이미 매우 훌륭하기 때문**입니다(정확한 OCR 텍스트 인식과 깔끔한 기본 편집). 그래서 **Win PrintScreen Enhance**는 Windows 순정의 캡처 후 기능을 그대로 살리고, 이름 그대로 스마트 선택과 알짜 기능들로 캡처 단계를 업그레이드했습니다.

> [!TIP]
> 완전 무료 오픈소스(MIT)이며 광고나 네트워크 연결이 전혀 없습니다. 약 `1.2 MB` 크기의 단일 포터블 실행 파일(`WinPrintScreenEnhance.exe`) 하나로 설치 없이 바로 실행됩니다.

## 스마트 선택 (Smart Select)

가장 핵심적인 기능은 **스마트 선택**입니다. `PrintScreen` 또는 `Win + Shift + S`를 누르면 모드를 미리 고를 필요 없이 화면에서 즉시 동작합니다:

- 마우스 커서를 움직이면 해당 위치의 최상단 창을 자동으로 감지합니다. 왼쪽 클릭 한 번으로 해당 창을 바로 캡처합니다.
- 마우스 휠을 굴리면 창 내부 콘텐츠 영역이나 하위 패널로 선택 범위를 좁힐 수 있고, 반대로 굴리면 상위 창으로 확장됩니다.
- 창 전체 대신 원하는 사각형 영역을 자르고 싶다면 아무 곳에서나 왼쪽 버튼을 누른 채 드래그하면 즉시 사각형 선택으로 전환됩니다.
- Windows 11의 둥근 모서리 창을 캡처할 때 네 모서리의 검은 배경을 자동으로 투명(또는 흰색)으로 처리하며, 창 그림자 유지 또는 제거도 선택할 수 있습니다.

## 주요 기능

- 키 입력 후 `5 ms` 이내에 캡처 화면 표시. 캡처 직후 Windows 알림을 띄워 클릭 한 번으로 Snipping Tool(OCR 텍스트 추출, 주석 그리기, 자르기)에서 바로 열 수 있습니다.
- 상단 바에서 Windows 기본 화면 녹화 모드로 바로 전환할 수 있으며, 사진과 녹화 모드를 오갈 때 선택한 영역이 그대로 유지됩니다.
- 모드별 개별 단축키 지정 지원(스마트 선택, 사각형, 창, 전체 화면, 자유형, 화면 녹화). 관리자 권한(Admin) 창이 활성화된 상태에서도 단축키가 정상 작동합니다.
- 영역 선택 후 두 가지 동작 지원: 클립보드로 즉시 복사, 또는 클립보드 복사 후 8개 조절점으로 영역 미세 조정.
- 4가지 캡처 후 툴바 스타일 및 툴바 위치 기억 옵션 제공.
- 픽셀 돋보기가 포함된 `#HEX` 색상 추출기 내장.
- 덮어쓰기 방지 PNG 자동 저장 형식 4종 지원: 날짜 + 중복 시 번호(`2026-12-02.png`, `2026-12-02 (2).png`), 전체 날짜 및 시간(`2026-12-02_14-30-05.png`), `Screenshot + 날짜시간`, 순차 번호(`Screenshot (1).png`).
- Windows 라이트 / 다크 모드 자동 동기화.
- 시스템 트레이에서 가볍게 동작(`~8 - 14 MB` RAM)하며, 종료 시 모든 기본 단축키를 Windows에 자동으로 반환합니다.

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
