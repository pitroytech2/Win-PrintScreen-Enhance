# BẢN ĐỒ LUỒNG TRẠNG THÁI PHÂN CẤP & MA TRẬN KHÓA NÚT (`UI_FLOW_STATE_GRAPH.md`)
## Win PrintScreen Enhance `v0.7.0` — HSM Gatekeeper & Chuẩn Giao Diện STE100 (5 Nhóm Cài Đặt · Khởi Động & Tray · Màn Xám Phủ Mờ · WinRT Hero Toast)

**Cập nhật:** `2026-12-01`
**Tệp thực thi trung tâm:** [`src/ui_gates.rs`](../src/ui_gates.rs) · [`src/capture_overlay.rs`](../src/capture_overlay.rs) · [`src/hub_window.rs`](../src/hub_window.rs) · [`src/win_integration.rs`](../src/win_integration.rs)

---

## 1. Sơ Đồ Máy Trạng Thái Phân Cấp (`HSM stateDiagram-v2`)

```mermaid
stateDiagram-v2
    [*] --> StartupDispatch: Khởi chạy SmartSnip.exe
    StartupDispatch --> ProtocolHandoffExit: Có cờ --toast-open (Mở ảnh trong Snipping Tool rồi thoát ngay)
    StartupDispatch --> TrayBackground: start_minimized_to_tray == true hoặc cờ --startup / --tray
    StartupDispatch --> HubVisible: Lần đầu mở trực tiếp & start_minimized_to_tray == false

    state RunningDaemon {
        TrayBackground: Chạy ngầm êm dưới System Tray (Lắng nghe PrtScn & Win+Shift+S)
        HubVisible: Cửa sổ Cài đặt (Tab 1 Phím tắt mở đầu tiên · Dirty-Gate quản lý nút Lưu)
        HubRecordingHotkey: Đang lắng nghe tổ hợp phím phụ mới (Khóa chuyển Tab & điều khiển khác)

        TrayBackground --> HubVisible: Nhấp chuột trái vào biểu tượng Tray / Mở lại ứng dụng
        HubVisible --> TrayBackground: Bấm nút X (khi close_to_tray == true)
        HubVisible --> HubRecordingHotkey: Bấm Đổi phím tắt phụ
        HubRecordingHotkey --> HubVisible: Nhấn tổ hợp hợp lệ hoặc Esc
    }

    HubVisible --> [*]: Bấm nút X (khi close_to_tray == false) hoặc bấm "Thoát hẳn ứng dụng"
    TrayBackground --> [*]: Chuột phải Tray -> "Thoát hẳn ứng dụng"

    RunningDaemon --> CaptureOverlay: Nhấn PrtScn / Win+Shift+S / Phím phụ / Menu Tray

    state CaptureOverlay {
        DimmedHover: Toàn màn hình XÁM PHỦ MỜ chuẩn Win 11 + Thanh chụp đỉnh màn (có tay nắm ⋮⋮ nhớ chỗ)
        DraggingTopBar: Đang cầm ⋮⋮ di chuyển Thanh chụp
        ModeDropdownOpen: Đang mở menu 5 chế độ chụp
        ColorEyedropper: Chế độ Ống hút màu Crosshair
        PendingClickOrSweep: Đã nhấn chuột trái -> ẨN NGAY Thanh chụp (<4px chờ phân tách)
        SweepingBrightRegion: Kéo chuột >=4px -> QUÉT TỚI ĐÂU SÁNG 100% TỚI ĐÓ + Viền trắng 1.5px
        FrozenGlowAdjust: Đóng băng vùng sáng + Viền đổi màu GLOW NHẤP NHÁY + Khung nút 3 Theme (có ⋮⋮ nhớ chỗ)
        DraggingPostBar: Đang cầm ⋮⋮ di chuyển Khung nút hậu kỳ
        ResizingOrMovingRegion: Kéo tay nắm góc / cạnh vùng chụp
        ExecutingHandoff: Xuất Clipboard / Tệp PNG / Gửi WinRT Hero Toast / Mở Snipping Tool

        DimmedHover --> DraggingTopBar: Kéo tay nắm ⋮⋮ trên Thanh chụp
        DraggingTopBar --> DimmedHover: Nhả chuột (Lưu nhớ chỗ tức thì)
        DimmedHover --> ModeDropdownOpen: Bấm nút chọn kiểu chụp
        ModeDropdownOpen --> DimmedHover: Chọn kiểu chụp
        ModeDropdownOpen --> ExecutingHandoff: Chọn Full screen (khi tắt Đóng băng)
        DimmedHover --> ColorEyedropper: Bấm Eyedropper
        ColorEyedropper --> DimmedHover: Chuột phải
        DimmedHover --> PendingClickOrSweep: Nhấn chuột trái vào màn hình
        PendingClickOrSweep --> SweepingBrightRegion: Di chuột >=4px (Quét sáng vùng chọn!)
        PendingClickOrSweep --> FrozenGlowAdjust: Nhả chuột <4px bắt cửa sổ (khi bật Đóng băng)
        PendingClickOrSweep --> ExecutingHandoff: Nhả chuột <4px bắt cửa sổ (khi tắt Đóng băng)
        SweepingBrightRegion --> FrozenGlowAdjust: Nhả chuột (khi bật Đóng băng)
        SweepingBrightRegion --> ExecutingHandoff: Nhả chuột (khi tắt Đóng băng / Text Extractor)
        FrozenGlowAdjust --> FrozenGlowAdjust: Phím T đổi nóng giữa macOS / GNOME / Huawei
        FrozenGlowAdjust --> DraggingPostBar: Kéo tay nắm ⋮⋮ trên Khung nút hậu kỳ
        DraggingPostBar --> FrozenGlowAdjust: Nhả chuột (Lưu nhớ chỗ tức thì)
        FrozenGlowAdjust --> ResizingOrMovingRegion: Kéo điểm neo vùng chọn
        ResizingOrMovingRegion --> FrozenGlowAdjust: Nhả chuột
        FrozenGlowAdjust --> DimmedHover: Bấm Chọn lại / Chuột phải
        FrozenGlowAdjust --> ExecutingHandoff: Bấm Mở Snipping Tool / Hoàn tất / Copy / Save / Enter
    }

    ColorEyedropper --> TrayBackground: Nhấp hút màu -> Chép #HEX + Gửi Thông báo Windows
    ExecutingHandoff --> TrayBackground: Hoàn tất -> Nằm gọn dưới Tray + Bắn WinRT Hero Notification (như Win gốc!)
    CaptureOverlay --> TrayBackground: Nhấn Esc / Bấm Đóng (X)
```

---

## 2. Ma Trận Khóa / Mở Toàn Bộ Điều Khiển (`3 Cảnh × 32 Điều Khiển`)

### Cảnh A — Cửa Sổ Cài Đặt 4 Phân Nhóm Chức Năng (`HubWindow` — Không Còn Nút Chụp Thừa)
| Phân nhóm / Phần tử | Điều kiện **ENABLE (Bật)** | Điều kiện **DISABLE (Khóa mờ)** & Lý do giải thích tiếng Việt (`tooltip_vi`) |
|---|---|---|
| **Sidebar (Đầu tiên):** `NavTabHotkeys` (`1. Phím tắt`) | `!recording_hotkey` | *"Đang chờ nhấn tổ hợp phím mới — nhấn Esc để hủy trước khi chuyển mục."* |
| **Sidebar:** `NavTabGeneral` (`2. Chung & Khởi động`) | `!recording_hotkey` | *"Đang chờ nhấn tổ hợp phím mới — nhấn Esc để hủy trước khi chuyển mục."* |
| **Sidebar:** `NavTabCaptureUi` (`3. Giao diện chụp`) | `!recording_hotkey` | *"Đang chờ nhấn tổ hợp phím mới — nhấn Esc để hủy trước khi chuyển mục."* |
| **Sidebar:** `NavTabAfterCapture` (`4. Sau khi chụp`) | `!recording_hotkey` | *"Đang chờ nhấn tổ hợp phím mới — nhấn Esc để hủy trước khi chuyển mục."* |
| **Sidebar (Đáy):** `BtnQuitApp` (`Thoát hẳn ứng dụng`) | `!overlay_active && !handoff_busy` | *"Đang xử lý phiên chụp màn hình."* |
| **Tab 1 (Phím tắt):** `TglInterceptPrtScn` | `!overlay_active && !recording_hotkey` | *"Đang bận thao tác chụp hoặc ghi phím tắt."* |
| **Tab 1 (Phím tắt):** `TglInterceptWinShiftS` | `!overlay_active && !recording_hotkey` | *"Đang bận thao tác chụp hoặc ghi phím tắt."* |
| **Tab 1 (Phím tắt):** `BtnRecordHotkey` | `!overlay_active && !handoff_busy` | *"Đang trong phiên chụp màn hình."* |
| **Tab 2 (Chung):** `TglStartWithWindows` (`Khởi động cùng Windows`) | `!overlay_active && !recording_hotkey` | *"Đang bận thao tác chụp hoặc ghi phím tắt."* |
| **Tab 2 (Chung):** `TglStartMinimized` (`Khởi động thu nhỏ vào Tray`) | `!overlay_active && !recording_hotkey` | *"Đang bận thao tác chụp hoặc ghi phím tắt."* |
| **Tab 2 (Chung):** `TglCloseToTray` (`Đóng cửa sổ thu xuống Tray`) | `!overlay_active && !recording_hotkey` | *"Đang bận thao tác chụp hoặc ghi phím tắt."* |
| **Tab 3 (Giao diện):** `SegFlowInstant` / `SegFlowFreeze` | `!overlay_active && !recording_hotkey` | *"Đang bận thao tác chụp hoặc ghi phím tắt."* |
| **Tab 3 (Giao diện):** `BtnDefaultMode` | `!overlay_active && !recording_hotkey` | *"Đang bận thao tác chụp hoặc ghi phím tắt."* |
| **Tab 3 (Giao diện):** `SegThemeMac` / `Gnome` / `Huawei` | `!overlay_active && !recording_hotkey` | *"Đang bận thao tác chụp hoặc ghi phím tắt."* |
| **Tab 3 (Giao diện):** `BtnResetBarPos` (`Đặt lại vị trí thanh nút`) | `!overlay_active && !recording_hotkey && has_custom_bar_pos` | *"Cả thanh chụp đầu và khung nút sau chụp đều đang ở sẵn vị trí mặc định."* |
| **Tab 4 (Sau khi chụp):** `TglSendWinNotification` (`Thông báo Windows sau khi chụp`) | `!overlay_active && !recording_hotkey` | *"Đang bận thao tác chụp hoặc ghi phím tắt."* |
| **Tab 4 (Sau khi chụp):** `TglAutoCopyClip` (`Tự chép vào Clipboard`) | `!overlay_active && !recording_hotkey` | *"Đang bận thao tác chụp hoặc ghi phím tắt."* |
| **Tab 4 (Sau khi chụp):** `TglAutoOpenSnip` (`Mở thẳng Snipping Tool sau chụp`) | `snipping_tool_available && !overlay_active && !recording_hotkey` | *"Không tìm thấy gói Windows 11 Snipping Tool trên máy tính."* |
| **Tab 4 (Sau khi chụp):** `TglAutoSaveFile` (`Tự động lưu ảnh ra thư mục`) | `!overlay_active && !recording_hotkey` | *"Đang bận thao tác chụp hoặc ghi phím tắt."* |
| **Tab 4 (Sau khi chụp):** `BtnPickSaveDir` | `!overlay_active && !recording_hotkey && !folder_dialog_open` | *"Hộp thoại chọn thư mục đang mở."* |
| **Tab 4 (Sau khi chụp):** `BtnOpenSaveDir` | `save_dir_exists && !recording_hotkey` | *"Thư mục lưu ảnh hiện chưa tồn tại trên ổ đĩa."* |
| **Footer:** `BtnSaveConfig` (`Lưu thay đổi`) | `!overlay_active && !recording_hotkey && save_dir_valid && is_dirty_vs_saved` | • `!is_dirty_vs_saved`: *"Cài đặt hiện tại đã được lưu và chưa có thay đổi nào."*<br>• `!save_dir_valid`: *"Đường dẫn thư mục lưu ảnh không hợp lệ."* |
| **Footer:** `BtnResetDefaults` (`Đặt lại mặc định`) | `!overlay_active && !recording_hotkey && !matches_factory_default` | *"Toàn bộ tùy chọn đang ở sẵn cấu hình mặc định."* |

### Cảnh B & C — Thanh Chụp Đỉnh Màn Hình (`TopCaptureBar`) & Khung Nút Hậu Kỳ 3 Theme (`PostCaptureBar`)
Giữ nguyên cơ chế cổng khóa `compute_top_bar_gates()` và `compute_overlay_ui_gates()` tại [`src/ui_gates.rs`](../src/ui_gates.rs) với tay nắm kéo `⋮⋮` nhớ vị trí và nhánh dự phòng tự nổi bật `ActCopyOnly` nếu thiếu Snipping Tool.
