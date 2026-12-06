# BẢN ĐỒ LUỒNG TRẠNG THÁI PHÂN CẤP & MA TRẬN KHÓA NÚT (`UI_FLOW_STATE_GRAPH.md`)
## Win PrintScreen Enhance `v0.10.1` — HSM Gatekeeper, `Ctrl + Click` Chụp Đa Cửa Sổ Tách Nền Trong Suốt & Tự Chữa Lành Đường Dẫn `Autostart` Khi Di Chuyển `.exe`

**Cập nhật lần cuối:** `2026-12-06`
**Kho mã nguồn & Phát hành công khai:** `https://github.com/pitroytech2/Win-PrintScreen-Enhance` (`v0.10.1`)
**Tệp thực thi trung tâm:** [`src/main.rs`](../src/main.rs) · [`src/ui_gates.rs`](../src/ui_gates.rs) · [`src/screen_recorder.rs`](../src/screen_recorder.rs) · [`src/hotkey_hook.rs`](../src/hotkey_hook.rs) · [`src/capture_overlay.rs`](../src/capture_overlay.rs) · [`src/hub_window.rs`](../src/hub_window.rs) · [`src/updater.rs`](../src/updater.rs) · [`src/win_integration.rs`](../src/win_integration.rs)

---

## 1. Sơ Đồ Máy Trạng Thái Phân Cấp (`HSM stateDiagram-v2`)

```mermaid
stateDiagram-v2
    [*] --> StartupDispatch: Khởi chạy WinPrintScreenEnhance.exe
    StartupDispatch --> RestoreGuardDaemon: Cờ --restore-guard <pid> (Chờ tiến trình mẹ thoát -> Xung 0->1 trả lại PrtScn cho explorer.exe)
    StartupDispatch --> ProtocolHandoffExit: Cờ --toast-open (Tắt xoay chuột + AllowSetForegroundWindow + Ủy quyền WM_COPYDATA sang Daemon bền vững để mở PNG/MP4 100% tin cậy)
    StartupDispatch --> PostUpdateCleanup: Cờ --post-update <old_pid> (Chờ PID cũ thoát -> xóa .exe.old -> mở thẳng Tab Giới thiệu)
    StartupDispatch --> SecondaryInstanceWake: Trùng Mutex Local\PitroySmartSnipSingleInstance_<Desktop> (Nếu khác đường dẫn .exe -> tự thay thế tiến trình cũ & cập nhật Run/Protocol sang đường dẫn mới; nếu cùng .exe -> bật WM_APP_SHOW_HUB)
    StartupDispatch --> TrayBackground: start_minimized_to_tray == true hoặc cờ --startup / --tray (Tắt xoay chuột < 0.3ms + đối chiếu & tự chữa khóa Run/StartupApproved)
    StartupDispatch --> HubVisible: Mở trực tiếp & start_minimized_to_tray == false (Đối chiếu & tự chữa khóa Run/StartupApproved)

    PostUpdateCleanup --> HubVisible: Mở Tab 6 Giới thiệu kèm thông báo Đã cập nhật thành công

    state RunningDaemon {
        TrayBackground: Chạy ngầm dưới System Tray (Menu: Chụp · Cài đặt · ✓ Khởi động cùng Win · ✓ Tạm dừng · Thoát)
        PausedStandby: Đang Tạm dừng (Gỡ WH_KEYBOARD_LL + UnregisterHotKey + Xung 0->1 trả toàn bộ PrtScn & Win+Shift+S cho Windows)
        HubVisible: Cửa sổ Cài đặt 6 Tab (Lưu kép tức thì Registry SchemaVersion=17 + config.json)
        HubRecordingHotkey: Đang ghi tổ hợp phím tắt riêng cho 1 trong 6 chế độ (Khóa chuyển Tab & điều khiển khác)
        HubModalDialogOpen: Đang mở hộp thoại hệ thống IFileOpenDialog / ChooseColorW (Khóa tái nhập)
        ManualUpdateBusy: Luồng wpe-manual-update (WinHTTP /releases/latest -> Tải luồng % -> Kiểm tra SHA-256 -> MoveFileExW)

        TrayBackground --> PausedStandby: Tick "Tạm dừng Win PrintScreen Enhance" ở Tray Menu (Trả phím gốc cho Win ngay)
        PausedStandby --> TrayBackground: Bỏ tick "Tạm dừng Win PrintScreen Enhance" ở Tray Menu (Khôi phục bắt phím theo cấu hình)
        HubVisible --> PausedStandby: Tick "Tạm dừng" từ Tray khi cửa sổ đang mở (Khóa nhóm Phím tắt kèm lý do rõ ràng)
        PausedStandby --> HubVisible: Bỏ tick "Tạm dừng" từ Tray

        TrayBackground --> HubVisible: Nhấp chuột trái vào Tray / Mở lại ứng dụng
        HubVisible --> TrayBackground: Bấm nút [X] tiêu đề (khi close_to_tray == true)
        HubVisible --> HubRecordingHotkey: Bấm ô phím tắt của 1 trong 6 chế độ chụp
        HubRecordingHotkey --> HubVisible: Nhấn tổ hợp hợp lệ / Delete xóa về Không dùng / Esc hủy
        HubVisible --> HubModalDialogOpen: Bấm "Chọn..." thư mục lưu hoặc "Màu khác..."
        HubModalDialogOpen --> HubVisible: Đóng hộp thoại hệ thống
        HubVisible --> ManualUpdateBusy: Bấm "Kiểm tra cập nhật" (Đáy Sidebar trái)
        ManualUpdateBusy --> HubVisible: Đang ở bản mới nhất hoặc báo lỗi mạng/SHA-256
    }

    ManualUpdateBusy --> [*]: Có bản mới hợp lệ -> MoveFileExW .exe.old / .exe.new -> gọi --post-update rồi thoát sạch
    HubVisible --> CleanExitRestore: Bấm nút "Thoát ứng dụng" (Footer góc dưới phải) hoặc bấm [X] (khi close_to_tray == false)
    TrayBackground --> CleanExitRestore: Chuột phải Tray -> "Thoát"
    PausedStandby --> CleanExitRestore: Bấm "Thoát ứng dụng" hoặc Tray -> "Thoát"
    CleanExitRestore --> [*]: Gỡ sạch Hook & Hotkey -> Hủy worker_hwnd -> Xung Registry 0 -> 1 ép explorer.exe nhận lại PrintScreen gốc

    RunningDaemon --> CaptureOverlay: Nhấn PrtScn / Win+Shift+S / 6 Phím tắt chế độ riêng / Menu Tray (khi !app_paused && !video_recording_active)

    state CaptureOverlay {
        DimmedHover: Màn xám khói chuẩn Win 11 + Thanh đỉnh [📷|🎥] + Bắt cửa sổ Smart Select (cho CẢ Chụp ảnh & Quay phim!)
        DraggingTopBar: Cầm tay nắm 6 chấm tròn di chuyển Thanh chụp đỉnh
        ModeDropdownOpen: Mở menu 5 chế độ chụp ảnh (Chụp thông minh · Chữ nhật · Cửa sổ · Toàn màn hình · Tự do)
        ColorEyedropper: Chế độ Hút mã màu #HEX
        PendingClickOrSweep: Đã nhấn chuột trái (< 4px chờ phân biệt Click 1 phát bắt cửa sổ, Ctrl+Click chọn đa cửa sổ hay Kéo quét vùng)
        SweepingBrightRegion: Kéo chuột >= 4px -> Quét tới đâu sáng 100% tới đó
        FrozenGlowAdjust: Đóng băng vùng chọn / Tổ hợp đa cửa sổ (Nhả Ctrl vẫn giữ nguyên các cửa sổ đã chọn, giữ Ctrl+Click để cộng/trừ cửa sổ · Enter hoặc bấm thanh hậu kỳ để chốt PNG tách nền trong suốt 100% ngoài các cửa sổ)
        DraggingPostBar: Cầm tay nắm 6 chấm tròn di chuyển Thanh hậu kỳ / Thanh chuẩn bị quay
        ResizingOrMovingRegion: Kéo 8 tay nắm góc/cạnh hoặc phím mũi tên (Shift 10px, Ctrl co giãn biên)
        ExecutingPhotoHandoff: PostMessageW(WM_CLOSE) + Luồng MTA bắn Hero Toast (4.6-11.7ms) + Ghi PNG nguyên tử CREATE_NEW
        StartingNativeRecorder: Đóng lớp phủ (< 0.2ms) -> Khởi chạy phiên ghi hình phần cứng MP4 H.264/AAC + WASAPI (screen_recorder.rs)

        DimmedHover --> DimmedHover: Gạt qua lại 0ms giữa [📷 Chụp ảnh] <-> [🎥 Quay phim] (giữ nguyên Smart Select bắt cửa sổ!)
        DimmedHover --> FrozenGlowAdjust: Bấm [⛶ Toàn màn hình] ở chế độ [🎥 Quay phim] -> Hiện ngay thanh chuẩn bị quay
        DimmedHover --> DraggingTopBar: Kéo tay nắm 6 chấm
        DraggingTopBar --> DimmedHover: Nhả chuột
        DimmedHover --> ModeDropdownOpen: Bấm nút chế độ chụp (khi ở 📷)
        ModeDropdownOpen --> DimmedHover: Chọn chế độ chụp
        ModeDropdownOpen --> ExecutingPhotoHandoff: Chọn Toàn màn hình (khi chỉ lưu Clipboard)
        DimmedHover --> ColorEyedropper: Bấm Hút màu
        ColorEyedropper --> DimmedHover: Chuột phải
        DimmedHover --> PendingClickOrSweep: Nhấn chuột trái (cả 📷 lẫn 🎥 đều hỗ trợ Smart Select!)
        PendingClickOrSweep --> SweepingBrightRegion: Di chuột >= 4px
        PendingClickOrSweep --> FrozenGlowAdjust: Nhả chuột < 4px khi giữ Ctrl (Thêm cửa sổ đầu tiên vào danh sách Đa cửa sổ, nhả Ctrl vẫn giữ chọn chờ xem lại / Enter)
        PendingClickOrSweep --> FrozenGlowAdjust: Nhả chuột < 4px bắt 1 cửa sổ (Ảnh bật chỉnh sửa HOẶC đang ở chế độ 🎥 Quay phim)
        PendingClickOrSweep --> ExecutingPhotoHandoff: Nhả chuột < 4px bắt 1 cửa sổ không giữ Ctrl (Ảnh khi chỉ lưu Clipboard -> Khử 4 góc đen 4x4 MSAA)
        SweepingBrightRegion --> FrozenGlowAdjust: Nhả chuột (Ảnh bật chỉnh sửa HOẶC đang ở chế độ 🎥 Quay phim)
        SweepingBrightRegion --> StartingNativeRecorder: Nhả chuột khi giữ phím Alt ở chế độ 🎥 (Quay tức thì không dừng chờ!)
        SweepingBrightRegion --> ExecutingPhotoHandoff: Nhả chuột ở chế độ 📷 (khi chỉ lưu Clipboard / OCR tức thì)
        FrozenGlowAdjust --> FrozenGlowAdjust: Giữ Ctrl + Click cộng thêm / bỏ chọn cửa sổ (Spotlight riêng từng cửa sổ + huy hiệu #1, #2...) / Phím T đổi Theme (📷) / Bật tắt [🔊] · [🎙️] / Đổi [🎥] <-> [📷] 0ms
        FrozenGlowAdjust --> DraggingPostBar: Kéo tay nắm 6 chấm
        FrozenGlowAdjust --> FrozenGlowAdjust: Nhả chuột
        FrozenGlowAdjust --> ResizingOrMovingRegion: Kéo 8 tay nắm biên (tự đồng bộ lại kích thước W×H chẵn cho H.264)
        ResizingOrMovingRegion --> FrozenGlowAdjust: Nhả chuột
        FrozenGlowAdjust --> DimmedHover: Ctrl + Click bỏ chọn hết cửa sổ cuối cùng / Bấm Chọn lại / Chuột phải
        FrozenGlowAdjust --> ExecutingPhotoHandoff: Bấm Snipping Tool / Sao chép / Lưu PNG / Enter (khi ở 📷)
        FrozenGlowAdjust --> StartingNativeRecorder: Bấm [● Bắt đầu] hoặc nhấn Enter (khi ở 🎥)
    }

    StartingNativeRecorder --> ActiveVideoRecording: Mở khung viền ngoài WDA_EXCLUDEFROMCAPTURE + Thanh điều khiển quay nổi

    state ActiveVideoRecording {
        RecordingLive: Đang ghi MP4 H.264/AAC 30 FPS + WASAPI Loopback/Mic + Tùy chọn vẽ con trỏ chuột ([● MM:SS] · [🔊] [🎙️] · [⏸] [⏹ Dừng] · [🗑])
        RecordingPaused: Tạm dừng ghi hình (Đóng băng đồng hồ PTS 0ms lệch A/V · Viền chuyển hổ phách)
        FinalizingMp4Handoff: IMFSinkWriter::Finalize() -> Lưu MP4 vào Videos\Screen Recordings + Chép CF_HDROP Clipboard + Hero Toast ("Cắt & Sửa Video") + Mở trình Trim Video gốc Windows 11 (Microsoft.Windows.Photos)
        DiscardingRecording: Hủy phiên quay & xóa sạch tệp tạm .mp4

        RecordingLive --> RecordingPaused: Bấm [⏸ Tạm dừng] trên thanh điều khiển nổi
        RecordingPaused --> RecordingLive: Bấm [▶ Tiếp tục] trên thanh điều khiển nổi
        RecordingLive --> RecordingLive: Bật/tắt nóng [🔊 Tiếng máy] hoặc [🎙️ Mic] ngay trong lúc đang quay
        RecordingPaused --> RecordingPaused: Bật/tắt nóng [🔊 Tiếng máy] hoặc [🎙️ Mic]
        RecordingLive --> FinalizingMp4Handoff: Bấm [⏹ Dừng] / Menu Tray "Dừng quay" / Phím tắt Quay màn hình
        RecordingPaused --> FinalizingMp4Handoff: Bấm [⏹ Dừng] / Menu Tray "Dừng quay"
        RecordingLive --> DiscardingRecording: Bấm [🗑 Hủy quay]
        RecordingPaused --> DiscardingRecording: Bấm [🗑 Hủy quay]
    }

    ColorEyedropper --> TrayBackground: Nhấp hút màu -> Chép #HEX + Bắn Toast
    ExecutingPhotoHandoff --> TrayBackground: Đóng bất đồng bộ WM_CLOSE -> Giữ nguyên trạng thái gọn dưới Tray
    FinalizingMp4Handoff --> TrayBackground: Bàn giao MP4 sang trình hậu kỳ Trim / Clipchamp gốc của Windows 11 + Hero Toast
    DiscardingRecording --> TrayBackground: Xóa tệp tạm sạch sẽ -> Về Tray
    CaptureOverlay --> TrayBackground: Nhấn Esc / Bấm Đóng (✕)
```

---

## 2. Ma Trận Khóa / Mở Điều Khiển Tập Trung (`src/ui_gates.rs`)

Toàn bộ trạng thái `enabled`, `highlight_recommended` và `tooltip` (cả lý do khóa `disabledReason` khi đóng cổng lẫn gợi ý thao tác khi mở cổng) của **Cửa sổ Cài Đặt (`HubUiGates`)**, **Thanh Chụp Đỉnh (`TopBarUiGates`)**, **Thanh Hậu Kỳ (`OverlayUiGates`)** và **Menu Khay Hệ Thống (`System Tray`)** được tính toán thuần hàm tại một nguồn chân lý duy nhất [`src/ui_gates.rs`](../src/ui_gates.rs) (chống triệt để `Trap A34`):

### 2.1. Cửa Sổ Cài Đặt 6 Tab (`compute_hub_ui_gates`) & Menu Tray

| Phân nhóm / Điều khiển | Điều kiện **MỞ (`enabled = true`)** & Gợi ý thao tác | Điều kiện **KHÓA (`enabled = false`)** & Giải thích tự động (`disabledReason`) |
|---|---|---|
| **Sidebar (`6 Tab`):** `Hotkeys` · `WhenCapturing` · `AfterCapture` · `Appearance` · `General` · `About` | `recording_slot.is_none() && !folder_dialog_open` | Khóa chuyển Tab khi đang ghi tổ hợp phím mới (*"Nhấn Esc hủy ghi phím tắt trước khi chuyển mục"*) hoặc đang mở hộp thoại hệ thống. |
| **Sidebar (Đáy trái):** `BtnCheckUpdate` (`Kiểm tra cập nhật`) | `!update_busy && busy_reason.is_none()` — Gợi ý kiểm tra và tự cập nhật từ GitHub Releases | Tự khóa ngay khi luồng `WinHTTP` đang kiểm tra / tải `%` hoặc đang bận chụp/ghi phím. |
| **Tab 1 (`Phím tắt`):** `TglInterceptPrtScn` · `TglInterceptWinShiftS` · `BtnRecordSlot[0..5]` · `TglCtrlClickMultiWin` (*Giữ Ctrl + Click chọn nhiều cửa sổ*, mặc định **Bật**) | `!app_paused && !overlay_active && !handoff_busy && !folder_dialog_open` (và các dòng khác khóa khi 1 dòng đang ghi phím) | Khi `app_paused == true`: khóa toàn cụm phím tắt kèm giải thích *"Đang tạm dừng — Bỏ chọn 'Tạm dừng' ở khay hệ thống để chỉnh phím tắt"*. `TglCtrlClickMultiWin` hiển thị rõ cho người dùng biết tính năng chụp đa cửa sổ (chỉ kích hoạt ở **Chụp thông minh** & **Chụp cửa sổ** ảnh tĩnh). |
| **Tab 2 (`Khi chụp / quay`):** `ComboDefaultSnipMode` (*Chế độ chụp ảnh mặc định*) · `SegCornerTransparent/White` & `SegShadowRemove/Keep` (*Khi chụp cửa sổ PNG*) · `TglFlowCopyOnly` / `TglFlowCopyAndAdjust` (*Sau khi chọn vùng chụp ảnh*) · `TglRecordSysAudio`, `TglRecordMicAudio` & `TglRecordShowCursor` (*Khi quay màn hình — mặc định hiện con trỏ chuột*) | `busy_reason.is_none()` | Tách rõ nhóm chụp ảnh PNG và nhóm quay màn hình MP4 (thu âm loa máy, thu Mic, bật/tắt vẽ con trỏ chuột trực tiếp vào khung hình video); khóa đồng bộ khi đang mở lớp phủ hoặc đang quay. |
| **Tab 3 (`Sau khi chụp / quay`):** Chung (`TglSendWinNotification` · `ComboSaveNameFormat`) + Riêng Chụp ảnh (`TglAutoOpenSnip` · `TglAutoSaveFile` · `BtnPickSaveDir` / `BtnOpenSaveDir` mặc định `Pictures\Screenshots`) + Riêng Quay phim (`TglAutoOpenVideoTrim` mặc định **Bật** · `TglAutoSaveVideoFile` mặc định **Bật** · `BtnPickVideoSaveDir` / `BtnOpenVideoSaveDir` mặc định `Videos\Screen Recordings`) | `busy_reason.is_none()` (`TglAutoOpenSnip` cần `snipping_tool_available`; `BtnOpenSaveDir` & `BtnOpenVideoSaveDir` kiểm tra độc lập `is_valid_save_dir_path`) | **Tách độc lập 100% hậu kỳ và thư mục lưu Ảnh / Video theo đúng chuẩn Windows 11:** Ảnh `.png` lưu vào `Pictures\Screenshots`, còn Video `.mp4` lưu vào `Videos\Screen Recordings` (tôn trọng KnownFolder dời ổ đĩa/OneDrive) và tự mở ngay trình `Trim` Video mà không phụ thuộc cài đặt của chụp ảnh. |
| **Tab 4 (`Giao diện`):** `ComboThemeMode` · `ComboTopBarStyle` · `SwatchSmartColor[0..5]` + `BtnPickCustomSmartColor` (*Màu viền chụp ảnh*, mặc định `#0078D4`) · `SwatchVideoColor[0..5]` + `BtnPickCustomVideoColor` (*Màu viền quay phim*, mặc định `#F43F5E`) · `SegSmartBorderSolid/Dashed` · `TglSmartBorderGlow` · `SegTheme(4)` · `SegPosResetEach/RememberLast` | `busy_reason.is_none()` | Cả Chụp ảnh & Quay phim dùng chung `Nét liền/Nét đứt` và `Glow`, chỉ tách riêng màu viền; hộp thoại `ChooseColorW` đặt `folder_dialog_open = true` trong suốt lúc mở để khóa tái nhập an toàn. |
| **Tab 4 (`Giao diện`):** `SliderSmartGlowSize` (`0% .. 100%`, mặc định `40%`) | `busy_reason.is_none() && draft_config.smart_border_glow` | Tự khóa mờ thanh trượt khi công tắc Glow đang tắt kèm giải thích *"Hãy bật Hiệu ứng phát sáng viền (Glow) để chỉnh độ dày"*. |
| **Tab 5 (`Chung`):** `ComboLanguage` · `TglStartWithWindows` · `TglStartMinimized` · `TglCloseToTray` · `BtnOpenConfigJson` · `BtnOpenConfigRegistry` | `busy_reason.is_none()` (`BtnOpenConfig*` mở khi `recording_slot.is_none() && !folder_dialog_open`) | `TglStartWithWindows` kiểm tra đồng thời `HKCU\...\Run\WinPrintScreenEnhance`, tính tồn tại của tệp `.exe` đích và trạng thái `StartupApproved\Run` (Task Manager); khi người dùng dời tệp `.exe` từ đường dẫn A sang đường dẫn B và mở lại, phần mềm tự động cập nhật khóa `Run` & `Protocol` sang đường dẫn B (hoặc tự tắt nếu bị vô hiệu hóa từ Task Manager). |
| **Tab 6 (`Giới thiệu`):** `BtnOpenGitHubRepo` · `BtnOpenGitHubReleases` · `BtnOpenGitHubIssues` (`InlineHyperlink`) | `recording_slot.is_none() && !folder_dialog_open` | Hiển thị dạng liên kết siêu văn bản gọn gàng, mở trực tiếp trình duyệt mặc định. |
| **Footer (Dưới phải):** `BtnResetDefaults` (`Khôi phục mặc định`) | `busy_reason.is_none() && draft_config != factory_default()` | Tự khóa mờ (Dirty-Check) khi toàn bộ cấu hình đã khớp sẵn mặc định xuất xưởng (*"Đang ở cấu hình mặc định"*). |
| **Footer (Ngoài cùng dưới phải):** `BtnQuitApp` (`Thoát ứng dụng`) | `!overlay_active && !video_recording_active && !handoff_busy && !folder_dialog_open && !update_busy` — Gợi ý *"Thoát hẳn ứng dụng và trả lại phím chụp gốc cho Windows"* | Khóa khi đang quay video (*"Đang quay màn hình — Hãy nhấn Dừng quay trước khi thoát"*), đang mở lớp phủ chụp, hộp thoại hệ thống hoặc đang cập nhật. |
| **Menu Khay Hệ Thống (`System Tray`):** `Chụp màn hình` (hoặc `⏹ Dừng quay màn hình` khi đang quay!) · `Cài đặt` · `✓ Khởi động cùng Windows` · `✓ Tạm dừng Win PrintScreen Enhance` · `Thoát` | Khi `video_recording_active == true`, dòng đầu tự biến thành **`⏹ Dừng quay màn hình`** để chốt lưu video tức thì; `Tạm dừng` tự khóa mờ khi đang dở phiên quay | Khi đang `Tạm dừng`, mục `Chụp màn hình` chuyển xám `MF_GRAYED` và dấu `✓` hiện rõ trên dòng `Tạm dừng Win PrintScreen Enhance`. |

### 2.2. Lớp Phủ Chụp, Chọn Vùng Quay `Smart Select` & Thanh Điều Khiển Quay Nổi (`compute_top_bar_gates`, `compute_overlay_ui_gates`, `compute_recorder_hud_gates`)

| Điều khiển trên Lớp phủ / Thanh quay | Điều kiện **MỞ (`enabled = true`)** | Điều kiện **KHÓA (`enabled = false`)** & Hành vi dẫn hướng |
|---|---|---|
| **Thanh đỉnh:** `SegSnip [📷]` ↔ `SegRecord [🎥]` | `!handoff_busy` | Gạt qua lại `0ms` giữa `[📷 Chụp ảnh]` và `[🎥 Quay phim]`; cả hai đều bật đầy đủ `Smart Select` bắt cửa sổ và kéo chọn vùng! |
| **Thanh đỉnh (khi ở `🎥`):** `VideoFullScreen [⛶]` (`Quay toàn màn hình`) | `!handoff_busy` | Bấm 1 lần chọn trọn vẹn màn hình hiện tại và mở ngay thanh chuẩn bị quay. |
| **Thanh chuẩn bị quay (`VideoPreRecordBar`):** `StartVideoRecord [● Bắt đầu]` · `ToggleSysAudio [🔊]` · `ToggleMicAudio [🎙️]` · `SwitchToPhoto [📷]` · `Reselect [🎥]` · `Cancel [✕]` | `has_valid_selection && !handoff_busy` (`StartVideoRecord` mang `highlight_recommended = true`) | Giải thích rõ trạng thái bật/tắt của `Âm thanh hệ thống` và `Microphone`; cho phép đổi vùng chọn hiện tại sang Chụp ảnh `[📷]` trong `0ms`. |
| **Thanh hậu kỳ ảnh (`4 phong cách`):** `OpenSnipOcr` · `CopyOnly` · `SavePng` · `Reselect` · `Cancel` | `has_valid_selection && !handoff_busy` (`OpenSnipOcr` cần `snipping_tool_available`) | **Compat-Gate dẫn hướng thông minh:** Khi thiếu `SnippingTool`, tự khóa `OpenSnipOcr` và làm nổi bật nút `Sao chép` (`CopyOnly`). |
| **Thanh điều khiển đang quay nổi (`RecorderHudUiGates`):** `ToggleSysAudio [🔊]` · `ToggleMicAudio [🎙️]` · `TogglePause [⏸/▶]` · `StopAndFinish [⏹ Dừng]` · `Discard [🗑 Hủy]` | `!finalizing_busy` (`StopAndFinish` mang `highlight_recommended = true`, khóa nếu thời lượng `< 0.2s` hoặc đang kết xuất tệp) | Khi bấm `⏹ Dừng`: chuyển sang `finalizing_busy = true`, khóa toàn bộ nút trên thanh nổi kèm giải thích *"Đang đóng gói video MP4..."* chống bấm đúp, sau đó lưu tệp + chép Clipboard + bắn Toast + mở thẳng trình cắt `Trim / GIF` của Snipping Tool! |
