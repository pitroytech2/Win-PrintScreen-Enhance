<div align="center">
  <img src="../assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b>Nhấp chuột để chụp cửa sổ hoặc kéo để chọn vùng. Làm mờ chữ, thêm ghi chú và quay màn hình trên Windows 11.</b></p>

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
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11 x64" />
    <img src="https://img.shields.io/badge/Core-Rust%20Win32%20%2F%20DWM-CE422B?style=flat-square&logo=rust&logoColor=white" alt="Rust Win32" />
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-MIT-64748B?style=flat-square" alt="MIT License" /></a>
  </p>

  <br />

  <p>
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe">
      <img src="../assets/download-vi.svg" height="52" alt="Tải xuống WinPrintScreenEnhance.exe" />
    </a>
    <br />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest">Bản phát hành mới nhất</a> ·
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/SHA256SUMS.txt">SHA-256</a>
  </p>

  <br />

  <p>
    <a href="#giới-thiệu">Giới thiệu</a> ·
    <a href="#tính-năng-chính">Tính năng chính</a> ·
    <a href="#giao-diện-thực-tế">Giao diện thực tế</a> ·
    <a href="#phím-tắt-ocr">Phím tắt OCR</a> ·
    <a href="#cài-đặt-và-biên-dịch">Cài đặt và biên dịch</a>
  </p>

  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../assets/hero-vi-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="../assets/hero-vi-light.png" />
    <img src="../assets/hero-vi-dark.png" width="100%" alt="Giao diện Win PrintScreen Enhance" />
  </picture>
</div>

<br />

## Giới thiệu

Nhấn `Print Screen` và di chuyển con trỏ đến cửa sổ cần chụp. Nhấp chuột để chụp toàn bộ cửa sổ hoặc kéo để chọn một vùng. **Win PrintScreen Enhance** tự nhận biết thao tác mà không yêu cầu chuyển chế độ trước khi chụp.

Người dùng có thể làm mờ chữ và thêm ghi chú trực tiếp trên ảnh chụp, sau đó mở ảnh trong **Snipping Tool** để chỉnh sửa thêm. Với video, có thể mở bản ghi trong **Video Trim** để cắt đoạn không cần thiết.

Phần mềm miễn phí, mã nguồn mở, viết bằng Rust. Một tệp EXE khoảng 13 MB, tích hợp OCR ngoại tuyến. [Tải xuống](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe)

## Tính năng chính

- **Chụp thông minh (Smart Select).** Viền sáng đánh dấu cửa sổ dưới con trỏ. Lăn chuột để chọn khung con hoặc kéo để chọn vùng tùy ý. Áp dụng cho cả chụp ảnh và quay màn hình.
- **Làm mờ chữ bằng OCR.** Để ẩn địa chỉ email trên ảnh chụp tài khoản, bật OCR trước khi chụp. Chọn **Xóa chữ tự động**, kéo qua vùng cần xử lý. Ứng dụng làm mờ chữ và số nhận diện được thay vì làm mờ toàn bộ ảnh và biểu tượng trong vùng chọn. Kiểm tra kết quả trước khi chia sẻ. Nếu còn sót chữ, giữ chuột phải và rê cọ qua phần đó.
- **Chụp nhiều cửa sổ trong một ảnh.** Trong chế độ Chụp thông minh hoặc Chụp cửa sổ, giữ Ctrl, nhấp lần lượt vào các cửa sổ rồi nhấn Enter. Ví dụ, có thể chụp hộp thoại báo lỗi cùng cửa sổ cài đặt. Phần nền bên ngoài các cửa sổ đã chọn sẽ trong suốt.
- **Góc bo và bóng đổ.** Loại bỏ phần nền thừa ở góc cửa sổ, chọn nền trắng hoặc trong suốt và giữ hoặc bỏ bóng đổ.
- **Ghi chú nhanh.** Khoanh tròn, vẽ khung, vẽ tự do hoặc kéo từ vị trí cần chú thích để tạo bong bóng ghi chú. Có thể mở công cụ này ngay từ thanh làm mờ chữ.
- **Quay màn hình MP4.** Dùng Chụp thông minh để chọn vùng quay theo cửa sổ. Có thể thu âm thanh hệ thống, micrô hoặc cả hai, ẩn hoặc hiện con trỏ và tạm dừng khi cần.
- **Tiện ích.** Dùng kính lúp để lấy mã màu HEX, đặt phím tắt riêng cho từng chế độ và chọn quy tắc đặt tên tệp khi tự động lưu.

<p align="center">
  <img src="../assets/ocr-guide.png" width="580" alt="Vị trí nút OCR trên thanh công cụ chụp ảnh" />
</p>

**Điều chỉnh độ mờ:** Quét lại cùng một vùng chữ tối đa **5 lần**. Chọn **Xóa chữ thủ công** để điều chỉnh kích thước cọ. Trong **Cài đặt → OCR**, chọn Từng từ hoặc Liền khối, hiệu ứng Mịn hoặc Pixel (4, 8, 12, 16 px).

## Giao diện thực tế

<table>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-vn-2.png" alt="Tab Khi chụp" /><br />
      <sub><b>Chụp ảnh: Chụp thông minh, góc bo và bóng đổ</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-vn-3.png" alt="Tab Sau khi chụp" /><br />
      <sub><b>Sau khi chụp: Thông báo, định dạng tên tệp và thư mục lưu</b></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="../image/wpe-vn-1.png" alt="Tab Phím tắt" /><br />
      <sub><b>Phím tắt: Phím hệ thống và 6 phím tắt theo chế độ</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="../image/wpe-vn-4.png" alt="Tab Giao diện" /><br />
      <sub><b>Giao diện: Chế độ sáng, tối và 4 kiểu thanh công cụ</b></sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="../image/wpe-vn-5.png" width="52%" alt="Tab Chung" /><br />
      <sub><b>Chung: Ngôn ngữ, khay hệ thống và vị trí lưu cấu hình</b></sub>
    </td>
  </tr>
</table>

## Phím tắt OCR

| Thao tác | Kết quả |
| --- | --- |
| **Bỏ mờ chữ** | Rê cọ trên vùng đã làm mờ để khôi phục phần ảnh gốc trước khi hoàn tất |
| **Làm mờ ảnh** | Che bất cứ chỗ nào trên ảnh. Chọn **Khung** để kéo hình chữ nhật hoặc **Cọ** để tô tự do. **Bỏ mờ ảnh** hiện lại vùng đó, chữ đã làm mờ vẫn giữ nguyên |
| Giữ chuột phải và rê | Dùng cọ tạm thời. Thả nút chuột để trở về chế độ trước. |
| `Shift` + kéo khi đang chọn Xóa chữ tự động | Che toàn bộ vùng chọn, bao gồm hình ảnh và biểu tượng. |
| `Ctrl+Z` / `Ctrl+Shift+Z` | Hoàn tác / Làm lại |
| `Enter` / `Esc` | Hoàn tất / Hủy |

## Cài đặt và biên dịch

### 1. Chạy trực tiếp (khuyến nghị)

1. Tải xuống: [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) · [GitHub Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest)
2. Mở tệp để sử dụng, không cần cài đặt hoặc quyền quản trị viên.

### 2. Biên dịch từ mã nguồn

Yêu cầu: Windows 11 (x64) + [Rust (`stable-x86_64-pc-windows-msvc`)](https://rustup.rs/)

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

# Rust 1.94+
cargo test --locked
cargo build --release --locked --bin WinPrintScreenEnhance
```

Đầu ra Cargo: `target/release/WinPrintScreenEnhance.exe` (`CARGO_TARGET_DIR` → `$CARGO_TARGET_DIR/release/`).

- Bản đã phát hành: `dist/WinPrintScreenEnhance.exe` + `dist/SHA256SUMS.txt`
- Bản thử nghiệm: `dist/test/<build>/WinPrintScreenEnhance.exe`
- [PowerShell · Dropbox](../ARCHITECTURE.md#ss-workspace)

<details>
<summary><b>Tùy chọn dòng lệnh và vị trí lưu dữ liệu</b></summary>

- **Không có tham số**: Mở Cài đặt hoặc khởi động ẩn nếu đã bật tùy chọn thu nhỏ xuống khay hệ thống.
- `--startup` / `--tray` / `--silent`: Khởi động trong khay hệ thống.
- `--capture` / `-c`: Mở ngay giao diện chụp.

**Lưu trữ cục bộ (không gửi dữ liệu sử dụng trong nền)**

- Cấu hình JSON: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\config.json`
- Cấu hình trong Registry: `HKCU\Software\PitroyTech\WinPrintScreenEnhance`
- Bộ nhớ đệm ảnh thu nhỏ của thông báo: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\Cache`
- Khởi động cùng Windows (nếu bật): `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\WinPrintScreenEnhance`
- Kiến trúc và lịch sử thay đổi: [`CHANGELOG.md`](../CHANGELOG.md) · [`FEATURE_MAP.md`](FEATURE_MAP.md) · [`UI_FLOW_STATE_GRAPH.md`](UI_FLOW_STATE_GRAPH.md)

</details>

## Giấy phép

Phát hành miễn phí theo giấy phép [MIT License](../LICENSE). Copyright (c) 2026 PitroyTech.

[PP-OCRv6 Tiny + PP-OCRv5 VI Synth · Apache 2.0](../assets/OCR_MODELS.md)
