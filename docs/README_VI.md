<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Nâng cấp trình chụp màn hình và quay phim màn hình của Windows 11 lên nhanh hơn, thông minh hơn mà vẫn giữ trọn luồng thao tác đơn giản, hiệu quả cùng giao diện quen thuộc như mặc định.</b></p>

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
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest"><img src="https://img.shields.io/badge/Release-v0.10.1-107C10?style=flat-square&logo=github" alt="Release v0.10.1" /></a>
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11 x64" />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe"><img src="https://img.shields.io/badge/Portable-1.4%20MB%20EXE-0F766E?style=flat-square" alt="Portable 1.4 MB" /></a>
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

Qua nhiều năm làm việc cần chụp và quay màn hình hàng vạn lần, thử qua hầu hết các phần mềm trả phí lẫn miễn phí, mình viết **Win PrintScreen Enhance** bằng Rust với một định hướng rõ ràng: **nâng cấp trình chụp màn hình và quay phim màn hình của Windows 11 lên nhanh hơn, thông minh hơn mà vẫn giữ nguyên luồng thao tác đơn giản, hiệu quả và giao diện quen thuộc nhất như mặc định**.

Khi bấm `PrintScreen` hoặc `Win + Shift + S`, màn hình chụp mở lên tức thì (`< 5 ms`) với giao diện thuần gốc Windows 11 kèm **Chọn vùng thông minh (Smart Select)** cho cả chụp ảnh lẫn quay phim: muốn bắt gọn một cửa sổ thì **nhấp chuột trái 1 lần**, muốn chụp gộp nhiều cửa sổ thì **giữ `Ctrl` + nhấp chọn từng cửa sổ** (phần nền ngoài tự trong suốt), còn muốn quét vùng tùy ý thì **nhấn giữ chuột trái và kéo thả** mà không cần chọn chế độ trước.

Sau khi chụp hoặc quay xong, mọi thứ kết nối liền mạch về đúng bộ công cụ hậu kỳ gốc rất tốt sẵn có của Windows 11: ảnh chụp chép ngay vào Clipboard, lưu vào `Pictures\Screenshots` và mở sang **Snipping Tool** để nhận diện chữ (OCR) hoặc ghi chú nhanh; video quay màn hình được nén phần cứng `.mp4`, chép thẳng vào Clipboard, lưu riêng vào `Videos\Screen Recordings` và tự mở ngay trình cắt **Video Trim** gốc của Windows.

> [!TIP]
> Phần mềm hoàn toàn miễn phí, mã nguồn mở (MIT), không quảng cáo và không chạy ngầm kết nối mạng. Toàn bộ chương trình nằm gọn trong 1 tệp `WinPrintScreenEnhance.exe` khoảng `1.4 MB`, tải về là chạy ngay không cần cài đặt.

## Chọn vùng thông minh (Chụp ảnh & Quay phim)

**Smart Select** hoạt động xuyên suốt cho cả **Chụp ảnh** `[📷]` lẫn **Quay màn hình** `[🎥]` (có thể gạt chuyển qua lại tức thì trên thanh công cụ mà vẫn giữ nguyên vùng đã chọn):

- Đưa chuột tới đâu, khung viền tự bắt đúng cửa sổ đang nằm trên cùng tại vị trí đó. Nhấp chuột trái một lần để chụp gọn cửa sổ đó ngay hoặc chọn làm khung quay video.
- **Giữ `Ctrl` + Nhấp chuột trái** (ở chế độ Chụp thông minh hoặc Chụp cửa sổ) để **chọn cùng lúc nhiều cửa sổ** (`#1`, `#2`...); buông `Ctrl` để xem lại rồi nhấn `Enter` — toàn bộ phần nền thừa bên ngoài các cửa sổ tự động biến thành trong suốt 100%.
- Lăn con lăn chuột để thu khung chọn vào phần nội dung bên trong hoặc từng vùng con của cửa sổ; lăn ngược lại để mở rộng ra cửa sổ cha.
- Nhấn giữ và kéo chuột trái tại bất kỳ đâu nếu bạn muốn tự quét vùng chữ nhật thay vì chọn cả cửa sổ.
- Khi chụp cửa sổ bo tròn 4 góc trên Windows 11, phần mềm tự xử lý sạch phần nền đen thừa ở 4 góc sang nền trong suốt (hoặc nền trắng) và cho phép chọn giữ hay bỏ bóng đổ của cửa sổ.

## Các nâng cấp chính

- **Mở tức thì `< 5 ms` & thông báo gốc Windows 11:** Bắn thông báo kèm ảnh xem trước ngay sau khi chụp hoặc quay để nhấp mở thẳng ảnh trong Snipping Tool (nhận diện chữ OCR, vẽ chú thích) hoặc mở video trong trình cắt Trim.
- **Quay màn hình MP4 bằng phần cứng:** Ghi hình `30 FPS` H.264 kèm âm thanh `48 kHz` Stereo AAC (thu tiếng hệ thống Loa máy, thu Microphone, tạm dừng/tiếp tục không lệch tiếng, tùy chọn bật/tắt hiển thị con trỏ chuột khi quay, thanh điều khiển nổi tự tàng hình khỏi khung hình video).
- **Tách riêng hậu kỳ & thư mục lưu Ảnh / Video chuẩn Windows:** Ảnh tự lưu vào `Pictures\Screenshots`, video tự lưu vào `Videos\Screen Recordings` kèm 4 kiểu đặt tên tệp chống trùng. Chế độ quay phim mặc định tự mở trình cắt **Trim** ngay sau khi dừng quay mà không bị ảnh hưởng bởi tùy chọn đóng/mở Snipping Tool bên chụp ảnh.
- **Phím tắt riêng & tổ hợp chọn đa cửa sổ:** Cho phép gán phím tắt độc lập cho Chụp thông minh, Vùng chữ nhật, Cửa sổ, Toàn màn hình, Vùng tự do và Quay màn hình (bắt phím ổn định ngay cả trên cửa sổ chạy quyền Admin), kèm công tắc bật/tắt nhanh **`Ctrl + Click` chọn nhiều cửa sổ** ngay tại Tab Phím tắt.
- **Tùy biến viền & thanh công cụ gọn gàng:** Tách riêng màu viền Chụp ảnh (`#0078D4`) và màu viền Quay phim (`#F43F5E`), dùng chung kiểu viền nét liền / nét đứt, hiệu ứng phát sáng viền (Glow, mặc định `40%`), tùy chọn giữ khung 8 tay nắm chỉnh lại biên chụp và 4 phong cách thanh hậu kỳ.
- **Ống hút mã màu `#HEX`** tích hợp kính lúp điểm ảnh ngay trên thanh chụp.
- **Nhẹ, sạch & trả lại nguyên trạng phím gốc Windows:** Nằm gọn ở khay hệ thống (`~8 - 14 MB` RAM, tôn trọng vị trí khi kéo vào ngăn ẩn `^`), tự cập nhật đường dẫn *Khởi động cùng Windows* khi di chuyển tệp `.exe` Portable sang thư mục khác, nút kiểm tra cập nhật thủ công xác thực SHA-256, đồng bộ Sáng / Tối & Tiếng Việt / Tiếng Anh theo Windows, và tự trả lại 100% phím `PrintScreen` / `Win + Shift + S` gốc ngay khi tạm dừng hoặc thoát phần mềm.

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
| **Dung lượng & RAM chạy nền** | `40 - 90 MB` RAM | 1 tệp `.exe` `~1.4 MB`, `~8 - 14 MB` RAM, `0%` CPU khi chờ |

## Cài đặt và biên dịch

### 1. Chạy trực tiếp bản Portable (Khuyên dùng)

1. Tải tệp [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) tại trang [Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest).
2. Mở tệp vừa tải để chạy ngay (không cần cài đặt, không cần quyền Admin).

### 2. Tự biên dịch từ mã nguồn

Yêu cầu: Windows 11 (x64) và [Rust Toolchain (`stable-x86_64-pc-windows-msvc`)](https://rustup.rs/).

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

cargo test
cargo build --release --bin WinPrintScreenEnhance
```

## Giấy phép

Phát hành miễn phí theo giấy phép [MIT License](../LICENSE). Copyright (c) 2026 PitroyTech.
