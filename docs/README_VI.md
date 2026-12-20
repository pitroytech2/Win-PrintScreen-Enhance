<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Nâng cấp trình chụp và quay màn hình của Windows 11 nhanh hơn, thông minh hơn nhưng vẫn giữ nguyên giao diện và luồng hậu kỳ quen thuộc như mặc định.</b></p>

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
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest"><img src="https://img.shields.io/badge/Release-v1.0.4-107C10?style=flat-square&logo=github" alt="Release v1.0.4" /></a>
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11 x64" />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe"><img src="https://img.shields.io/badge/Portable-1.5%20MB%20EXE-0F766E?style=flat-square" alt="Portable 1.5 MB" /></a>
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

Công cụ mặc định của Windows 11 làm hậu kỳ rất tốt (**Snipping Tool** nhận diện chữ OCR chuẩn, **Video Trim** cắt video nhanh, đơn giản và các trình chỉnh sửa cơ bản rất dễ dùng), điểm yếu duy nhất là thiếu tính năng chọn đối tượng thông minh, chụp nhiều cửa sổ cũng như thiếu nhiều cài đặt để người dùng tùy chỉnh theo ý mình.

**Win PrintScreen Enhance** giải quyết tất cả các vấn đề đó, và giữ nguyên phần hậu kỳ vốn đang rất tốt của Windows.

SmartSnip chạy trực tiếp từ một tệp EXE Windows viết bằng Rust, nhúng sẵn hai mô hình OCR.

## Điểm nâng cấp chính

**v1.0.2 · Làm mờ chữ ngoại tuyến:** Chọn biểu tượng OCR nền pixel xám cạnh ống hút màu trên thanh chụp ảnh, chọn cửa sổ hoặc kéo vùng. Ảnh đóng băng; kéo qua chữ để làm mờ từng từ, có thể quét nhiều lần. Ctrl+Z hoàn tác, Enter tiếp tục sau khi đã che ít nhất một từ, Esc hủy. Xem lại ảnh vì OCR có thể bỏ sót chữ hoặc nhận nhầm chi tiết hình ảnh.

**Auto / Tự xóa:** Quét chữ lần hai để tăng độ mờ (Mịn thêm một lượt, Pixel gấp đôi cạnh ô). Tự xóa: rê chuột trái qua chữ để làm mờ như Auto. Kéo thanh cạnh Tự xóa để chỉnh đường kính đầu tẩy (8–64 DIP). Giữ chuột phải và rê để tẩy nhanh ở cả hai chế độ, thả ra để trở về chế độ trước. Ctrl+Z hoàn tác một nét. M đổi chế độ, Tab dời thanh nhanh. Khi chụp toàn màn hình, kéo tay nắm sáu chấm hoặc phần hướng dẫn ở đáy để di chuyển. Nền phức tạp có thể bị bỏ qua; kiểm tra ảnh trước khi nhấn Enter.

**Cài đặt → OCR:** Auto (mặc định khi cài mới) ưu tiên dò vị trí chữ. Chọn RustO Tiny hoặc VI Synth nếu cần nhận dạng nội dung. Chọn Từng từ / Liền khối để nối các từ gần nhau cùng dòng. Chọn Mịn hoặc ô pixel 4, 8, 12, 16 px. Có thể bật OCR khi chụp và ẩn hướng dẫn. [Đo trên ảnh mẫu](OCR_BENCHMARK.md).

- **Smart Select (cho cả Chụp ảnh & Quay phim):** Đưa chuột tới đâu tự bắt cửa sổ tới đó — nhấp 1 lần chọn cửa sổ, lăn chuột thu vào khung con, hoặc nhấn kéo để quét vùng tự do mà không cần đổi chế độ trước.
- **`Ctrl + Click` chụp gộp nhiều cửa sổ:** Giữ `Ctrl` nhấp chọn nhiều cửa sổ rồi nhấn `Enter`, toàn bộ phần nền thừa bên ngoài tự động trong suốt 100%.
- **Xử lý góc bo tròn cửa sổ:** Tự tách sạch 4 góc nền tối của cửa sổ Windows 11 sang trong suốt (hoặc trắng), tùy chọn giữ/bỏ bóng đổ.
- **Ghi chú nhanh ngay sau khi chụp:** Khoanh vùng (khung vuông, khung tròn, vẽ tay tự do) ngay khi vừa chọn vùng xong, kéo chèn hộp chữ đám mây **Thinking Box** từ đúng điểm cần chỉ và tiến/lùi thao tác bằng `Ctrl + Z` / `Ctrl + Shift + Z`.
- **Quay màn hình MP4 tích hợp sẵn:** Nén phần cứng H.264/AAC (thu Loa máy + Mic, tạm dừng không lệch tiếng, bật/tắt trỏ chuột); dừng quay tự lưu vào `Videos\Screen Recordings`, chép Clipboard và mở thẳng **Video Trim**.
- **Tiện ích bổ sung vừa đủ:** Chụp ảnh kèm con trỏ chuột, 6 phím tắt riêng từng chế độ (nhận cả trên cửa sổ Admin), ống hút màu `#HEX`, 4 kiểu đặt tên tệp tự lưu, tùy chỉnh màu viền/nét đứt/Glow riêng cho chụp và quay, tạm dừng hoặc thoát là trả lại ngay phím gốc cho Windows.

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

## So sánh với trình chụp gốc Windows 11

| Hạng mục | Trình chụp gốc Windows 11 | Win PrintScreen Enhance |
| :--- | :--- | :--- |
| **Tốc độ mở màn hình chụp / quay** | Trễ `300 - 900 ms` | Mở ngay `< 5 ms` từ bộ nhớ đệm |
| **Chọn vùng chụp ảnh & quay phim** | Bắt chọn chế độ hoặc tự kẻ khung thủ công | **Smart Select** cho cả Ảnh & Video: nhấp chọn cửa sổ, lăn chọn vùng con, kéo quét vùng tự do |
| **Chụp nhiều cửa sổ cùng lúc** | Không hỗ trợ | **Giữ `Ctrl` + Click** chọn nhiều cửa sổ, phần nền bên ngoài tự động trong suốt 100% |
| **Quay màn hình (`MP4`)** | Chỉ kẻ vùng chữ nhật thủ công | Smart Select bắt cửa sổ/vùng + nén phần cứng H.264/AAC + Loa/Mic + bật/tắt trỏ chuột + mở thẳng **Video Trim** |
| **Góc bo tròn & đổ bóng cửa sổ** | Dễ dính 4 góc nền tối phía sau cửa sổ | Tự tách sạch 4 góc sang trong suốt hoặc trắng; tùy chọn giữ / bỏ bóng đổ |
| **Căn chỉnh biên & khung viền** | Viền cố định, không chỉnh lại sau khi nhả chuột | Màu viền riêng cho Ảnh/Video, nét liền/nét đứt, Glow `40%`, tùy chọn khung 8 điểm chỉnh biên |
| **Phím tắt & Khôi phục phím gốc** | Chỉ có phím mở chung | 6 ô phím tắt riêng từng chế độ + Tạm dừng / Thoát trả lại ngay phím gốc cho Windows |
| **Thư mục lưu & Đặt tên tệp** | 1 kiểu tên cố định | Tách riêng `Pictures\Screenshots` & `Videos\Screen Recordings` + 4 kiểu đặt tên tệp |
| **Ống hút màu `#HEX`** | Không có | Có sẵn trên thanh chụp kèm kính lúp điểm ảnh |
| **Dung lượng & RAM chạy nền** | `40 - 90 MB` RAM | 1 tệp `.exe` `~12.07 MiB`, `~8 - 14 MB` RAM, `0%` CPU khi chờ |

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

## Giấy phép

Phát hành miễn phí theo giấy phép [MIT License](../LICENSE). Copyright (c) 2026 PitroyTech.

[PP-OCRv6 Tiny + PP-OCRv5 VI Synth · Apache 2.0](../assets/OCR_MODELS.md)
