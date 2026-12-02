<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Bản nâng cấp gọn nhẹ bằng Rust cho Windows 11 PrintScreen: bổ sung Chụp thông minh (nhấp 1 lần chụp cửa sổ, kéo thả chụp vùng) cùng các tiện ích thực chiến giúp bản gốc tốt hơn.</b></p>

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
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest"><img src="https://img.shields.io/badge/Release-v0.9.3-107C10?style=flat-square&logo=github" alt="Release v0.9.3" /></a>
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11 x64" />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe"><img src="https://img.shields.io/badge/Portable-1.2%20MB%20EXE-0F766E?style=flat-square" alt="Portable 1.2 MB" /></a>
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

Công việc suốt nhiều năm qua cần chụp tới hàng vạn tấm ảnh màn hình và đã dùng qua hầu hết các phần mềm chụp ảnh nổi tiếng cả trả phí lẫn miễn phí, mình quá chán sự bất tiện khi bấm chụp của ứng dụng mặc định trên Windows nên tự viết **Win PrintScreen Enhance** bằng Rust, chắt lọc lại đúng những gì hữu dụng nhất.

Ứng dụng siêu nhẹ, mang trải nghiệm thuần gốc (native) y hệt Windows 11 nhưng bổ sung tính năng quan trọng nhất mà Windows mãi chưa có: **Chụp thông minh (Smart Select)**. Bạn chỉ cần bấm phím chụp, phần mềm tự nhận biết ý định ngay trên màn hình: muốn chụp cửa sổ thì **nhấp chuột trái 1 lần**, muốn chụp vùng tùy ý thì **nhấn giữ chuột trái và kéo thả**, không cần chọn chế độ trước.

Lý do phần mềm giữ trọn phong cách gốc của Windows rất đơn giản: công cụ mặc định của Windows 11 hiện nay chỉ dở ở lúc bấm chụp, còn **sau khi chụp thì đã quá ngon** với nhận diện chữ (OCR) cực chuẩn và bộ chỉnh sửa cơ bản gọn gàng. Vì vậy **Win PrintScreen Enhance** giữ nguyên toàn bộ sức mạnh hậu kỳ sẵn có của Windows và tập trung nâng cấp bước chụp bằng Smart Select cùng những tính năng thực dụng còn thiếu, đúng như chính tên gọi của phần mềm.

> [!TIP]
> Phần mềm hoàn toàn miễn phí, mã nguồn mở (MIT), không quảng cáo và không chạy ngầm kết nối mạng. Toàn bộ chương trình nằm gọn trong 1 tệp `WinPrintScreenEnhance.exe` khoảng `1.2 MB`, tải về là chạy ngay không cần cài đặt.

## Chụp thông minh

Mạnh nhất ở phần mềm này là chế độ **Chụp thông minh**. Khi bấm `PrintScreen` hoặc `Win + Shift + S`, bạn thao tác trực tiếp ngay trên màn hình mà không cần bấm chọn chế độ trước:

- Đưa chuột tới đâu, khung viền tự bắt đúng cửa sổ đang nằm trên cùng tại vị trí đó. Nhấp chuột trái một lần là chụp gọn cửa sổ đó ngay.
- Lăn con lăn chuột để thu khung chọn vào phần nội dung bên trong hoặc từng vùng con của cửa sổ; lăn ngược lại để mở rộng ra cửa sổ cha.
- Nhấn giữ và kéo chuột trái tại bất kỳ đâu nếu bạn muốn tự quét vùng chữ nhật thay vì chụp cả cửa sổ.
- Khi chụp cửa sổ bo tròn 4 góc trên Windows 11, phần mềm tự xử lý sạch phần nền đen thừa ở 4 góc sang nền trong suốt (hoặc nền trắng) và cho phép chọn giữ hay bỏ bóng đổ của cửa sổ.

## Các tính năng khác

- Mở màn hình chụp ngay khi bấm phím (`< 5 ms`); hiện thông báo Windows ngay sau khi chụp để mở thẳng ảnh vừa chụp vào Snipping Tool (nhận diện chữ OCR, vẽ chú thích, cắt ảnh).
- Tích hợp nút chuyển sang chế độ quay video màn hình gốc của Windows ngay trên thanh chọn chế độ chụp, giữ nguyên vùng chọn khi đổi qua lại giữa chụp ảnh và quay phim.
- Cho phép đặt phím tắt riêng cho từng kiểu chụp: Chụp thông minh, Vùng chữ nhật, Cửa sổ, Toàn màn hình, Tự do và Quay video. Bắt được phím tắt ngay cả khi đang mở ứng dụng chạy quyền Admin.
- Hai cách xử lý sau khi chọn vùng chụp: chỉ lưu thẳng vào Clipboard, hoặc lưu vào Clipboard kèm hiện khung 8 điểm kéo để căn chỉnh lại vùng chụp.
- Bốn kiểu khung nút tinh chỉnh sau khi chụp, tùy chỉnh màu viền Chụp thông minh (6 màu chọn nhanh kèm bảng pha màu tùy ý), kiểu viền nét liền hoặc nét đứt, hiệu ứng phát sáng viền (Glow) kèm thanh trượt chỉnh độ dày (`0% - 100%`) và tùy chọn nhớ vị trí khung ở lần chụp sau.
- Tích hợp ống hút lấy mã màu `#HEX` có kính lúp phóng đại từng điểm ảnh.
- Tự động lưu ảnh PNG kèm 4 kiểu đặt tên tệp chống ghi đè: chỉ ngày tháng kèm số thứ tự khi trùng (`2026-12-02.png`, `2026-12-02 (2).png`), đầy đủ ngày giờ phút giây (`2026-12-02_14-30-05.png`), `Screenshot + Ngày giờ` hoặc đánh số nối tiếp (`Screenshot (1).png`).
- Có nút kiểm tra cập nhật thủ công ngay góc dưới thanh bên Cài đặt: chỉ kết nối khi bấm nút, tự tải bản mới, đối chiếu mã SHA-256 và thay thế trực tiếp tệp `.exe` hiện tại.
- Tự động đổi giao diện Sáng / Tối và ngôn ngữ Tiếng Việt / Tiếng Anh theo cài đặt của Windows.
- Nằm gọn ở khay hệ thống (`~8 - 14 MB` RAM), khởi động nhanh không gây quay chuột và tự trả lại toàn bộ phím tắt cho Windows ngay khi tắt phần mềm.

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
| **Tốc độ mở màn hình chụp** | Trễ `300 - 900 ms` | Mở ngay `< 5 ms` từ bộ nhớ đệm |
| **Thao tác khi vừa bấm phím** | Bắt chọn kiểu chụp trước | **Chụp thông minh**: nhấp chọn cửa sổ, lăn chọn vùng con, kéo quét vùng tự chọn |
| **Góc bo tròn & đổ bóng cửa sổ** | Dễ dính 4 góc nền tối phía sau cửa sổ | Tự tách sạch 4 góc sang trong suốt hoặc trắng; tùy chọn giữ / bỏ bóng đổ |
| **Căn chỉnh lại vùng chụp** | Không hỗ trợ | Có tùy chọn giữ khung 8 điểm kéo để chỉnh lại biên chụp |
| **Phím tắt từng chế độ** | Chỉ có phím mở chung | 6 ô đặt phím tắt riêng cho từng chế độ chụp & quay |
| **Định dạng tên tệp tự lưu** | 1 kiểu cố định | 4 kiểu (`Ngày tháng + STT`, `Ngày giờ đầy đủ`, `Screenshot + Ngày giờ`, `Screenshot + STT`) |
| **Ống hút màu `#HEX`** | Không có | Có sẵn trên thanh chụp kèm kính lúp điểm ảnh |
| **Dung lượng & RAM chạy nền** | `40 - 90 MB` RAM | 1 tệp `.exe` `~1.2 MB`, `~8 - 14 MB` RAM, `0%` CPU khi chờ |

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
