# Changelog

All notable changes to **Win PrintScreen Enhance** are documented in this file.

## [v0.10.1] - 2026-12-06

### System Tray Overflow Fix
- **Respect Hidden Tray Overflow (`^`):** Removed post-capture / post-recording tray re-promotion and updated `promote_tray_icon_visibility()` to set `IsPromoted = 1` **only once on a brand-new install** (when `IsPromoted` has never been created in `HKCU\Control Panel\NotifyIconSettings`). Once you drag the tray icon into the hidden overflow flyout (`^`, `IsPromoted = 0`), it stays hidden permanently across screenshots, recordings, and system restarts.

<details>
<summary><b>Tiếng Việt — Tóm tắt thay đổi bản v0.10.1</b></summary>

<br />

- **Sửa lỗi icon System Tray tự nhảy ra ngoài sau khi chụp / quay:** Bỏ lệnh ép hiện lại icon sau mỗi lần chụp/quay và chỉ đặt `IsPromoted = 1` duy nhất ở lần chạy đầu tiên trong đời của tệp `.exe`. Khi bạn đã kéo icon vào ngăn ẩn `^` trên Taskbar, phần mềm giữ nguyên vị trí đó vĩnh viễn qua mọi lần chụp, quay và khởi động lại máy.

</details>

---

## [v0.10.0] - 2026-12-06

### Multi-Window Smart Select (`Ctrl + Click`) & Portable Autostart Self-Healing
- **Multi-Window Capture (`Ctrl + Click`):** In **Smart Select** and **Window** screenshot modes, hold **`Ctrl` + Left-click** to select multiple windows (`#1`, `#2`...; `Ctrl + Click` again on any selected window to deselect it).
  - Releasing `Ctrl` keeps all selected windows highlighted at 100% brightness for review while dimming non-selected background clutter; press **`Enter`** (or use the post-capture toolbar) to finalize.
  - Preserves the exact on-screen overlap between selected windows while turning **all areas outside the selected windows 100% transparent** (`4×4 MSAA SDF` rounded-corner matting + optional unified DWM drop shadow).
  - Added a dedicated toggle **Hold Ctrl + Click to select multiple windows** right inside the **Shortcuts** (`Phím tắt`) tab so the feature is easy to discover and toggle on/off.
- **Portable `.exe` Relocation Self-Healing (`Start with Windows`):**
  - Moving `WinPrintScreenEnhance.exe` from folder A to folder B and launching it (even while an older tray instance from folder A is still running) now automatically hands over to the new instance and updates `HKCU\...\Run\WinPrintScreenEnhance` + the `smartsnip:` toast protocol to path B.
  - If the `.exe` registered in `Run` is deleted/moved without launching the new copy — or disabled in Windows Task Manager (`StartupApproved\Run`) — **Start with Windows** automatically cleans up / reflects the disabled state accurately.

<details>
<summary><b>Tiếng Việt — Tóm tắt thay đổi bản v0.10.0</b></summary>

<br />

- **Chụp nhiều cửa sổ bằng `Ctrl + Click` (Nền ngoài tự động trong suốt 100%):** Ở chế độ **Chụp thông minh** và **Chụp cửa sổ**, giữ **`Ctrl` + Nhấp chuột trái** để chọn lần lượt nhiều cửa sổ (`#1`, `#2`...; `Ctrl + Click` lại vào cửa sổ đã chọn để bỏ chọn). Buông `Ctrl` vẫn giữ sáng các cửa sổ đã chọn để xem lại rồi nhấn **`Enter`** (hoặc bấm thanh hậu kỳ) để chốt ảnh PNG tách sạch toàn bộ phần nền thừa bên ngoài thành **trong suốt 100%** (kèm công tắc bật/tắt ngay trong Tab **Phím tắt**).
- **Tự chữa lành / tự hủy `Khởi động cùng Windows` khi dời tệp `.exe` Portable:** Khi di chuyển tệp `.exe` từ thư mục A sang thư mục B rồi mở lại (kể cả lúc bản ở A còn chạy ngầm dưới khay hệ thống), phần mềm tự động chuyển giao sang bản ở B và cập nhật khóa `Run` + giao thức Toast sang đường dẫn B mới; nếu xóa tệp ở A mà không mở lại hoặc tắt từ Task Manager (`StartupApproved\Run`), công tắc khởi động cùng Windows tự động hủy / phản ánh đúng trạng thái tắt.

</details>

---

## [v0.9.9] - 2026-12-06

### Built-in Screen Recording with Smart Select
- **Smart Select for Video Recording:** Screen recording is now built directly into **Win PrintScreen Enhance** with full **Smart Select** support. Switch to `[🎥]` on the top bar (or use the dedicated Screen Recording shortcut) and select your recording area the same way you take screenshots:
  - **Left-click once** to snap cleanly to any window under the cursor (scroll the mouse wheel to step into inner content panels).
  - **Press and drag** anywhere to select a custom rectangular region, or click **`[⛶]`** to select the full screen.
  - Switch freely between **`[📷 Screenshot]`** and **`[🎥 Screen Recording]`** in `0 ms` without losing your selected frame, and fine-tune edges with the 8 resize handles before pressing **Start** (`Enter`).
- **Hardware-Accelerated MP4 (`H.264 + AAC`) & Live Controls:**
  - Records `30 FPS` H.264 video and `48 kHz` stereo AAC audio via Windows Media Foundation & WASAPI without external dependencies (`~1.4 MB` single `.exe` preserved).
  - Live toggles for **System Audio (loopback)** and **Microphone** both before and during recording (microphone only opens when unmuted so Bluetooth headsets stay in high-quality stereo mode), **Pause / Resume** with zero audio/video drift, and a toggle to **Show or hide the mouse cursor** when recording.
  - Floating recording toolbar (`[● MM:SS] · [🔊] [🎙️] · [⏸] [⏹ Stop] · [🗑]`) and outer region frame use `WDA_EXCLUDEFROMCAPTURE`, staying completely invisible in the recorded video even if dragged across the capture area.
- **Native Windows 11 Post-Recording Flow (`Video Trim` + Clipboard):**
  - Stopping a recording copies the `.mp4` file directly to the Clipboard (`Ctrl + V` into chat apps or Explorer), saves to Windows 11's native **`Videos\Screen Recordings`** folder, sends a native Windows 11 Hero notification, and opens straight into Windows 11's built-in **Video Trim** editor.

### Settings, Appearance & System Integration
- **Independent Photo & Video Workflows:** Renamed and reorganized **Capture / Record** (`Khi chụp / quay`) and **After capture / rec** (`Sau khi chụp / quay`) with separate default folders (**`Pictures\Screenshots`** for `.png` and **`Videos\Screen Recordings`** for `.mp4`). Video Trim opens automatically after recording by default without affecting your fast Clipboard-only screenshot setup.
- **Separate Screenshot & Recording Borders:** Added independent border color pickers for Screenshot (`#0078D4`) and Screen Recording (`#F43F5E`), sharing solid/dashed border styles and adjustable border glow (default updated to **`40%`**).
- **Tray Pause & Guaranteed Shortcut Restoration:** Added **Pause Win PrintScreen Enhance** and **Start with Windows** toggles to the system tray menu, a **Quit app** button in Settings, and immediate restoration of native Windows 11 `PrintScreen` / `Win + Shift + S` shortcuts whenever paused or exited.

<details>
<summary><b>Tiếng Việt — Tóm tắt thay đổi bản v0.9.9</b></summary>

<br />

- **Tích hợp Quay màn hình MP4 trực tiếp kèm Smart Select:** Chế độ quay video `[🎥]` nay được xử lý trực tiếp ngay trong phần mềm với đầy đủ sức mạnh của **Smart Select** — nhấp chuột trái 1 lần để bắt khít cửa sổ (lăn chuột thu hẹp vào khung con), kéo thả để chọn vùng tùy ý, bấm `[⛶]` chọn toàn màn hình, gạt qua lại `0 ms` giữa `[📷 Chụp ảnh]` và `[🎥 Quay phim]` mà vẫn giữ nguyên khung đã chọn, kèm 8 điểm kéo tinh chỉnh biên trước khi bấm **Bắt đầu**.
- **Nén phần cứng H.264/AAC & Thanh điều khiển tàng hình:** Ghi hình `.mp4` `30 FPS` + âm thanh `48 kHz` Stereo AAC (bật/tắt nóng **Âm thanh hệ thống** và **Microphone**, **Tạm dừng / Tiếp tục** không lệch tiếng, tùy chọn **Hiển thị con trỏ chuột khi quay**). Khung viền vùng quay và thanh điều khiển nổi tự động tàng hình khỏi video kết xuất.
- **Kết nối liền mạch hậu kỳ gốc Windows 11:** Bấm **Dừng** tự động chép tệp `.mp4` vào Clipboard, lưu vào thư mục gốc **`Videos\Screen Recordings`**, hiện thông báo Windows 11 kèm ảnh xem trước và mở thẳng trình cắt **Video Trim** gốc của Windows.
- **Tách riêng cài đặt & thư mục lưu Ảnh / Video:** Tách độc lập thư mục lưu ảnh (`Pictures\Screenshots`) và video (`Videos\Screen Recordings`), tách màu viền chụp ảnh (`#0078D4`) và quay phim (`#F43F5E`) với mức Glow mặc định **`40%`**, đồng thời bổ sung nút **Tạm dừng** ở khay hệ thống & **Thoát ứng dụng** trả lại ngay 100% phím chụp gốc cho Windows.

</details>

---

## [v0.9.3] - 2026-12-03
- **Glow Thickness Slider (`0% – 100%`):** Added a Fluent slider under **Appearance -> During capture -> Glow thickness**, automatically disabled when **Border glow effect** is turned off.
- **Clean Hyperlinks in About Tab:** Replaced boxed buttons and raw URLs on the **About** page with clickable hyperlinks (**GitHub** · **Releases** · **Issues**).

## [v0.9.2] - 2026-12-03
- **Capture-Flow Appearance Layout (`Before -> During -> After`):** Organized **Appearance** and **Capture** settings chronologically into App Theme, During Capture, and After Capture cards.
- **One-Click Sidebar Update Button:** Moved **Check for updates** to the bottom-left sidebar with live `%` progress.

## [v0.9.1] - 2026-12-02
- **Initial Public Release:** Standalone Rust screen capture utility for Windows 11 with **Smart Select**, 4×4 MSAA rounded-corner matting, per-mode hotkeys, customizable Smart Select border & glow, 4 post-capture toolbar styles, SHA-256 self-updater, and English / Vietnamese UI.
