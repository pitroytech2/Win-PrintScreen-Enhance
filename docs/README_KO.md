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

Windows 11 기본 도구는 후처리 기능이 매우 뛰어납니다(**Snipping Tool**의 정확한 OCR 텍스트 인식, 빠르고 간편한 **Video Trim** 영상 자르기, 쓰기 편한 기본 편집 도구). 유일한 아쉬움은 스마트 객체 선택, 다중 창 동시 캡처, 그리고 사용자 입맛에 맞는 세부 설정이 부족하다는 점입니다.

**Win PrintScreen Enhance**는 이 모든 부족함을 해결하면서, 이미 훌륭한 Windows 순정 후처리 과정은 그대로 유지합니다.

Rust로 작성되어 매우 가볍고(`~1.4 MB` 단일 실행 파일, 무설치, 백그라운드 통신 없음) 빠르며 안정적으로 동작하여 Windows 11 기본 캡처·녹화 도구를 완벽히 대체할 수 있습니다.

## 주요 업그레이드

- **스마트 선택 (사진 및 녹화 공통):** 마우스를 올리기만 하면 창을 자동 인식 — 클릭 한 번으로 창 선택, 휠 스크롤로 내부 패널 축소, 드래그로 자유 영역 선택까지 모드 전환 없이 바로 동작합니다.
- **`Ctrl + 클릭` 다중 창 캡처:** `Ctrl`을 누른 채 여러 창을 선택한 뒤 `Enter`를 누르면 창 바깥의 불필요한 배경이 자동으로 100% 투명해집니다.
- **둥근 모서리 깔끔 처리:** Windows 11 둥근 창의 네 모서리 검은 배경을 자동으로 투명(또는 흰색) 처리하며 그림자 유지/제거를 선택할 수 있습니다.
- **하드웨어 MP4 화면 녹화 내장:** H.264/AAC 하드웨어 인코딩(시스템 소리 + 마이크, 싱크 밀림 없는 일시정지, 커서 표시 설정)을 지원하며, 종료 시 `Videos\Screen Recordings` 저장 및 클립보드 복사 후 **Video Trim**을 바로 엽니다.
- **꼭 필요한 맞춤 기능:** 모드별 개별 단축키 6개(관리자 창 위에서도 작동), `#HEX` 색상 추출기, 4가지 저장 파일명 형식, 사진/녹화 별도 테두리 색상·점선·글로우 설정, 일시정지 및 종료 시 기본 단축키 즉시 복원.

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
