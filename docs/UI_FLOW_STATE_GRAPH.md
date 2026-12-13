# BẢN ĐỒ LUỒNG TRẠNG THÁI PHÂN CẤP & MA TRẬN KHÓA NÚT (`UI_FLOW_STATE_GRAPH.md`)
## Win PrintScreen Enhance `v0.11.0` — HSM Gatekeeper 5 Tab Cuộn Mượt, Nút Đổi Sáng/Tối Cạnh Cập Nhật, Chụp Kèm Chuột & Ghi Chú Nhanh (`Khoanh Vùng` + `Thinking Box`)

**Cập nhật lần cuối:** `2026-12-13`
**Kho mã nguồn & Phát hành:** `https://github.com/pitroytech2/Win-PrintScreen-Enhance` (`v0.11.0` Local Staged)
**Tệp thực thi trung tâm:** [`src/main.rs`](../src/main.rs) · [`src/ui_gates.rs`](../src/ui_gates.rs) · [`src/screen_recorder.rs`](../src/screen_recorder.rs) · [`src/hotkey_hook.rs`](../src/hotkey_hook.rs) · [`src/capture_overlay.rs`](../src/capture_overlay.rs) · [`src/hub_window.rs`](../src/hub_window.rs) · [`src/updater.rs`](../src/updater.rs) · [`src/win_integration.rs`](../src/win_integration.rs)

---

## 1. Sơ Đồ Máy Trạng Thái Phân Cấp (`HSM stateDiagram-v2`)

```mermaid
stateDiagram-v2
    [*] --> StartupDispatch: Khởi chạy WinPrintScreenEnhance.exe (1 tiến trình duy nhất + Tự chữa PrintScreenKeyForSnippingEnabled = 1 nếu từng bị kẹt)
    StartupDispatch --> ProtocolHandoffExit: Cờ --toast-open (Tắt xoay chuột + AllowSetForegroundWindow + Ủy quyền WM_COPYDATA sang Daemon bền vững để mở PNG/MP4 100% tin cậy)
    StartupDispatch --> PostUpdateCleanup: Cờ --post-update <old_pid> (Chờ PID cũ thoát -> xóa .exe.old -> mở thẳng Tab Giới thiệu)
    StartupDispatch --> SecondaryInstanceWake: Trùng Mutex Local\PitroySmartSnipSingleInstance_<Desktop> (Nếu khác đường dẫn .exe -> tự thay thế tiến trình cũ & cập nhật Run/Protocol sang đường dẫn mới; nếu cùng .exe -> bật WM_APP_SHOW_HUB)
    StartupDispatch --> TrayBackground: start_minimized_to_tray == true hoặc cờ --startup / --tray (Tắt xoay chuột < 0.3ms + đối chiếu & tự chữa khóa Run/StartupApproved)
    StartupDispatch --> HubVisible: Mở trực tiếp & start_minimized_to_tray == false (Đối chiếu & tự chữa khóa Run/StartupApproved)

    PostUpdateCleanup --> HubVisible: Mở Tab 5 Giới thiệu kèm thông báo Đã cập nhật thành công

    state RunningDaemon {
        TrayBackground: Chạy ngầm dưới System Tray (Menu: Chụp · Cài đặt · ✓ Khởi động cùng Win · ✓ Tạm dừng · Thoát)
        PausedStandby: Đang Tạm dừng (Gỡ WH_KEYBOARD_LL + UnregisterHotKey các phím riêng -> Trả ngay 0ms PrtScn & Win+Shift+S cho explorer.exe vốn luôn giữ nguyên đăng ký gốc)
        HubVisible: Cửa sổ Cài đặt 5 Tab cuộn dọc mượt (Lưu kép tức thì Registry SchemaVersion=18 + config.json · Đáy Sidebar: [Kiểm tra cập nhật] + [Đổi Sáng/Tối])
        HubRecordingHotkey: Đang ghi tổ hợp phím tắt riêng cho 1 trong 6 chế độ (Khóa chuyển Tab & điều khiển khác)
        HubModalDialogOpen: Đang mở hộp thoại hệ thống IFileOpenDialog / ChooseColorW (Khóa tái nhập)
        ManualUpdateBusy: Luồng wpe-manual-update (WinHTTP /releases/latest -> Tải luồng % -> Kiểm tra SHA-256 -> MoveFileExW)

        TrayBackground --> PausedStandby: Tick "Tạm dừng Win PrintScreen Enhance" ở Tray Menu (Trả phím gốc cho Win ngay)
        PausedStandby --> TrayBackground: Bỏ tick "Tạm dừng Win PrintScreen Enhance" ở Tray Menu (Khôi phục bắt phím theo cấu hình)
        HubVisible --> PausedStandby: Tick "Tạm dừng" từ Tray khi cửa sổ đang mở (Khóa nhóm Phím tắt kèm lý do rõ ràng)
        PausedStandby --> HubVisible: Bỏ tick "Tạm dừng" từ Tray

        TrayBackground --> HubVisible: Nhấp chuột trái vào Tray / Mở lại ứng dụng
        HubVisible --> HubVisible: Bấm nút [◐/☀/🌙] cạnh Kiểm tra cập nhật (Xoay vòng Theo Windows -> Sáng -> Tối 0ms) / Cuộn chuột khung phải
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
    CleanExitRestore --> [*]: Gỡ sạch WH_KEYBOARD_LL & Hotkey riêng -> Hủy worker_hwnd -> PrintScreen gốc của explorer.exe hoạt động tức thì (Zero-Eviction, kể cả khi bị End Task / Kill)

    RunningDaemon --> CaptureOverlay: Nhấn PrtScn / Win+Shift+S / 6 Phím tắt chế độ riêng / Menu Tray (Chụp kèm con trỏ chuột nếu bật capture_show_cursor)

    state CaptureOverlay {
        DimmedHover: Màn xám khói chuẩn Win 11 + Thanh đỉnh [📷|🎥] + Bắt cửa sổ Smart Select (cho CẢ Chụp ảnh & Quay phim!)
        DraggingTopBar: Cầm tay nắm 6 chấm tròn di chuyển Thanh chụp đỉnh
        ModeDropdownOpen: Mở menu 5 chế độ chụp ảnh (Chụp thông minh · Chữ nhật · Cửa sổ · Toàn màn hình · Tự do)
        ColorEyedropper: Chế độ Hút mã màu #HEX
        PendingClickOrSweep: Đã nhấn chuột trái (< 4px chờ phân biệt Click 1 phát bắt cửa sổ, Ctrl+Click chọn đa cửa sổ hay Kéo quét vùng)
        SweepingBrightRegion: Kéo chuột >= 4px -> Quét tới đâu sáng 100% tới đó

        state FrozenGlowAdjust {
            [*] --> AnnotateHighlightShape: Mặc định bật sẵn [Khoanh khung] ngay sau khi chụp (ruột vùng chụp cố định, chỉ kéo 4 góc/cạnh để đổi cỡ)
            AnnotateHighlightShape --> AnnotateHighlightFreehand: Nhấn nút [Khoanh] lần nữa (Phím R) hoặc chọn [Khoanh tự do] trên thanh phụ
            AnnotateHighlightFreehand --> AnnotateHighlightShape: Nhấn nút [Khoanh] lần nữa (Phím R) hoặc chọn [Khung vuông / tròn] trên thanh phụ
            AnnotateHighlightShape --> DrawingHighlightShape: Nhấn kéo chuột vẽ ngay khung chữ nhật bo góc / elip
            DrawingHighlightShape --> AnnotateHighlightShape: Nhả chuột -> Lưu lịch sử Undo + Đồng bộ Clipboard/PNG
            AnnotateHighlightFreehand --> DrawingFreehandStroke: Nhấn kéo chuột khoanh nét vẽ tay tự do làm mượt
            DrawingFreehandStroke --> AnnotateHighlightFreehand: Nhả chuột -> Làm mượt đường cong + Lưu lịch sử Undo + Đồng bộ Clipboard/PNG
            AnnotateHighlightShape --> AnnotateThinkingTool: Bấm [Ghi chú Thinking Box] (Phím B) khi cần chèn chữ
            AnnotateHighlightFreehand --> AnnotateThinkingTool: Bấm [Ghi chú Thinking Box] (Phím B) khi cần chèn chữ
            AnnotateThinkingTool --> AnnotateHighlightShape: Bấm [Khoanh] (Phím R)
            AnnotateThinkingTool --> DrawingThinkingFromTip: Nhấn giữ tại điểm muốn trỏ (đầu nhọn cố định) rồi kéo chuột lên trên / xuống dưới để đặt đám mây theo hướng kéo
            DrawingThinkingFromTip --> EditingThinkingText: Nhả chuột -> Mở ô nhập tiếng Việt IME (UniKey Telex/VNI) ngay trong đám mây
            EditingThinkingText --> EditingThinkingText: Ctrl+A bôi chọn toàn bộ chữ / Shift+Mũi tên chọn vùng chữ / Gõ đè hoặc Backspace xóa vùng chọn
            EditingThinkingText --> AnnotateThinkingTool: Nhấn Enter (hoặc Esc / Click vào viền hoặc ra ngoài) chốt chữ + Lưu lịch sử Undo
            AnnotateHighlightShape --> SelectedAnnotationReady: Click vào viền Ô khoanh / Viền Thinking Box (Hiện khung chọn + nút [×] + nút [🗑] trên thanh phụ)
            AnnotateHighlightFreehand --> SelectedAnnotationReady: Click vào nét khoanh / Viền Thinking Box
            AnnotateThinkingTool --> SelectedAnnotationReady: Click vào viền hoặc đuôi Thinking Box (Thoát gõ chữ -> Chọn cả hộp để Xóa / Kéo)
            SelectedAnnotationReady --> EditingThinkingText: Double-click hoặc Click vào lòng chữ Thinking Box
            SelectedAnnotationReady --> AnnotateHighlightShape: Nhấn Delete / Backspace / Bấm nút [×] góc hộp / Bấm [🗑] thanh phụ -> Xóa ghi chú (hỗ trợ Ctrl+Z hoàn tác)
            AnnotateHighlightShape --> AnnotationContextMenu: Chuột phải vào viền/thân Thinking Box hoặc Ô khoanh -> Menu [Sửa chữ · Xóa ghi chú này · Xóa tất cả ghi chú]
            AnnotateHighlightFreehand --> AnnotationContextMenu: Chuột phải vào nét khoanh / Thinking Box -> Menu chuột phải
            AnnotateThinkingTool --> AnnotationContextMenu: Chuột phải vào viền/thân Thinking Box -> Menu chuột phải
            AnnotationContextMenu --> AnnotateHighlightShape: Chọn Xóa ghi chú / Xóa tất cả / Đóng menu
            AnnotationContextMenu --> EditingThinkingText: Chọn Sửa nội dung chữ (với Thinking Box)
            AnnotateHighlightShape --> DraggingAnnotationOrTail: Kéo dịch chuyển ghi chú đã vẽ (Bộ đệm Sprite Cache 0ms không vẽ lại các đối tượng tĩnh)
            AnnotateHighlightFreehand --> DraggingAnnotationOrTail: Kéo dịch chuyển ghi chú đã vẽ
            AnnotateThinkingTool --> DraggingAnnotationOrTail: Kéo thân đám mây hoặc kéo đầu mũi trỏ
            DraggingAnnotationOrTail --> SelectedAnnotationReady: Nhả chuột -> Lưu lịch sử Undo + Đồng bộ Clipboard trễ mượt 200ms
        }

        DraggingPostBar: Cầm tay nắm 6 chấm tròn di chuyển Thanh hậu kỳ / Thanh chuẩn bị quay
        ResizingRegion: Kéo tay nắm 4 góc / cạnh để đổi kích thước vùng chụp (phần ruột vùng chụp được giữ cố định)
        ExecutingPhotoHandoff: Kết xuất hợp nhất Vùng chụp + Ghi chú (Khoanh vùng & Thinking Box) -> Luồng MTA bắn Hero Toast + Ghi PNG nguyên tử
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
        PendingClickOrSweep --> FrozenGlowAdjust: Nhả chuột < 4px khi giữ Ctrl (Thêm cửa sổ vào danh sách Đa cửa sổ)
        PendingClickOrSweep --> FrozenGlowAdjust: Nhả chuột < 4px bắt 1 cửa sổ (Ảnh bật chỉnh sửa HOẶC đang ở chế độ 🎥 Quay phim)
        PendingClickOrSweep --> ExecutingPhotoHandoff: Nhả chuột < 4px bắt 1 cửa sổ không giữ Ctrl (Ảnh khi chỉ lưu Clipboard)
        SweepingBrightRegion --> FrozenGlowAdjust: Nhả chuột (Ảnh bật chỉnh sửa HOẶC đang ở chế độ 🎥 Quay phim)
        SweepingBrightRegion --> StartingNativeRecorder: Nhả chuột khi giữ phím Alt ở chế độ 🎥
        SweepingBrightRegion --> ExecutingPhotoHandoff: Nhả chuột ở chế độ 📷 (khi chỉ lưu Clipboard / OCR tức thì)
        FrozenGlowAdjust --> FrozenGlowAdjust: Ctrl+Z [↶ Lùi] · Ctrl+Shift+Z [↷ Tiến] · Delete xóa ghi chú đang chọn · Phím T đổi Theme (📷)
        FrozenGlowAdjust --> DraggingPostBar: Kéo tay nắm 6 chấm
        DraggingPostBar --> FrozenGlowAdjust: Nhả chuột
        FrozenGlowAdjust --> ResizingRegion: Kéo tay nắm 4 góc / cạnh vùng chụp
        ResizingRegion --> FrozenGlowAdjust: Nhả chuột
        FrozenGlowAdjust --> DimmedHover: Bấm Chọn lại / Chuột phải (khi không đang nhập chữ Thinking Box)
        FrozenGlowAdjust --> ExecutingPhotoHandoff: Bấm Snipping Tool / Sao chép / Lưu PNG / Enter (khi ở 📷 và không đang gõ chữ trong Thinking Box)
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
    CaptureOverlay --> TrayBackground: Nhấn Esc (khi không đang gõ chữ Thinking Box) / Bấm Đóng (✕)
```

---

## 2. Ma Trận Khóa / Mở Điều Khiển Tập Trung (`src/ui_gates.rs`)

Toàn bộ trạng thái `enabled`, `highlight_recommended` và `tooltip` (cả lý do khóa `disabledReason` khi đóng cổng lẫn gợi ý thao tác khi mở cổng) của **Cửa sổ Cài Đặt 5 Tab (`HubUiGates`)**, **Thanh Chụp Đỉnh (`TopBarUiGates`)**, **Thanh Hậu Kỳ & Ghi Chú (`OverlayUiGates`)** và **Menu Khay Hệ Thống (`System Tray`)** được tính toán thuần hàm tại một nguồn chân lý duy nhất [`src/ui_gates.rs`](../src/ui_gates.rs) (chống triệt để `Trap A34`):

### 2.1. Cửa Sổ Cài Đặt 5 Tab Cuộn Dọc (`compute_hub_ui_gates`) & Menu Tray

| Phân nhóm / Điều khiển | Điều kiện **MỞ (`enabled = true`)** & Gợi ý thao tác | Điều kiện **KHÓA (`enabled = false`)** & Giải thích tự động (`disabledReason`) |
|---|---|---|
| **Sidebar (`5 Tab`):** `Hotkeys` · `WhenCapturing` · `AfterCapture` · `General` · `About` | `recording_slot.is_none() && !folder_dialog_open` | Đã gộp toàn bộ Tab *Giao diện* vào đúng ngữ cảnh `Khi chụp / quay` và `Sau khi chụp / quay`. Khóa chuyển Tab khi đang ghi tổ hợp phím mới (*"Nhấn Esc hủy ghi phím tắt trước khi chuyển mục"*) hoặc đang mở hộp thoại hệ thống. |
| **Sidebar (Đáy trái — Cụm đôi gọn):** `BtnCheckUpdate` (`Kiểm tra cập nhật` thu gọn) + `BtnCycleThemeMode` (`[◐/☀/🌙]`) | `BtnCheckUpdate`: `!update_busy && busy_reason.is_none()`; `BtnCycleThemeMode`: `busy_reason.is_none()` — Gợi ý *"Chế độ màu: ... (Nhấp để đổi Sáng / Tối / Theo Windows)"* | Nút `Kiểm tra cập nhật` thu gọn bề ngang để đặt nút chuyển nhanh Sáng / Tối / Theo Windows ngay bên phải; tự khóa kèm giải thích khi đang tải cập nhật hoặc đang bận chụp/ghi phím. |
| **Tab 1 (`Phím tắt`):** `TglInterceptPrtScn` · `TglInterceptWinShiftS` · `BtnRecordSlot[0..5]` · `TglCtrlClickMultiWin` (*Giữ Ctrl + Click chọn nhiều cửa sổ*, mặc định **Bật**) | `!app_paused && !overlay_active && !handoff_busy && !folder_dialog_open` (và các dòng khác khóa khi 1 dòng đang ghi phím) | Khi `app_paused == true`: khóa toàn cụm phím tắt kèm giải thích *"Đang tạm dừng — Bỏ chọn 'Tạm dừng' ở khay hệ thống để chỉnh phím tắt"*. |
| **Tab 2 (`Khi chụp / quay` — Hỗ trợ cuộn dọc mượt):** `ComboDefaultSnipMode` · **`TglCaptureShowCursor` (*Hiển thị con trỏ chuột khi chụp ảnh*, mặc định Tắt)** · `SegCornerTransparent/White` & `SegShadowRemove/Keep` · `TglFlowCopyOnly` / `TglFlowCopyAndAdjust` · `TglRecordSysAudio`, `TglRecordMicAudio` & `TglRecordShowCursor` · **Thẻ Giao diện khi chọn vùng chụp & quay** (`ComboTopBarStyle`, `SwatchSmartColor[6]` + `BtnPickCustomSmartColor`, `SwatchVideoColor[6]` + `BtnPickCustomVideoColor`, `SegSmartBorderSolid/Dashed`, `TglSmartBorderGlow`, `SliderSmartGlowSize`) | `busy_reason.is_none()` (`SliderSmartGlowSize` yêu cầu thêm `draft_config.smart_border_glow == true`) | Gom trọn vẹn cả hành vi lẫn giao diện khung viền lúc đang chụp/quay về cùng 1 tab hợp lý; thanh trượt `SliderSmartGlowSize` tự khóa mờ khi công tắc `Glow` tắt kèm giải thích *"Hãy bật Hiệu ứng phát sáng viền (Glow) để chỉnh độ dày"*. |
| **Tab 3 (`Sau khi chụp / quay` — Hỗ trợ cuộn dọc mượt):** Chung (`TglSendWinNotification` · `ComboSaveNameFormat`) + Riêng Chụp ảnh (`TglAutoOpenSnip` · `TglAutoSaveFile` · `BtnPickSaveDir` / `BtnOpenSaveDir`) + Riêng Quay phim (`TglAutoOpenVideoTrim` · `TglAutoSaveVideoFile` · `BtnPickVideoSaveDir` / `BtnOpenVideoSaveDir`) + **Thẻ Giao diện khung chọn sau khi chụp** (`SegTheme(4)` `[Windows 11 | macOS | Linux | Huawei]` + `SegPosResetEach/RememberLast`) | `busy_reason.is_none()` (`TglAutoOpenSnip` cần `snipping_tool_available`; `BtnOpenSaveDir` & `BtnOpenVideoSaveDir` kiểm tra độc lập `is_valid_save_dir_path`) | Gom trọn vẹn hành vi hậu kỳ, thư mục lưu tách biệt Ảnh/Video và giao diện thanh công cụ hiện ra sau khi chụp về cùng 1 tab. |
| **Tab 4 (`Chung`):** `ComboLanguage` · `TglStartWithWindows` · `TglStartMinimized` · `TglCloseToTray` · `BtnOpenConfigJson` · `BtnOpenConfigRegistry` | `busy_reason.is_none()` | Tự đối chiếu và chữa lành khóa `HKCU\...\Run\WinPrintScreenEnhance` khi di chuyển tệp `.exe` Portable. |
| **Tab 5 (`Giới thiệu`):** `BtnOpenGitHubRepo` · `BtnOpenGitHubReleases` · `BtnOpenGitHubIssues` (`InlineHyperlink`) | `recording_slot.is_none() && !folder_dialog_open` | Hiển thị dạng liên kết siêu văn bản gọn gàng, mở trực tiếp trình duyệt mặc định. |
| **Footer (Dưới phải):** `BtnResetDefaults` (`Khôi phục mặc định`) · `BtnQuitApp` (`Thoát ứng dụng`) | `BtnResetDefaults`: `busy_reason.is_none() && draft_config != factory_default()`; `BtnQuitApp`: `!overlay_active && !video_recording_active && !handoff_busy && !folder_dialog_open && !update_busy` | `BtnResetDefaults` tự khóa mờ (Dirty-Check) khi toàn bộ cấu hình đã khớp mặc định (*"Đang ở cấu hình mặc định"*). |

### 2.2. Lớp Phủ Chụp, Công Cụ Ghi Chú (`Khoanh Vùng` + `Thinking Box`) & Thanh Quay Nổi (`compute_top_bar_gates`, `compute_overlay_ui_gates`, `compute_recorder_hud_gates`)

| Điều khiển trên Lớp phủ / Thanh hậu kỳ | Điều kiện **MỞ (`enabled = true`)** | Điều kiện **KHÓA (`enabled = false`)** & Hành vi dẫn hướng |
|---|---|---|
| **Thanh đỉnh:** `SegSnip [📷]` ↔ `SegRecord [🎥]` · `VideoFullScreen [⛶]` · `ModeDropdown` · `ToggleAdjust` · `ColorPicker` · `TextExtractor` · `Close` | `!handoff_busy` | Gạt qua lại `0ms` giữa `[📷 Chụp ảnh]` và `[🎥 Quay phim]`; nút `ToggleAdjust` bật nhanh chế độ hiện khung chọn & công cụ ghi chú sau khi chụp. |
| **Thanh hậu kỳ ảnh — Nhóm Ghi chú nhanh (`4 phong cách`):** `ToggleToolHighlight` (**Khoanh 2 chế độ** — **mặc định bật sẵn Khoanh khung**, nhấn lần nữa chuyển sang **Khoanh tự do**, phím `R`) · `ToggleToolThinking` (**Thinking Box** — phím `B`, nhấn giữ tại điểm mũi nhọn cần trỏ rồi kéo lên trên / xuống dưới để tạo hộp mây theo đúng hướng kéo + nhập tiếng Việt Unicode/IME) | `has_valid_selection && !handoff_busy` | Nút `Khoanh` luân chuyển trực quan giữa `Khoanh khung` (`[▢] / [◯]`) và `Khoanh tự do` (`[〰]`); thanh phụ hiện đủ 3 kiểu khoanh + 4 màu sắc; kết xuất thẳng vào Clipboard, tệp PNG và Snipping Tool. |
| **Thanh hậu kỳ ảnh — Tiến / Lùi lịch sử ghi chú:** `UndoAnnotation` (`[↶]`, `Ctrl + Z`) · `RedoAnnotation` (`[↷]`, `Ctrl + Shift + Z`) | `Undo`: `undo_count > 0`; `Redo`: `redo_count > 0` (cùng yêu cầu `has_valid_selection && !handoff_busy`) | Tự khóa mờ độc lập từng nút kèm giải thích tự động *"Chưa có ghi chú nào để hoàn tác"* / *"Chưa có thao tác nào để làm lại"*. |
| **Thanh hậu kỳ ảnh — Xuất & Kết thúc (`4 phong cách`):** `OpenSnipOcr` · `CopyOnly` · `SavePng` · `Reselect` · `Cancel` | `has_valid_selection && !handoff_busy` (`OpenSnipOcr` cần `snipping_tool_available`) | Khi đang gõ chữ trong `Thinking Box`, phím `Enter` chốt khung chữ (`Shift + Enter` xuống dòng), còn phím `Esc` thoát chế độ gõ chữ trước để không vô tình đóng mất ảnh đang chú thích. |
| **Thanh chuẩn bị quay & Thanh đang quay nổi:** `StartVideoRecord` · `ToggleSysAudio` · `ToggleMicAudio` · `TogglePause` · `StopAndFinish` · `Discard` | `!finalizing_busy` | Giữ nguyên luồng quay MP4 H.264/AAC phần cứng + bàn giao sang trình Trim Video gốc của Windows 11. |
