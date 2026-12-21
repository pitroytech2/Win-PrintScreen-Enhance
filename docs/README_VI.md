<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Nhấp để chụp cửa sổ, kéo để chụp vùng. Làm mờ chữ, ghi chú và quay màn hình ngay trên Windows 11.</b></p>

  <p>
    <a href="../README.md">English</a> ·
    <b>Tiếng Việt</b> ·
    <a href="README_ZH-CN.md">简体中文</a> ·
    <a href="README_ZH-TW.md">繁體中文</a> ·
    <a href="README_JA.md">日本語</a> ·
    <a href="README_KO.md">한국어</a> ·
    <a href="README_ES.md">Español</a> ·
    <a href="README_FR.md">Français</a> ·
    <a href="README_DE.md">Deutsch</a> ·
    <a href="README_PT.md">Português</a> ·
    <a href="README_RU.md">Русский</a>
  </p>

  <p>
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest"><img src="https://img.shields.io/badge/Release-v1.0.5-107C10?style=flat-square&logo=github" alt="Release v1.0.5" /></a>
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11 x64" />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe"><img src="https://img.shields.io/badge/Portable-13%20MB%20EXE-0F766E?style=flat-square" alt="Portable 13 MB" /></a>
    <img src="https://img.shields.io/badge/Core-Rust%20Win32%20%2F%20DWM-CE422B?style=flat-square&logo=rust&logoColor=white" alt="Rust Win32" />
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-MIT-64748B?style=flat-square" alt="MIT License" /></a>
  </p>

  <br />

  <p>
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe">
      <img src="../assets/download-vi.svg" height="52" alt="Tải xuống WinPrintScreenEnhance.exe" />
    </a>
  </p>

  <br />

  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../assets/hero-vi-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="../assets/hero-vi-light.png" />
    <img src="../assets/hero-vi-dark.png" width="100%" alt="Giao diện Win PrintScreen Enhance" />
  </picture>
</div>

<br />

## Giới thiệu

Anh em có hay bấm `Print Screen`, định chụp một cửa sổ rồi lại đổi ý, chỉ muốn lấy một góc nhỏ? Đó là lý do mình làm **Win PrintScreen Enhance**. Nhấp để chụp cả cửa sổ, kéo để chụp một vùng. Không cần quay lên thanh công cụ đổi chế độ.

Mình vẫn thích cách Windows cho sửa ảnh và cắt video sau khi chụp, nên giữ lại phần đó. Anh em có thể ghi chú, làm mờ chữ ngay trên ảnh rồi mở tiếp trong **Snipping Tool**, hoặc mở bản quay trong **Video Trim** để cắt đoạn thừa.

**Miễn phí 100%**, viết bằng Rust. [Tải một file EXE](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) khoảng 13 MB, mở là chạy, có sẵn OCR ngoại tuyến.

## Anh em dùng được gì?

- **Smart Select cho cả chụp và quay.** Rê chuột đến cửa sổ nào, viền sáng sẽ ôm lấy cửa sổ đó. Lăn chuột để chọn khung nhỏ bên trong, hoặc kéo để tự chọn vùng.
- **Làm mờ chữ bằng OCR.** Muốn khoe giao diện tài khoản mà không lộ email? Bật nút OCR khoanh đỏ bên dưới rồi chụp. Trong **Auto**, kéo qua cả vùng có chữ lẫn ảnh. App tìm chữ và số để làm mờ, thay vì làm mờ cả avatar và biểu tượng. Kiểm tra lại trước khi chia sẻ; nếu sót chữ, giữ chuột phải và rê cọ qua chỗ đó.
- **Gộp nhiều cửa sổ vào một ảnh.** Ví dụ, muốn gửi cả thông báo lỗi và cửa sổ cài đặt mà không chụp luôn màn hình nền? Trong Chụp thông minh hoặc Chụp cửa sổ, giữ `Ctrl`, nhấp từng cửa sổ rồi nhấn `Enter`. Phần ngoài các cửa sổ được chọn sẽ trong suốt.
- **Góc bo và bóng đổ.** Làm sạch phần nền thừa ở góc cửa sổ Windows 11, chọn nền trắng hoặc trong suốt, giữ hoặc bỏ bóng đổ.
- **Ghi chú nhanh.** Khoanh tròn, vẽ khung, vẽ tay hoặc kéo một bong bóng ghi chú từ đúng chỗ cần chỉ. Có thể mở thanh này ngay sau khi làm mờ chữ.
- **Quay màn hình MP4.** Dùng Smart Select để chọn vùng quay theo cửa sổ. Chọn thu âm thanh máy, mic hoặc cả hai, bật/tắt con trỏ và tạm dừng khi cần.
- **Tiện ích nhỏ.** Dùng kính lúp để lấy mã màu HEX, đặt phím tắt riêng cho từng chế độ và chọn cách đặt tên file tự lưu.

<p align="center">
  <img src="../assets/ocr-guide.png" width="580" alt="Nút OCR được khoanh đỏ trên thanh Chụp thông minh" />
</p>

**Mẹo:** Quét lại cùng một vùng chữ tối đa **5 lần** để tăng độ mờ. Chọn **Tự xóa** để chỉnh cỡ cọ. Trong **Cài đặt → OCR**, chọn làm mờ từng từ hoặc liền khối, kiểu Mịn hoặc Pixel (4, 8, 12, 16 px).

## Giao diện thực tế

<table>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-vn-2.png" alt="Tab Khi chụp" /><br />
      <sub><b>Khi chụp: Chụp thông minh, Khử góc bo tròn & Đổ bóng cửa sổ</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-vn-3.png" alt="Tab Sau khi chụp" /><br />
      <sub><b>Sau khi chụp: Thông báo, Định dạng tên tệp & Thư mục lưu</b></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-vn-1.png" alt="Tab Phím tắt" /><br />
      <sub><b>Phím tắt: Phím hệ thống & 6 phím tắt riêng từng chế độ</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-vn-4.png" alt="Tab Giao diện" /><br />
      <sub><b>Giao diện: Chế độ Sáng / Tối & 4 kiểu thanh tinh chỉnh</b></sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="../image/wpe-vn-5.png" width="52%" alt="Tab Chung" /><br />
      <sub><b>Chung: Ngôn ngữ, Khay hệ thống & Nơi lưu cấu hình</b></sub>
    </td>
  </tr>
</table>

## Phím tắt khi làm mờ chữ

| Thao tác | Kết quả |
| --- | --- |
| Giữ chuột phải và rê | Dùng cọ tạm thời, thả ra để trở lại chế độ trước |
| `Shift` + kéo trong Auto | Che cả vùng, kể cả ảnh và biểu tượng |
| `Ctrl+Z` / `Ctrl+Shift+Z` | Hoàn tác / làm lại |
| `Enter` / `Esc` | Hoàn tất / hủy |

## Cài đặt và biên dịch

### 1. Chạy trực tiếp bản Portable (Khuyên dùng)

1. Tải tệp [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) tại trang [Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest).
2. Mở tệp vừa tải để chạy ngay (không cần cài đặt, không cần quyền Admin).

### 2. Tự biên dịch từ mã nguồn

Yêu cầu: Windows 11 (x64) và [Rust Toolchain (`stable-x86_64-pc-windows-msvc`)](https://rustup.rs/).

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

# Rust 1.94+
cargo test --locked
cargo build --release --bin WinPrintScreenEnhance
```

*Co-work giữa founder AG Carbon, nâng cấp bởi Astra 6.3, Claude ở ngoài bơm đểu.*

## Giấy phép

Phát hành miễn phí theo giấy phép [MIT License](../LICENSE). Copyright (c) 2026 PitroyTech.

[PP-OCRv6 Tiny + PP-OCRv5 VI Synth · Apache 2.0](../assets/OCR_MODELS.md)
