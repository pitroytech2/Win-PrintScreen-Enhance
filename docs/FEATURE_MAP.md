# BẢN ĐỒ TÍNH NĂNG & KIẾN TRÚC MÃ NGUỒN (`FEATURE_MAP.md`)
## Win PrintScreen Enhance (`v0.9.3`) — Thanh Trượt Độ Dày Glow (`0%–100%`), Tách Nhóm Giao Diện Theo Luồng Chụp, Hyperlink `Giới Thiệu` Gọn Đẹp & Nút `Kiểm Tra Cập Nhật` Sidebar

**Cập nhật lần cuối:** `2026-12-02`
**Kho GitHub Công Khai (`Public`) & Tự Cập Nhật:** `https://github.com/pitroytech2/Win-PrintScreen-Enhance` (`v0.9.3` Latest — tệp độc lập `WinPrintScreenEnhance.exe` `~1.27 MB`, `0` phụ thuộc ngoài)
**Ngôn ngữ & Nền tảng:** Rust Native (`rustc 1.95`, `x86_64-pc-windows-msvc`, `PE_SUBSYSTEM = 2` Zero-Console GUI, Per-Monitor DPI v2 `GetDpiForMonitor`, WinRT `ToastNotificationManager`, `WinHTTP` TLS Self-Updater, `GetUserDefaultUILanguage` + `uxtheme.dll` Immersive Dark Menus)
**Tài liệu trạng thái & Đa ngôn ngữ đi kèm:** [`docs/UI_FLOW_STATE_GRAPH.md`](UI_FLOW_STATE_GRAPH.md) · [`README.md`](../README.md) (`EN` chính + `10` bản dịch `VI`, `ZH-CN`, `ZH-TW`, `JA`, `KO`, `ES`, `FR`, `DE`, `PT`, `RU` trong `docs/README_*.md`)

## 0. Triết Lý Sản Phẩm Cốt Lõi (`Win PrintScreen Enhance`)
- Đúc kết từ nhu cầu thực tế chụp hàng vạn bức ảnh màn hình trong công việc suốt nhiều năm và trải nghiệm qua hầu hết các phần mềm chụp ảnh trả phí lẫn miễn phí: chắt lọc những tính năng thực dụng nhất vào một tệp thực thi Rust siêu nhẹ (`~1.2 MB`), mang cảm giác thuần gốc (`100% Native`) của Windows 11.
- **Bổ sung thứ Windows mặc định còn thiếu — `Smart Select`:** Nhấn phím chụp là thao tác trực tiếp, phần mềm tự nhận biết người dùng muốn chụp cửa sổ (**nhấp chuột trái 1 lần**) hay chụp vùng tùy ý (**nhấn giữ chuột trái và kéo thả**) mà không cần chọn chế độ trước.
- **Giữ trọn sức mạnh hậu kỳ của Windows gốc:** Trình chụp mặc định của Windows 11 chỉ bất tiện ở bước bấm chụp, còn **sau khi chụp thì rất mạnh** (nhận diện chữ `OCR` chuẩn xác và chỉnh sửa cơ bản gọn nhẹ trong Snipping Tool). Vì vậy ứng dụng giữ nguyên trải nghiệm hậu kỳ gốc của Windows và nâng cấp bước chụp bằng `Smart Select` cùng bộ tiện ích thực chiến — đúng như tên gọi **Win PrintScreen Enhance**.

---

## 1. Kiến Trúc Phân Hệ & Bản Đồ Hàm Chi Tiết (`src/`)

### 0.9. `src/main.rs` — Khởi Động Ngầm Tức Thì Không Xoay Chuột (`Zero-Spin Daemon Startup`, Học Từ ShareX / Snipaste / Everything)
- `PeekMessageW(..., PM_NOREMOVE)` ngay dòng đầu `main()` + `dismiss_explorer_appstarting_cursor()` khi `start_hidden == true`:
  - Khi Explorer gọi chạy tệp `.exe` GUI với cờ `STARTF_FORCEONFEEDBACK`, nhân `win32kbase.sys` bật cờ `W32PF_APPSTARTING` (con trỏ chuột kèm vòng xoay xanh `IDC_APPSTARTING`) cho đến khi tiến trình vừa rút hàng đợi tin nhắn vừa hiện một cửa sổ cấp cao nhất (`zzzCalcStartCursorHide`), nếu không sẽ xoay suốt **5–7 giây**.
  - Khi ứng dụng cấu hình khởi động ẩn xuống System Tray (`SW_HIDE`), `dismiss_explorer_appstarting_cursor()` tạo một cửa sổ mồi `WS_POPUP` `1×1` trong suốt tuyệt đối (`WS_EX_LAYERED` `alpha = 0`, `WS_EX_TOOLWINDOW`, tọa độ `(-32000, -32000)`), gọi `ShowWindow(SW_SHOWNOACTIVATE)` -> `PeekMessageW` -> `DestroyWindow` trong **`< 0.3 ms`** để tắt ngay tức khắc vòng xoay chuột mà không nháy bất kỳ khung hình hay nút Taskbar nào.
- `spawn_out_of_process_restore_guard()` dùng trực tiếp `CreateProcessW` kèm cờ **`STARTF_FORCEOFFFEEDBACK` (`0x00000080`)**:
  - `std::process::Command::spawn()` mặc định của Rust không truyền `STARTF_FORCEOFFFEEDBACK`, khiến Windows tiếp tục xoay chuột chờ tiến trình canh gác `--restore-guard` (vốn không có cửa sổ và đứng chờ ở `WaitForSingleObject`). Việc truyền trực tiếp `STARTF_FORCEOFFFEEDBACK` kết hợp gọi `PeekMessageW` đầu hàm `run_out_of_process_restore_guard` triệt tiêu 100% hiện tượng xoay chuột từ tiến trình con.
- `current_desktop_mutex_wide()` + `AllowSetForegroundWindow` (Cô lập Single-Instance theo từng Win32 Desktop & Tự phục hồi):
  - Ghép tên Win32 Desktop hiện tại (`GetThreadDesktop` + `GetUserObjectInformationW(UOI_NAME)`) vào khóa `Local\PitroySmartSnipSingleInstance_<Desktop>` để các tiến trình chạy trong sandbox (`exebox-*`) không bao giờ khóa nhầm màn hình `Default` của người dùng.
  - Khi mở lần thứ 2: gọi ngay `dismiss_explorer_appstarting_cursor()` để triệt tiêu xoay chuột, cấp quyền `AllowSetForegroundWindow(existing_pid)` trước khi bắn `WM_APP_SHOW_HUB` để cửa sổ Cài đặt luôn bật thẳng lên tiền cảnh, và tự khởi chạy mới nếu không tìm thấy `HUB_WINDOW_CLASS` trên Desktop hiện tại.
- `wpe-bg-init` (Luồng khởi tạo hậu trường tách rời) & `SetUnhandledExceptionFilter(seh_crash_restore_filter)`:
  - Đưa toàn bộ tác vụ I/O Registry/WinRT (`ensure_aumid_and_protocol_registered`, `sync_autostart_registry`, `prewarm_toast_mta_engine`) ra luồng nền sau khi `GetMessageW` đã sẵn sàng, đồng thời bổ sung bẫy lỗi cấp SEH trả lại phím `PrintScreen` ngay cả khi lỗi phần cứng/FFI.

### 1.0. `src/hotkey_hook.rs` — Luồng Bắt Phím Thời Gian Thực Độc Lập (`Dedicated Hook Thread`) & Watchdog Chống Cướp Phím
- `HotkeyManager::new(notify_hub_hwnd)`:
  - Khởi chạy một **luồng hệ điều hành riêng biệt (`HotkeyWorkerThread`)** chỉ chạy vòng lặp `GetMessageW` siêu nhẹ (`< 0.005 ms`), tách rời hoàn toàn khỏi luồng GDI/PNG/WinRT để Windows Kernel **không bao giờ gỡ `WH_KEYBOARD_LL` do `LowLevelHooksTimeout` (`300ms`)**.
  - Bộ đếm Watchdog định kỳ tự kiểm tra `PrintScreenKeyForSnippingEnabled == 0` và tái khẳng định quyền sở hữu `RegisterHotKey(VK_SNAPSHOT)` phòng trường hợp `SnippingTool.exe` vừa mở/đóng can thiệp vào phím chụp.
- **Bảo vệ 4 lớp trả lại 100% phím tắt (`PrtScn`, `Win+Shift+S`, `Alt+PrtScn`, `Alt+S`) cho Windows 11 khi tắt phần mềm:**
  1. **Thoát bình thường (`Drop for HotkeyManager`) & Gạt tắt trong Cài đặt:** Luôn gọi `UnregisterHotKey` + `UnhookWindowsHookEx` **trước**, sau đó khôi phục `PrintScreenKeyForSnippingEnabled = 1` và gửi đồng bộ `WM_SETTINGCHANGE ("Keyboard")` thẳng tới toàn bộ cửa sổ của `explorer.exe` (`notify_explorer_keyboard_setting_changed`).
  2. **Tắt máy / Đăng xuất (`WM_QUERYENDSESSION` & `WM_ENDSESSION` trong `hub_window.rs`):** Trả lại cờ Registry trước khi Windows đóng phiên làm việc.
  3. **Bẫy lỗi (`std::panic::set_hook` trong `main.rs`):** Khôi phục ngay lập tức nếu có ngoại lệ.
  4. **Tiến trình canh gác `0% CPU` (`--restore-guard <main_pid>` trong `main.rs`):** Chờ sự kiện nhân `WaitForSingleObject(h_proc, INFINITE)` để ngay cả khi người dùng mở **Task Manager -> End Task** buộc dừng đột ngột, toàn bộ phím tắt vẫn được trả về nguyên vẹn cho Windows 11 trong `< 50 ms` rồi tự thoát sạch (`LeftoverProcs = 0`).

### 1.1. `src/win_integration.rs` — Tích Hợp Hệ Thống Windows 11 Gốc (Autostart, Tự Hiện Icon Tray `IsPromoted=1` & MTA Hero Toast)
- `promote_tray_icon_visibility()`:
  - Tự động bật `IsPromoted = 1` trong `HKCU\Control Panel\NotifyIconSettings` cho tệp thực thi hiện tại để biểu tượng `Win PrintScreen Enhance` **hiện thẳng ra khay hệ thống cạnh đồng hồ Windows 11** (không bị giấu vào ngăn mũi tên `^`).
- `prewarm_toast_mta_engine()` & `spawn_background_mta_handoff(...)`:
  - Khởi động sẵn một luồng MTA thường trực (`wpe-toast-mta`) ngay lúc bật ứng dụng, giữ nóng kết nối RPC `ToastNotifier` và `XmlDocument`.
  - Ngay khoảnh khắc thả chuột, nhận `Arc<Vec<u8>>` không sao chép, tạo ảnh thu nhỏ Hero `<= 640px` (`RGB`, `NoFilter` + `Fast`, `~1.5ms`), xóa thẻ treo cũ qua `RemoveGroupedTagWithId` (không bao giờ bị giữ trong hàng đợi 5 giây của Windows 11) và bắn thông báo trong **`4.6ms – 11.7ms`**, sau đó mới ghi nguyên tử `.tmp -> .png` ảnh 4K gốc cho Snipping Tool OneOCR.
- `sync_autostart_registry(enable: bool)`:
  - Ghi hoặc xóa khóa `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\SmartSnip` = `"\"<exe_path>\" --startup"` (không cần quyền Admin), cho phép ứng dụng tự khởi chạy cùng Windows.
- `ensure_aumid_and_protocol_registered()`:
  - Đăng ký `HKCU\Software\Classes\AppUserModelId\PitroyTech.SmartSnip` (kèm biểu tượng PNG `32×32`) và giao thức `HKCU\Software\Classes\smartsnip\shell\open\command` = `"\"<exe_path>\" --toast-open \"%1\""`.
  - Khi người dùng nhấp vào thẻ thông báo trong Windows 11 Action Center (`Win + N`) hoặc bấm nút **`Mở trong Snipping Tool (OCR)`** trên thông báo, Windows gọi lại `--toast-open` để mở đúng bức ảnh vừa chụp trong **Snipping Tool** mà không bật trùng tiến trình.
- `send_native_win11_hero_toast(...)`:
  - Gửi **Thông báo Windows 11 gốc (`ToastGeneric` + `<image placement="hero" src="file:///..."/>`)** giống hệt 100% thông báo của Snipping Tool bản gốc (ảnh xem trước khổ rộng ở nửa trên + dòng trạng thái Clipboard/Lưu tự động + nút hành động toàn chiều rộng bên dưới).
- `save_toast_cache_png(width, height, bgra)`:
  - Lưu bản đệm PNG quay vòng (giữ tối đa 12 ảnh gần nhất trong `%LOCALAPPDATA%\PitroyTech\SmartSnip\Cache`) để ngay cả khi người dùng **tắt Tự động lưu ảnh**, thông báo Windows 11 vẫn hiển thị được ảnh Hero sắc nét và vẫn mở sang Snipping Tool khi bấm vào sau đó!

### 1.2. `src/capture_overlay.rs` — Ma Trận Hiệu Ứng Xám Phủ Mờ Chuẩn Native Win 11 & Quét Sáng Tức Thì (`Spotlight Cutout`)
- **Lớp phủ xám khói chuẩn Windows 11 (`Smoky Gray Scrim`):**
  - Pha trộn trực tiếp lớp màn xám trung tính `rgba(48, 50, 56, 0.56)` lên ảnh chụp màn hình: màn hình nền Trắng dịu xuống xám dịu, còn màn hình nền Đen (Dark Mode IDE) phủ lớp sương xám mờ rõ rệt — ngay khoảnh khắc nhấn `PrtScn` người dùng thấy ngay toàn màn hình chuyển sang trạng thái xám phủ mờ.
- **Ma trận bắt điểm & quét sáng chuẩn Native:**
  - **Không bao giờ tự làm sáng cửa sổ toàn màn hình khi mới nhấn chụp:** Ở chế độ `Smart select`, toàn bộ màn hình giữ nguyên lớp xám phủ mờ; cửa sổ con dưới trỏ chuột chỉ hiện đường viền nét đứt mảnh gợi ý nhẹ.
  - **Quét phần nào sáng bừng phần đó (`DraggingRect` / `DraggingFreeform`):** Ngay khi nhấn giữ và kéo chuột (`>= 4px`), thanh công cụ đỉnh màn ẩn tức thì và vùng quét đến đâu lộ ra độ sáng/tương phản gốc `100%` đến đó kèm viền trắng `1.5px`.
  - **Thả chuột & Đóng an toàn bộ nhớ (`close_overlay` bất đồng bộ):** Tùy cấu hình sẽ chuyển thẳng sang xử lý ngầm (`spawn_background_mta_handoff` + gửi Hero Notification / mở Snipping Tool) hoặc dừng lạnh kèm **viền đổi màu Glow nhấp nháy nhịp thở (`~30 FPS`)**. Hàm `close_overlay()` đóng qua hàng đợi `PostMessageW(WM_CLOSE)` bất đồng bộ thay vì gọi `DestroyWindow` đệ quy ngay trên ngăn xếp `&mut OverlaySession`, triệt tiêu hoàn toàn lỗi Use-After-Free (`0xC0000005`) khi chụp tức thì (`freeze_and_adjust = false`).

### 1.3. `src/config.rs` & `src/fluent_gfx.rs` — Lưu Kép Tức Thì (`Registry` + `config.json`), Khởi Động Ẩn Tuyệt Đối & Hệ Biểu Tượng Microsoft Fluent 2
- **Lưu trữ kép tự động tức thì (`save_config` & `commit_live_config_change`):**
  - Ghi đồng thời toàn bộ 18 khóa có kiểu dữ liệu rõ ràng vào **`HKCU\Software\PitroyTech\WinPrintScreenEnhance`** và tệp **`%LOCALAPPDATA%\PitroyTech\WinPrintScreenEnhance\config.json`** ngay khoảnh khắc người dùng bấm bất kỳ công tắc nào (kèm hai nút **`Mở tệp`** & **`Registry`** ngay trong Tab **Chung**).
  - Khi bật **`Khởi động thu nhỏ vào khay hệ thống`**, `HubAppController::create_and_show(true)` truyền `SWP_HIDEWINDOW` và `ShowWindow(SW_HIDE)` để cửa sổ ẩn 100% ngay từ mili-giây đầu tiên (không nháy khung trên màn hình hay Taskbar).
- **Chuẩn phông chữ & hệ biểu tượng Microsoft Fluent 2 (`assets/app_icon.ico` + `load_embedded_fluent_icons` + `Segoe Fluent Icons`):**
  - Biểu tượng ứng dụng `.ico` đa phân giải **8 khung PNG khử răng cưa 4× MSAA (`16, 20, 24, 32, 40, 48, 64, 256 px`)** thiết kế theo ngôn ngữ **Fluent 2 Layered Azure-Cyan Viewfinder**: nạp đúng kích thước gốc `SM_CXSMICON` (`24×24` ở màn 4K 150% DPI) cho System Tray không mờ nhòe, `SM_CXICON` (`48×48`) qua `DrawIconEx` cho Sidebar/Task Manager, và tự trích xuất khung PNG `64×64` (`extract_png_frame_from_ico`) làm biểu tượng thông báo Windows 11 Action Center.
  - Bộ glyph nội bộ tuyển chọn từ `Segoe Fluent Icons` (`ANTIALIASED_QUALITY`): `\u{E765}` (`Keyboard`), `\u{E70E}` (`ChevronUp` khay hệ thống `^`), `\u{EE94}` (`Database/Registry`), `\u{E777}` (`UpdateRestore`), `\u{E896}` (`Download/Save`), `\u{EE6F}` (`Text Extractor`), `\u{F406}` (`ScreenSketch`), kết hợp tay nắm kéo 6 chấm tròn SDF trung tính (`draw_drag_grip_dots`) để không gây nhầm lẫn thị giác với nút Tạm dừng Video (`⏸`) cạnh cụm `[ 📷 | 🎥 ]`.
  - Bổ sung giao diện hậu kỳ **`Windows 11` (`PostCaptureTheme::Win11Fluent` — mặc định)** đồng bộ 100% ngôn ngữ `CommandBarFlyout` gốc kèm 8 tay nắm cắt ảnh viên thuốc `draw_win11_crop_handles`.
- **Hiệu ứng trượt hai chiều Chụp ảnh `[📷]` <-> Quay màn hình `[🎥]` & Cơ chế giữ lâu nhất trong lớp phủ (`Hold-Until-Record`):**
  - Khi bấm `[🎥]` (`TopBarBtnId::SegRecord`), ứng dụng **không thoát hay gọi Windows vội** mà trượt mượt thanh chỉ báo `WinUI 3 SelectorBar` sang chế độ Quay màn hình ngay bên trong lớp phủ nhanh (`[ ⋮⋮ ] [ 📷 | 🎥 ] | [ ⛶ ] | [ ✕ ]`).
  - Người dùng có thể đổi ý bấm ngược về `[📷]` bất cứ lúc nào với độ trễ `0 ms` (kể cả sau khi đã quét chọn vùng quay, vùng chọn được bảo toàn nguyên vẹn sang chế độ chụp ảnh!).
  - Hỗ trợ bắt cửa sổ thông minh, kéo vùng chữ nhật, hoặc bấm `[⛶]` chọn toàn màn hình kèm thanh điều khiển trước khi quay chuẩn Windows 11 (`[ ● Bắt đầu ] | W × H | [ 📷 ] [ 🎥 ] | [ ✕ ]` + viền nét đứt trắng-đỏ + 8 tay nắm viên thuốc).
  - Chỉ đúng khoảnh khắc người dùng bấm **`Bắt đầu`** (hoặc nhấn `Enter`), `spawn_native_win11_video_recorder()` trong `src/win_integration.rs` mới kích hoạt `ms-screenclip:?type=recording&source=ScreenRecorderHotKey` và tự động truyền tọa độ khung vùng quay sang cửa sổ `XamlWindow` của Windows 11 Snipping Tool (ưu tiên kéo góc Dưới-Trái lên Trên-Phải để không chạm thanh công cụ đỉnh màn hình).
- **Tooltip độ trễ tự nhiên + mờ dần 60 FPS (`sync_tooltip_target` + `draw_active_tooltip_faded`) & Nút Chụp lại `\u{E722}`:**
  - Chờ tự nhiên `380 ms` khi mới đưa chuột vào nút (`95 ms` khi lướt nhanh sang nút kế cận), sau đó kết xuất mờ dần + nâng nhẹ `2.5px` (`PopupThemeTransition` ~`105 ms` fade-in / ~`90 ms` fade-out) trên vùng đệm DIB và tự ngắt `KillTimer` khi ổn định (`0% CPU`).
  - Nút `Chụp lại` cạnh nút `Snipping Tool` trên thanh hậu kỳ dùng biểu tượng máy ảnh `\u{E722}` thay vì mũi tên xoay tròn.
- `HubTab` (6 nhóm theo đúng thứ tự thiết kế chuẩn STE100 + Nút **`Kiểm tra cập nhật`** cố định ở đáy cột trái thay cho nút *Thoát ứng dụng*):
  1. `Hotkeys` (**Phím tắt** — `PrintScreen`, `Win + Shift + S` + **6 phím tắt riêng cho từng loại chụp**: `Chụp thông minh`, `Vùng chữ nhật`, `Cửa sổ`, `Toàn màn hình`, `Vùng tự do`, `Quay màn hình`; hỗ trợ phím `Delete` xóa nhanh về `Không dùng`)
  2. `WhenCapturing` (**Khi chụp** — tách thành 3 thẻ độc lập theo trình tự chụp: (a) `Kiểu chụp mặc định` trước khi chụp, (b) **`Khi chụp cửa sổ`**: `Nền góc bo tròn` + `Đổ bóng cửa sổ`, và (c) **`Sau khi chọn vùng chụp`**: `Chỉ lưu vào Clipboard` hoặc `Lưu vào Clipboard và hiện thanh tùy chỉnh`)
  3. `AfterCapture` (**Sau khi chụp** — gồm `Hiện thông báo sau khi chụp`, `Mở ngay trong Snipping Tool`, `Tự động lưu tệp PNG` [mặc định **Bật** giống Windows 11], **`Định dạng tên tệp`** [`Ngày tháng + STT`, `Ngày giờ đầy đủ`, `Screenshot + Ngày giờ`, `Screenshot + STT`], và `Thư mục lưu` ưu tiên `SHGetKnownFolderPath(FOLDERID_Screenshots)`)
  4. `Appearance` (**Giao diện** — `SchemaVersion = 12`, tách bạch thành **3 thẻ độc lập theo đúng luồng chụp**: (a) **Thẻ 1 — Ứng dụng:** `Chế độ màu` [`Theo Windows / Sáng / Tối`]; (b) **Thẻ 2 — `Khi chọn vùng chụp`:** `Khung chọn chế độ chụp` + `Màu viền khung bắt` [6 ô màu + `ChooseColorW` `smart_border_rgb`] + `Kiểu đường bao quanh` [`Nét liền` / `Nét đứt`] + `Hiệu ứng phát sáng viền (Glow)` + **Thanh trượt `Độ dày hiệu ứng Glow` (`FluentSlider` `0% – 100%`, `100%` = độ tỏa tối đa hiện tại, `0%` = tắt hẳn độ dày, tự động vô hiệu hóa mờ kèm giải thích khi công tắc `Glow` đang tắt)**; (c) **Thẻ 3 — `Sau khi chọn vùng chụp`:** `Khung chọn sau khi chụp` [`Windows 11 / macOS / Linux / Huawei`] + `Vị trí khung chọn ở lần chụp tiếp`)
  5. `General` (**Chung** — `Ngôn ngữ hiển thị`, `Khởi động cùng Windows`, `Khởi động thu nhỏ vào khay hệ thống`, `Thu nhỏ vào khay khi đóng cửa sổ`, và `Nơi lưu cấu hình`)
  6. `About` (**Giới thiệu** — thông tin phiên bản `Win PrintScreen Enhance`, tác giả `PitroyTech`, giấy phép `MIT License`, kèm 3 liên kết chữ **Hyperlink** xanh gọn tinh tế **`GitHub`** · **`Bản phát hành`** · **`Báo lỗi`** qua `ControlVisualKind::InlineHyperlink` không bày URL thô dài dòng)
- **Nút `Kiểm tra cập nhật` cố định ở góc dưới trái Sidebar (`SidebarUpdateBtn`):** Thay thế nút *Thoát ứng dụng* (thoát hẳn ứng dụng thực hiện qua chuột phải biểu tượng System Tray), giúp bấm kiểm tra/tải bản mới từ bất kỳ tab nào và hiển thị tiến độ `%` trực tiếp trên nút cùng thanh trạng thái đáy cửa sổ.

### 1.6. `src/updater.rs` — Kiểm Tra & Tự Tải Bản Cập Nhật Thủ Công Qua `WinHTTP` + Tự Thay Thế Nguyên Tử Tệp `.exe` Đang Chạy (`v0.9.0`)
- `start_manual_check_and_download()`, `run_update_workflow()` & `sha256_hex()`:
  - **Không bao giờ tự động kết nối mạng ngầm lúc khởi động:** Chỉ khi người dùng chủ động bấm nút **`Kiểm tra cập nhật`** trong Tab *Chung*, luồng `wpe-manual-update` mới gọi `winhttp.dll` (`HTTPS TLS`) tới GitHub Releases API (`/releases/latest`), so sánh bộ số `parse_semver_tuple` với `CARGO_PKG_VERSION`.
  - Nếu có phiên bản mới hơn: tự động tải luồng nhị phân `.exe` kèm cập nhật phần trăm trực tiếp lên giao diện (`WM_APP_UPDATE_STATE`), kiểm tra chữ ký `MZ` và xác thực mã băm **FIPS 180-4 SHA-256** khớp với trường `digest` của GitHub trước khi lưu tạm sang `<App>.exe.new`.
- `apply_staged_update_and_spawn_new()` & `cleanup_old_replaced_binary()`:
  - Lợi dụng cơ chế `FILE_SHARE_DELETE` của trình nạp ảnh thực thi Windows NTFS: gọi `MoveFileExW` đổi tên tệp `.exe` đang chạy sang `<App>.exe.old`, sau đó chuyển nguyên tử `<App>.exe.new` vào đúng đường dẫn gốc `<App>.exe` (tự động hoàn tác `<App>.exe.old -> <App>.exe` nếu bước 2 gặp lỗi).
  - Khởi chạy tiến trình mới với cờ `--post-update <old_pid>` (`STARTF_FORCEOFFFEEDBACK`), tiến trình mới chờ tiến trình cũ thoát hẳn rồi tự xóa sạch `<App>.exe.old` và mở lại cửa sổ báo cập nhật thành công.

### 1.3.1. `src/window_snap.rs` & `src/snipping_bridge.rs` — Nhận Diện Cửa Sổ Z-Order, Khử Viền Đen 4 Góc Bo Tròn (`4×4 MSAA SDF`) & Tái Tạo Đổ Bóng DWM
- `enumerate_snap_candidates()`, `detect_win11_corner_radius_px()` & `process_snapped_window_bgra()`:
  - Quét Z-order từ trên xuống dưới, tự động lọc sạch các lớp phủ xuyên chuột (`WS_EX_LAYERED | WS_EX_TRANSPARENT`), cửa sổ ẩn bằng `LWA_ALPHA < 15`, khung `ApplicationFrameWindow` rỗng của UWP, cửa sổ `DWMWA_CLOAKED != 0`, kiểm tra `PtInRegion` với `GetWindowRgn`, lấy khung thực `DWMWA_EXTENDED_FRAME_BOUNDS` và đo chính xác bán kính góc bo DWM theo DPI (`8.0 * dpi_scale` cho cửa sổ chuẩn Windows 11, `4.0 * dpi_scale` cho menu nổi, `0.0` khi cửa sổ phóng đại `IsZoomed`).
  - **Khử sạch 4 góc đen (`WindowCornerBg::Transparent` / `White`):** Cắt siêu lấy mẫu `4×4 MSAA` theo trường khoảng cách `sdf_round_box` kèm khử ám màu viền `1px`, chuyển 4 góc ngoài khung bo tròn thành **Trong suốt (`alpha = 0`)** hoặc **Màu trắng (`#FFFFFF`)**.
  - **Tùy chọn Đổ bóng cửa sổ (`window_shadow: false / true`):** Khi bật *Giữ bóng*, mở rộng khung đệm sạch và dựng đổ bóng 2 tầng chuẩn DWM Elevation (không dính chữ hay hình nền của cửa sổ phía sau!).
  - **Clipboard kênh Alpha kép (`copy_bgra_to_clipboard`):** Ghi đồng thời định dạng `"PNG"` RGBA nguyên vẹn (để Telegram, Discord, Figma, Trình duyệt, Word, Paint dán giữ nguyên góc trong suốt và bóng đổ mềm) cùng bản `CF_DIB` pha nền trắng `#FFFFFF` để phần mềm Win32 cũ không bao giờ dán ra viền đen.

### 1.3.2. `src/i18n.rs` & `src/fluent_gfx.rs` — Song Ngữ `En–Vi` Kiểm Tra Biên Dịch 100% (`STE100`) & Giao Diện Sáng/Tối Đồng Bộ Theo Windows 11 (`SchemaVersion = 8`)
- `AppLang` (`System`, `Vi`, `En`) + `detect_windows_ui_lang()`:
  - Tự động đọc ngôn ngữ hiển thị Windows qua `GetUserDefaultUILanguage()` (`LANG_VIETNAMESE = 0x2A` -> `UiLang::Vi`, các ngôn ngữ khác -> `UiLang::En`), hoặc cho phép khóa cứng `Tiếng Việt` / `English` ngay tại đầu Tab **Chung / General** với độ trễ cập nhật giao diện `0 ms`.
  - `Tr(UiLang)`: Chuẩn hóa toàn bộ câu chữ theo ASD-STE100 (loại bỏ mở ngoặc song ngữ thừa, đồng nhất động từ ngắn gọn trên 5 Tab, Menu khay hệ thống, Thanh chụp đầu, 4 giao diện hậu kỳ, Tooltip và Thông báo Windows 11 Hero Toast).
- `AppThemeMode` (`System`, `Light`, `Dark`) + `FluentTheme::resolve()` + `sync_win32_immersive_menu_theme()`:
  - Mặc định theo chế độ Sáng/Tối của Windows (`AppsUseLightTheme`) và tự chuyển màu trực tiếp khi nhận thông điệp `WM_SETTINGCHANGE` trên cả `HubWindow` lẫn `CaptureOverlay`.
  - Gọi `uxtheme.dll` ordinal `135` (`SetPreferredAppMode`) & `136` (`FlushMenuThemes`) để cả menu chuột phải dưới System Tray (`TrackPopupMenu`) và hộp thoại hệ thống hiển thị đúng giao diện Tối/Sáng chuẩn Windows 11.
- `copy_current_selection_to_clipboard_silent()` trong `src/capture_overlay.rs`:
  - Khi bật chế độ *"Chép vào Clipboard và hiện thanh chỉnh sửa"*, ảnh vùng chọn được chép vào Clipboard ngay khoảnh khắc nhả chuột (và tự cập nhật lại nếu người dùng kéo chỉnh 8 tay nắm biên).

### 1.4. `src/ui_gates.rs` — Cổng Trạng Thái Tập Trung (`FSM / HSM Single-Source-of-Truth Gatekeeper`)
- `compute_hub_ui_gates()`, `compute_top_bar_gates()`, `compute_overlay_ui_gates()`:
  - Quản lý tập trung 100% điều kiện mở/khóa (`Dirty-Check`, `Busy-Gate`, `Compat-Gate`) và giải thích tiếng Việt tự động (`tooltip_vi`) cho toàn bộ 4 Tab Cài đặt, Thanh chụp đầu và Khung nút hậu kỳ.

### 1.5. `src/hub_window.rs` — Bảng Điều Khiển Tinh Gọn Không Nút Thừa & Chuẩn `Close-to-Tray`
- Đã loại bỏ hoàn toàn nút `Chụp màn hình mới` trên Sidebar theo yêu cầu, đưa **`Phím tắt`** lên vị trí đầu tiên trên cột trái.
- Tôn trọng triệt để `start_minimized_to_tray` (khi bật hoặc khi Windows tự gọi lúc đăng nhập `--startup`, ứng dụng vào thẳng System Tray không bung cửa sổ) và `close_to_tray` (bấm `✕` thu gọn êm xuống Tray; sau mỗi lần chụp luôn giữ nguyên trạng thái nằm gọn dưới Tray).
