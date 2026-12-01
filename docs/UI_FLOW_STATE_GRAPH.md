# BẢN ĐỒ LUỒNG TRẠNG THÁI PHÂN CẤP & MA TRẬN KHÓA NÚT (`UI_FLOW_STATE_GRAPH.md`)
## Win PrintScreen Enhance `v0.9.1` — HSM Gatekeeper, Tự Cập Nhật Nguyên Tử `MoveFileExW`, 6 Tab STE100, Viền `Nét Liền / Nét Đứt` & Hào Quang Quang Học 2×

**Cập nhật lần cuối:** `2026-12-02`
**Kho mã nguồn & Phát hành công khai:** `https://github.com/pitroytech2/Win-PrintScreen-Enhance` (`v0.9.1` Latest)
**Tệp thực thi trung tâm:** [`src/main.rs`](../src/main.rs) · [`src/ui_gates.rs`](../src/ui_gates.rs) · [`src/capture_overlay.rs`](../src/capture_overlay.rs) · [`src/hub_window.rs`](../src/hub_window.rs) · [`src/updater.rs`](../src/updater.rs) · [`src/win_integration.rs`](../src/win_integration.rs)

---

## 1. Sơ Đồ Máy Trạng Thái Phân Cấp (`HSM stateDiagram-v2`)

```mermaid
stateDiagram-v2
    [*] --> StartupDispatch: Khởi chạy WinPrintScreenEnhance.exe
    StartupDispatch --> RestoreGuardDaemon: Cờ --restore-guard <pid> (Chờ tiến trình mẹ thoát để trả lại PrtScn cho Windows)
    StartupDispatch --> ProtocolHandoffExit: Cờ --toast-open (Mở ảnh trong Snipping Tool rồi thoát ngay)
    StartupDispatch --> PostUpdateCleanup: Cờ --post-update <old_pid> (Chờ PID cũ thoát -> xóa .exe.old -> mở thẳng Tab Giới thiệu)
    StartupDispatch --> SecondaryInstanceWake: Trùng Mutex Local\PitroySmartSnipSingleInstance_<Desktop> (Xóa cờ xoay chuột + AllowSetForegroundWindow + bắn WM_APP_SHOW_HUB)
    StartupDispatch --> TrayBackground: start_minimized_to_tray == true hoặc cờ --startup / --tray (Tắt xoay chuột < 0.3ms)
    StartupDispatch --> HubVisible: Mở trực tiếp & start_minimized_to_tray == false

    PostUpdateCleanup --> HubVisible: Mở Tab 6 Giới thiệu kèm thông báo Đã cập nhật thành công

    state RunningDaemon {
        TrayBackground: Chạy ngầm dưới System Tray (IsPromoted=1 hiện thẳng cạnh đồng hồ · Dedicated Hook Thread < 0.005ms)
        HubVisible: Cửa sổ Cài đặt 6 Tab (Lưu kép tức thì Registry SchemaVersion=11 + config.json)
        HubRecordingHotkey: Đang ghi tổ hợp phím tắt riêng cho 1 trong 6 chế độ (Khóa chuyển Tab & điều khiển khác)
        ManualUpdateBusy: Luồng wpe-manual-update (WinHTTP /releases/latest -> Tải luồng % -> Kiểm tra SHA-256 -> MoveFileExW)

        TrayBackground --> HubVisible: Nhấp chuột trái vào Tray / Mở lại ứng dụng
        HubVisible --> TrayBackground: Bấm nút X (khi close_to_tray == true)
        HubVisible --> HubRecordingHotkey: Bấm ô phím tắt của 1 trong 6 chế độ chụp
        HubRecordingHotkey --> HubVisible: Nhấn tổ hợp hợp lệ / Delete xóa về Không dùng / Esc hủy
        HubVisible --> ManualUpdateBusy: Bấm "Kiểm tra cập nhật" (Tab Chung hoặc Tab Giới thiệu)
        ManualUpdateBusy --> HubVisible: Đang ở bản mới nhất hoặc báo lỗi mạng/SHA-256
    }

    ManualUpdateBusy --> [*]: Có bản mới hợp lệ -> Đổi tên .exe sang .exe.old, thế .exe.new -> gọi --post-update rồi tự thoát
    HubVisible --> [*]: Bấm nút X (khi close_to_tray == false) hoặc bấm "Thoát ứng dụng"
    TrayBackground --> [*]: Chuột phải Tray -> "Thoát ứng dụng"

    RunningDaemon --> CaptureOverlay: Nhấn PrtScn / Win+Shift+S / 6 Phím tắt chế độ riêng / Menu Tray

    state CaptureOverlay {
        DimmedHover: Màn xám khói chuẩn Win 11 + Thanh đầu [📷|🎥] + Bắt cửa sổ (Nét liền/Nét đứt + Hào quang Glow 2x)
        DraggingTopBar: Cầm tay nắm 6 chấm tròn di chuyển Thanh chụp đầu
        ModeDropdownOpen: Mở menu 5 chế độ (Chụp thông minh · Chữ nhật · Cửa sổ · Toàn màn hình · Tự do)
        VideoHoverOrSelect: Chế độ Quay màn hình [🎥] giữ nguyên trong lớp phủ cho đến khi bấm "Bắt đầu"
        ColorEyedropper: Chế độ Hút mã màu #HEX
        PendingClickOrSweep: Đã nhấn chuột trái (< 4px chờ phân biệt Click bắt cửa sổ hay Kéo quét vùng)
        SweepingBrightRegion: Kéo chuột >= 4px -> Quét tới đâu sáng 100% tới đó
        FrozenGlowAdjust: Đóng băng vùng chọn + Hào quang Glow 2x nhịp thở + Thanh hậu kỳ 4 phong cách (Win 11 · macOS · Linux · Huawei)
        DraggingPostBar: Cầm tay nắm 6 chấm tròn di chuyển Thanh hậu kỳ
        ResizingOrMovingRegion: Kéo 8 tay nắm góc/cạnh hoặc phím mũi tên (Shift 10px, Ctrl co giãn biên)
        ExecutingHandoff: PostMessageW(WM_CLOSE) an toàn + Luồng MTA bắn Hero Toast (4.6-11.7ms) + Ghi PNG nguyên tử CREATE_NEW

        DimmedHover --> VideoHoverOrSelect: Bấm [🎥] trên SelectorBar (trượt mượt 60 FPS)
        VideoHoverOrSelect --> DimmedHover: Đổi ý bấm ngược về [📷] (bảo toàn vùng chọn)
        DimmedHover --> DraggingTopBar: Kéo tay nắm 6 chấm
        DraggingTopBar --> DimmedHover: Nhả chuột
        DimmedHover --> ModeDropdownOpen: Bấm nút chế độ chụp
        ModeDropdownOpen --> DimmedHover: Chọn chế độ chụp
        ModeDropdownOpen --> ExecutingHandoff: Chọn Toàn màn hình (khi chỉ lưu Clipboard)
        DimmedHover --> ColorEyedropper: Bấm Hút màu
        ColorEyedropper --> DimmedHover: Chuột phải
        DimmedHover --> PendingClickOrSweep: Nhấn chuột trái
        PendingClickOrSweep --> SweepingBrightRegion: Di chuột >= 4px
        PendingClickOrSweep --> FrozenGlowAdjust: Nhả chuột < 4px bắt cửa sổ (khi bật hiện thanh tùy chỉnh)
        PendingClickOrSweep --> ExecutingHandoff: Nhả chuột < 4px bắt cửa sổ (khi chỉ lưu Clipboard -> Khử 4 góc đen 4x4 MSAA)
        SweepingBrightRegion --> FrozenGlowAdjust: Nhả chuột (khi bật hiện thanh tùy chỉnh)
        SweepingBrightRegion --> ExecutingHandoff: Nhả chuột (khi chỉ lưu Clipboard / OCR tức thì)
        FrozenGlowAdjust --> FrozenGlowAdjust: Phím T xoay vòng nóng Windows 11 / macOS / Linux / Huawei
        FrozenGlowAdjust --> DraggingPostBar: Kéo tay nắm 6 chấm
        DraggingPostBar --> FrozenGlowAdjust: Nhả chuột
        FrozenGlowAdjust --> ResizingOrMovingRegion: Kéo 8 tay nắm biên (tự đồng bộ lại Clipboard & tệp PNG tự lưu)
        ResizingOrMovingRegion --> FrozenGlowAdjust: Nhả chuột
        FrozenGlowAdjust --> DimmedHover: Bấm Chụp lại / Chuột phải (xóa tệp tự lưu tạm chưa chốt)
        FrozenGlowAdjust --> ExecutingHandoff: Bấm Snipping Tool / Sao chép / Lưu PNG / Enter
        VideoHoverOrSelect --> ExecutingHandoff: Bấm "Bắt đầu" hoặc Enter -> Chuyển tọa độ sang trình quay gốc Windows 11
    }

    ColorEyedropper --> TrayBackground: Nhấp hút màu -> Chép #HEX + Bắn Toast
    ExecutingHandoff --> TrayBackground: Đóng bất đồng bộ WM_CLOSE -> Giữ nguyên trạng thái gọn dưới Tray
    CaptureOverlay --> TrayBackground: Nhấn Esc / Bấm Đóng (✕)
```

---

## 2. Ma Trận Khóa / Mở Điều Khiển Tập Trung (`src/ui_gates.rs`)

Toàn bộ trạng thái `enabled`, `highlighted` và `tooltip` của **6 Tab Cài Đặt (`HubUiGates`)**, **Thanh Chụp Đầu (`TopBarGates`)** và **Thanh Hậu Kỳ (`OverlayUiGates`)** đều được tính toán thuần hàm (pure function, `0` boolean rải rác) tại [`src/ui_gates.rs`](../src/ui_gates.rs):

| Phân nhóm / Điều khiển | Điều kiện **MỞ (`enabled = true`)** | Điều kiện **KHÓA (`enabled = false`)** & Giải thích tự động |
|---|---|---|
| **Sidebar (`6 Tab`):** `Hotkeys` · `WhenCapturing` · `AfterCapture` · `Appearance` · `General` · `About` | `recording_slot.is_none()` | Khóa chuyển Tab khi đang chờ nhấn tổ hợp phím mới (*"Nhấn Esc để hủy ghi phím trước khi chuyển mục"*). |
| **Sidebar (Đáy):** `BtnQuitApp` (`Thoát ứng dụng`) | `!overlay_active && !handoff_busy` | Khóa khi đang mở lớp phủ chụp hoặc đang bàn giao ảnh. |
| **Tab 1 (`Phím tắt`):** `TglInterceptPrtScn` · `TglInterceptWinShiftS` · `BtnRecordSlot[0..5]` | `!overlay_active && !handoff_busy` (và các dòng khác khóa khi 1 dòng đang ghi phím) | Dòng đang ghi sáng viền nổi bật kèm hướng dẫn `Delete` xóa / `Esc` hủy; các dòng còn lại khóa tạm chống xung đột. |
| **Tab 2 (`Khi chụp`):** `ComboDefaultSnipMode` · `TglFlowCopyOnly` · `TglFlowCopyAndAdjust` · `SegCorner*` · `SegShadow*` | `busy_reason.is_none()` | Khóa đồng bộ khi đang chụp hoặc đang ghi phím tắt. |
| **Tab 3 (`Sau khi chụp`):** `TglSendWinNotification` · `TglAutoSaveFile` · `ComboSaveNameFormat` (`4 định dạng`) | `busy_reason.is_none()` | Mọi dòng công tắc nhận click trên **toàn bộ chiều ngang hàng (`row_rect`)** để không bao giờ bấm trượt. |
| **Tab 3 (`Sau khi chụp`):** `TglAutoOpenSnip` | `snipping_tool_available && busy_reason.is_none()` | Tự khóa kèm giải thích nếu máy thiếu gói Windows 11 Snipping Tool. |
| **Tab 3 (`Sau khi chụp`):** `BtnPickSaveDir` / `BtnOpenSaveDir` | `!folder_dialog_open` / `is_valid_save_dir_path` | Chống mở chồng hộp thoại `IFileOpenDialog` hoặc mở thư mục rỗng. |
| **Tab 4 (`Giao diện`):** `ComboThemeMode` · `ComboTopBarStyle` · `SegTheme(4)` · `SegPos*` · `SwatchSmartColor(6)` · `BtnPickCustomSmartColor` · `SegSmartBorderSolid/Dashed` · `TglSmartBorderGlow` | `busy_reason.is_none()` | Hộp thoại `ChooseColorW` đặt `folder_dialog_open = true` trong lúc mở để khóa tái nhập an toàn. |
| **Tab 5 (`Chung`) & Tab 6 (`Giới thiệu`):** `BtnCheckUpdate` | `!update_busy && busy_reason.is_none()` | Tự khóa ngay khi luồng `WinHTTP` đang kiểm tra / đang tải `%` bản cập nhật mới để chống bấm đúp. |
| **Tab 6 (`Giới thiệu`):** `BtnOpenGitHubRepo` · `BtnOpenGitHubReleases` · `BtnOpenGitHubIssues` | `recording_slot.is_none()` | Mở trực tiếp URL GitHub qua `ShellExecuteW("open")`. |
| **Footer:** `BtnResetDefaults` (`Khôi phục mặc định`) | `busy_reason.is_none() && draft_config != factory_default()` | Tự khóa mờ khi toàn bộ 19 trường cấu hình đang khớp sẵn mặc định xuất xưởng. |
