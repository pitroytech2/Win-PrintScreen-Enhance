<div align="center">
  <img src="assets/logo.svg" width="96" height="96" alt="Win PrintScreen Enhance Logo" />
  <h1>Win PrintScreen Enhance</h1>
  <p><b> Công cụ chụp màn hình gọn nhẹ cho Windows 11: Chụp thông minh, tốc độ phản hồi nhanh và giữ trọn luồng xử lý của Snipping Tool. </b></p>

  <p>
    <b>Tiếng Việt</b> · <a href="docs/README_EN.md">English</a>
  </p>

  <p>
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest"><img src="https://img.shields.io/badge/Release-v0.8.0-107C10?style=flat-square&logo=github" alt="Release v0.8.0" /></a>
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11 x64" />
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe"><img src="https://img.shields.io/badge/Portable-1.1%20MB%20EXE-0F766E?style=flat-square" alt="Portable 1.1 MB" /></a>
    <img src="https://img.shields.io/badge/Core-Rust%20Win32%20%2F%20DWM-CE422B?style=flat-square&logo=rust&logoColor=white" alt="Rust Win32" />
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-64748B?style=flat-square" alt="MIT License" /></a>
  </p>

  <br />

  <p>
    <a href="https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe">
      <img src="assets/download-vi.svg" height="52" alt="Tải xuống WinPrintScreenEnhance.exe" />
    </a>
  </p>

  <p>
    <a href="#giới-thiệu">Giới thiệu</a> ·
    <a href="#chụp-thông-minh-hoạt-động-thế-nào">Chụp thông minh</a> ·
    <a href="#giao-diện-thực-tế">Giao diện</a> ·
    <a href="#so-sánh-với-trình-chụp-gốc-windows-11">So sánh</a> ·
    <a href="#cài-đặt-và-biên-dịch">Cài đặt</a>
  </p>

  <br />

  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/hero-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="assets/hero-light.png" />
    <img src="assets/hero-dark.png" width="100%" alt="Giao diện Win PrintScreen Enhance" />
  </picture>
</div>

<br />

## Giới thiệu

Tôi viết phần mềm này vì quá khó chịu với sự ngớ ngẩn của công cụ chụp màn hình mặc định trên Windows. Mỗi lần bấm chụp, nó luôn bắt tôi phải chọn kiểu chụp trước và cho cảm giác mở lên rất nặng nề. Ngược lại, tôi hoàn toàn thích các bước xử lý sau khi chụp của Windows, nhất là khả năng nhận diện chữ (OCR) cùng giao diện đơn giản, dễ dùng trong Snipping Tool.

Vì vậy tôi quyết định viết **Win PrintScreen Enhance** để cải thiện hầu như mọi điểm yếu của phần mềm gốc: tăng tốc độ xử lý, thêm khả năng **Chụp thông minh**, mở rộng hệ thống tùy chọn như các phần mềm chụp ảnh trả phí, và giữ nguyên giao diện đơn giản, dễ sử dụng của Windows.

> [!TIP]
> Phần mềm hoàn toàn miễn phí, mã nguồn mở, không quảng cáo và không kết nối mạng. Toàn bộ chương trình nằm gọn trong 1 tệp `WinPrintScreenEnhance.exe` khoảng `1.1 MB`, tải về là chạy ngay mà không cần cài đặt.

## Chụp thông minh hoạt động thế nào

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
- Bốn kiểu khung nút tinh chỉnh sau khi chụp (Windows 11, macOS, Linux, Huawei) và tùy chọn tự nhớ vị trí khung ở lần chụp sau.
- Tích hợp ống hút lấy mã màu `#HEX` có kính lúp phóng đại từng điểm ảnh.
- Tự động lưu ảnh PNG kèm 4 kiểu đặt tên tệp chống ghi đè: chỉ ngày tháng kèm số thứ tự khi trùng (`2026-12-02.png`, `2026-12-02 (2).png`), đầy đủ ngày giờ phút giây (`2026-12-02_14-30-05.png`), `Screenshot + Ngày giờ` hoặc đánh số nối tiếp kiểu Windows (`Screenshot (1).png`).
- Tự động đổi giao diện Sáng / Tối và ngôn ngữ Tiếng Việt / Tiếng Anh theo cài đặt của Windows.
- Nằm gọn ở khay hệ thống (`~8 - 14 MB` RAM), khởi động nhanh không gây quay chuột và tự trả lại toàn bộ phím tắt cho Windows ngay khi tắt phần mềm.

## Giao diện thực tế

<table>
  <tr>
    <td width="50%" align="center">
      <img src="image/WSE%20(1).png" width="360" alt="Menu chế độ chụp" /><br />
      <img src="image/WSE%20(2).png" width="360" alt="Thanh công cụ chụp" /><br />
      <sub><b>Thanh công cụ chụp & Menu chế độ</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="image/WSE%20(7).png" alt="Tab Phím tắt" /><br />
      <sub><b>Đặt phím tắt riêng cho từng kiểu chụp</b></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="image/WSE%20(3).png" alt="Tab Khi chụp" /><br />
      <sub><b>Tùy chọn chế độ mặc định & thao tác sau chọn vùng</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="image/WSE%20(5).png" alt="Tab Giao diện" /><br />
      <sub><b>4 kiểu thanh tinh chỉnh & chế độ màu Sáng / Tối</b></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="image/WSE%20(4).png" alt="Tab Sau khi chụp" /><br />
      <sub><b>Thông báo Windows, Snipping Tool & tự lưu PNG</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="image/WSE%20(6).png" alt="Tab Chung" /><br />
      <sub><b>Ngôn ngữ, khay hệ thống & nơi lưu cấu hình</b></sub>
    </td>
  </tr>
</table>

## So sánh với trình chụp gốc Windows 11

| Hạng mục | Trình chụp gốc Windows 11 | Win PrintScreen Enhance |
| :--- | :--- | :--- |
| **Tốc độ mở màn hình chụp** | Trễ `300 - 900 ms` do khởi tạo tiến trình XAML | Mở ngay `< 5 ms` từ bộ nhớ đệm GDI / DWM |
| **Chế độ chụp khi vừa bấm phím** | Bắt chọn trước Vùng chữ nhật hoặc Cửa sổ | **Chụp thông minh**: nhấp chọn cửa sổ, lăn chọn vùng con, kéo quét vùng tự do |
| **Góc bo tròn & đổ bóng cửa sổ** | Dễ dính 4 góc nền tối phía sau cửa sổ | Tự tách sạch 4 góc sang trong suốt hoặc trắng; tùy chọn giữ / bỏ bóng đổ |
| **Căn chỉnh lại vùng chụp** | Không hỗ trợ, lệch tay phải chụp lại | Có tùy chọn giữ khung 8 điểm kéo để chỉnh lại biên chụp |
| **Phím tắt từng chế độ** | Chỉ có phím mở chung | 6 ô đặt phím tắt riêng cho từng chế độ chụp & quay |
| **Hậu kỳ OCR & Quay video** | Có sẵn trong Snipping Tool | Kết nối trực tiếp sang đúng Snipping Tool OCR & trình quay gốc của Windows |
| **Ống hút màu `#HEX`** | Không có | Có sẵn trên thanh chụp kèm kính lúp điểm ảnh |
| **Dung lượng & RAM chạy nền** | `40 - 90 MB` RAM | 1 tệp `.exe` `~1.1 MB`, `~8 - 14 MB` RAM, `0%` CPU khi chờ |

## Cài đặt và biên dịch

### 1. Chạy trực tiếp bản Portable (Khuyên dùng)

1. Tải tệp [`WinPrintScreenEnhance.exe`](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest/download/WinPrintScreenEnhance.exe) tại trang [Releases](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/latest).
2. Mở tệp vừa tải. Biểu tượng ứng dụng sẽ nằm ở khay hệ thống cạnh đồng hồ Windows 11 (không cần cài đặt, không cần quyền Admin).

### 2. Tự biên dịch từ mã nguồn

Yêu cầu: Windows 11 (x64) và [Rust Toolchain (`stable-x86_64-pc-windows-msvc`)](https://rustup.rs/).

```powershell
git clone https://github.com/pitroytech2/Win-PrintScreen-Enhance.git
cd Win-PrintScreen-Enhance

cargo test
cargo build --release --bin WinPrintScreenEnhance
```

Tệp thực thi sau khi biên dịch nằm tại `target\release\WinPrintScreenEnhance.exe`.

<details>
<summary><b>Tham số dòng lệnh & Nơi lưu cấu hình</b></summary>

<br />

**Tham số dòng lệnh:**
- *(Không tham số)*: Mở cửa sổ Cài đặt (hoặc ẩn vào khay nếu đã bật *Khởi động thu nhỏ vào khay hệ thống*).
- `--startup` / `--tray` / `--silent`: Khởi động ẩn trực tiếp vào khay hệ thống.
- `--capture` / `-c`: Kích hoạt màn hình chụp ngay lập tức.

**Nơi lưu trữ trên máy (100% Offline):**
- Tệp cấu hình JSON: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\config.json`
- Nhánh Registry cấu hình: `HKCU\Software\PitroyTech\WinPrintScreenEnhance`
- Bộ đệm ảnh thông báo xoay vòng (tối đa 12 ảnh): `%LOCALAPPDATA%\PitroyTech\SmartSnip\Cache`
- Khóa khởi động cùng Windows (chỉ tạo khi bật trong Tab *Chung*): `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\SmartSnip`
- Tài liệu kiến trúc mã nguồn: [`docs/FEATURE_MAP.md`](docs/FEATURE_MAP.md) · [`docs/UI_FLOW_STATE_GRAPH.md`](docs/UI_FLOW_STATE_GRAPH.md)

</details>

## Giấy phép

Phát hành miễn phí theo giấy phép [MIT License](LICENSE). Copyright (c) 2026 PitroyTech.
