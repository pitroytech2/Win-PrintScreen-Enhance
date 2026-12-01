# Win PrintScreen Enhance

**Trình nâng cấp phím chụp màn hình chuẩn Native cho Windows 11** — Giữ trọn 100% cảm giác quen thuộc của trình chụp gốc Windows 11 (`Snipping Tool` / `ScreenClippingHost`), nhưng phản hồi tức thì (`< 5 ms`), nhận diện cửa sổ chuẩn ShareX/Snagit, tinh chỉnh lại khung chọn sau khi quét, và chạy ngầm siêu nhẹ bằng **1 tệp `.exe` Rust Native duy nhất (`~1 MB`, `0% CPU` khi chờ, không kết nối mạng)**.

[![Platform](https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?logo=windows11&logoColor=white)](#)
[![Language](https://img.shields.io/badge/Core-Rust%20Win32%20%2F%20WinRT-DEA584?logo=rust&logoColor=black)](#)
[![License: MIT](https://img.shields.io/badge/License-MIT-22C55E.svg)](LICENSE)

> **English Summary:** *Win PrintScreen Enhance* is a single-binary, zero-telemetry Rust Win32/DWM/WinRT enhancement for the stock Windows 11 screen clipper. It preserves 1:1 native Windows 11 UX (smoky gray scrim, Fluent 2 top bar, native Hero Toast notification, seamless handoff to Snipping Tool OneOCR & Screen Recorder) while adding `< 5 ms` instant wake, ShareX/Snagit Z-order smart window snap, post-capture crop handles, 6 per-mode hotkeys, 4 post-capture toolbar themes, an eyedropper, and a 4-layer hotkey restore guard.

---

## 1. Bảng so sánh với trình chụp gốc của Windows 11 (`Snipping Tool`)

### A. Điểm giống hệt 1:1 (Giữ nguyên thói quen gốc của người dùng Windows 11)

| Khía cạnh trải nghiệm | Trình chụp gốc Windows 11 | Win PrintScreen Enhance |
|---|---|---|
| **Phím tắt quen thuộc** | `PrintScreen`, `Win + Shift + S`, `Alt + PrintScreen` | Giữ nguyên 100% các phím gốc; khi thoát tự trả lại toàn bộ phím cho Windows |
| **Hiệu ứng xám phủ mờ & quét sáng** | Màn hình phủ xám mờ, quét chọn tới đâu sáng rõ 100% tới đó | Tái tạo chuẩn lớp phủ xám khói `Smoky Gray Scrim` + cắt sáng `Spotlight Cutout` và tự ẩn thanh đỉnh khi kéo chuột |
| **Ngôn ngữ thiết kế Microsoft Fluent 2** | `Segoe UI Variable` + `Segoe Fluent Icons`, tự đồng bộ Sáng / Tối | Đồng bộ Light/Dark Mode theo hệ thống, bo góc WinUI 3, Tooltip trễ tự nhiên kèm hiệu ứng fade-in/out 60 FPS |
| **Đầy đủ các kiểu chụp & quay gốc** | Chữ nhật, Cửa sổ, Toàn màn hình, Vùng tự do, Quay màn hình | Hỗ trợ trọn vẹn cả 5 chế độ; phần Quay màn hình kết nối trực tiếp vào engine quay video gốc của Windows 11 |
| **Thông báo Hero Toast & Hậu kỳ OCR** | Bắn thông báo góc dưới phải kèm ảnh xem trước, bấm mở Snipping Tool | Bắn thông báo **WinRT `ToastGeneric` Hero Image** y hệt bản gốc vào Action Center (`Win + N`), bấm mở thẳng trong **Snipping Tool** (vẽ chú thích & trích xuất chữ **OneOCR**) |

### B. Điểm vượt trội hoàn toàn so với trình chụp gốc

| Hạng mục nâng cấp | Trình chụp gốc Windows 11 (`ScreenClippingHost`) | Win PrintScreen Enhance (`v0.8.0`) |
|---|---|---|
| **Tốc độ mở lớp phủ chụp** | Trễ `300 – 900 ms` (phải khởi tạo tiến trình XAML/UWP) | **Tức thì `< 5 ms`** (vẽ trực tiếp bằng GDI DIB + DWM trong RAM) |
| **Tốc độ hiện thông báo sau chụp** | Thường trễ `0.8 – 2.0 giây` sau khi thả chuột | **`4.6 – 11.7 ms` ngay khi nhả chuột** nhờ luồng MTA làm nóng sẵn (`wpe-toast-mta`) |
| **Bắt cửa sổ thông minh & Khử viền góc bo** | Phải đổi tay sang *Window*; chụp cửa sổ bo góc hay dính 4 góc nền tối phía sau | **Chuẩn ShareX / CleanShot X:** Tự bắt cửa sổ theo Z-order, **tự khử sạch 4 góc đen của cửa sổ bo tròn Windows 11** sang **Trong suốt (`PNG` Alpha)** hoặc **Màu trắng**, kèm tùy chọn **Giữ / Bỏ đổ bóng cửa sổ** sạch không dính chữ nền |
| **Chỉnh lại vùng chụp sau khi thả chuột** | Không có — quét lệch 1px phải hủy chụp lại từ đầu | Tùy chọn **Chép vào Clipboard & hiện thanh chỉnh sửa**: chép ngay vào Clipboard khi nhả chuột, đồng thời hiện **8 tay nắm kéo chỉnh lại biên** |
| **Phím tắt riêng cho từng chế độ** | Chỉ có phím mở chung (`PrtScn` / `Win+Shift+S` / `Win+Shift+R`) | **6 ô gán phím tắt độc lập** cho từng kiểu: *Chụp thông minh, Chữ nhật, Cửa sổ, Toàn màn hình, Tự do, Quay màn hình* |
| **Chuyển đổi Chụp ảnh ↔ Quay phim** | Chuyển chế độ chậm, mất vùng vừa căn | **Giữ lâu nhất có thể (`Hold-Until-Record`):** Trượt qua lại `[📷] ↔ [🎥]` độ trễ `0 ms`, bảo toàn nguyên khung vùng đã chọn; chỉ gọi trình quay gốc của Windows đúng lúc bấm **`● Bắt đầu`** |
| **Bắt phím xuyên cửa sổ quyền Admin** | Hay kẹt phím hoặc lỡ bung Start Menu khi đang mở app Admin | Luồng `WH_KEYBOARD_LL` thời gian thực tách biệt (`< 0.005 ms`), không bung Start Menu nhầm và không bị Windows gỡ hook |
| **Tùy biến Sáng/Tối, Ngôn ngữ & Giao diện** | Phụ thuộc cứng vào gói ngôn ngữ Store | **Sáng / Tối tự động theo Windows** (kể cả menu chuột phải System Tray), **Song ngữ Anh – Việt (`En–Vi`) tự nhận diện theo Windows**, **4 phong cách thanh hậu kỳ** (`Windows 11`, `macOS`, `Linux`, `Huawei`) + tay nắm `⋮⋮` kéo tự do |
| **Công cụ hút màu màn hình (`Eyedropper`)** | Không có (phải cài thêm PowerToys) | Tích hợp sẵn **Ống hút màu `#HEX`** trực tiếp trên thanh chụp |
| **Độ ổn định System Tray & Khởi động** | Tiến trình nền nặng (`40 – 90 MB` RAM) | **1 file `.exe` `~1 MB`**, `~8 – 14 MB` RAM, khởi động ẩn vào khay `< 0.3 ms` **không xoay vòng chuột**, tự ghim icon cạnh đồng hồ |
| **An toàn trả lại phím hệ thống** | N/A | **Bảo vệ 4 lớp** (Thoát thường, Tắt máy `WM_ENDSESSION`, Panic/SEH, và tiến trình canh gác `--restore-guard` `0% CPU` trả phím ngay cả khi bị *End Task*) |

---

## 2. Cấu trúc 5 Tab Cài đặt & Giá trị Mặc định Xuất xưởng (`v0.8.0`)

1. **Phím tắt (`Shortcuts`):** `PrintScreen` (**Bật**), `Win + Shift + S` (**Bật**), và 6 ô gán phím tắt riêng cho từng chế độ chụp (mặc định **Không dùng / None** để không xung đột ứng dụng khác).
2. **Khi chụp (`Capture`):**
   - Chế độ chụp mặc định: **Chụp thông minh (`Smart select`)**.
   - Sau khi chọn vùng chụp: **Chỉ chép vào Clipboard** *(mặc định chuẩn 1 bước của Windows 11)* hoặc **Chép vào Clipboard và hiện thanh chỉnh sửa**.
   - Khi chụp cửa sổ: Tùy chọn **Nền góc bo tròn** (**Trong suốt** / *Màu trắng*) và **Đổ bóng cửa sổ** (**Bỏ bóng** / *Giữ bóng*).
3. **Sau khi chụp (`After capture`):** Hiện thông báo sau khi chụp (**Bật**), mở ngay trong Snipping Tool (**Tắt**), tự động lưu tệp PNG (**Tắt**), thư mục lưu mặc định `Pictures\Screenshots`.
4. **Giao diện (`Appearance`):** Chế độ màu **Theo Windows (`Use system setting`)**, khung chọn chế độ chụp **Mặc định Windows 11**, thanh hậu kỳ **Windows 11** (`Windows 11 / macOS / Linux / Huawei`), vị trí khung chọn ở lần chụp tiếp **Về mặc định (`Reset`)**.
5. **Chung (`General`):** Ngôn ngữ hiển thị **Theo Windows (`Use system setting` — Tiếng Việt / English)**, khởi động cùng Windows (**Tắt**), khởi động thu nhỏ vào khay (**Tắt**), thu nhỏ vào khay khi đóng cửa sổ (**Bật**), và mở nhanh nơi lưu cấu hình (`config.json` & `Registry`).

---

## 3. Cài đặt & Biên dịch từ mã nguồn

### Chạy trực tiếp bản phát hành (Portable)
1. Tải `WinPrintScreenEnhance.exe` từ mục **Releases**.
2. Chạy trực tiếp (không cần cài đặt, không cần quyền Administrator). Biểu tượng sẽ xuất hiện ngay trên khay hệ thống cạnh đồng hồ Windows 11.

### Tự biên dịch từ mã nguồn (Build from Source)
Yêu cầu: **Windows 11 (x64)** + [Rust Toolchain (`stable-x86_64-pc-windows-msvc`)](https://rustup.rs/).

```powershell
git clone https://github.com/pitroytech2/win-printscreen-enhance.git
cd win-printscreen-enhance

# Chạy kiểm thử máy trạng thái giao diện (FSM UI Gates)
cargo test

# Biên dịch bản Release tối ưu (Zero-Console GUI)
cargo build --release --bin WinPrintScreenEnhance
```

Tệp thực thi độc lập nằm tại: `target\release\WinPrintScreenEnhance.exe`.

### Tham số dòng lệnh hỗ trợ
- *(Không tham số)*: Mở cửa sổ Cài đặt (hoặc ẩn vào khay nếu bật *Khởi động thu nhỏ vào khay hệ thống*).
- `--startup` / `--tray` / `--silent`: Khởi động ngầm tuyệt đối vào System Tray.
- `--capture` / `-c`: Mở ngay lớp phủ chụp màn hình (nếu ứng dụng đang chạy sẵn dưới khay sẽ kích hoạt ngay phiên đang chạy qua IPC nội bộ).

---

## 4. Minh bạch Lưu trữ, Quyền riêng tư & Dọn dẹp sạch 100%

- **100% Offline — Không Telemetry:** Ứng dụng không mở bất kỳ kết nối mạng nào (`WinInet` / `WinHTTP` / `Winsock` hoàn toàn không có trong cây phụ thuộc).
- **Nơi lưu cấu hình & bộ đệm:**
  - Tệp cấu hình JSON: `%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\config.json`
  - Nhánh Registry cấu hình: `HKCU\Software\PitroyTech\WinPrintScreenEnhance`
  - Bộ đệm ảnh thông báo xoay vòng (tối đa 12 ảnh gần nhất): `%LOCALAPPDATA%\PitroyTech\SmartSnip\Cache`
  - Khóa khởi động cùng Windows (chỉ tạo khi bật trong Tab *Chung*): `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\SmartSnip`
- **Tài liệu kiến trúc mã nguồn:**
  - Bản đồ phân hệ & hàm chi tiết: [`docs/FEATURE_MAP.md`](docs/FEATURE_MAP.md)
  - Sơ đồ máy trạng thái & cổng khóa giao diện: [`docs/UI_FLOW_STATE_GRAPH.md`](docs/UI_FLOW_STATE_GRAPH.md)

---

## Hình ảnh giao diện thực tế

| Thanh chụp & Chọn chế độ | Phím tắt riêng từng chế độ |
|---|---|
| ![Menu chế độ chụp](image/WSE%20(1).png)<br>![Thanh chụp đỉnh màn hình](image/WSE%20(2).png) | ![Tab Phím tắt](image/WSE%20(7).png) |

| Khi chụp & Sau khi chụp | Giao diện & Chung |
|---|---|
| ![Tab Khi chụp](image/WSE%20(3).png) | ![Tab Giao diện](image/WSE%20(5).png) |
| ![Tab Sau khi chụp](image/WSE%20(4).png) | ![Tab Chung](image/WSE%20(6).png) |

---

## Giấy phép (License)

Phát hành theo giấy phép mã nguồn mở [MIT License](LICENSE) — Copyright (c) 2026 PitroyTech.
