# BẢN ĐỒ LUỒNG TRẠNG THÁI PHÂN CẤP & MA TRẬN KHÓA NÚT (`UI_FLOW_STATE_GRAPH.md`)

**SS108PUBLIC · 23/12/2026** — [v1.0.8](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/tag/v1.0.8) · tag `c1b95fb`. Chụp ngoài màn hình và quay bám cửa sổ đã phát hành. Xem [luồng ảnh](WINDOW_PHOTO.md) và [luồng video](VIDEO_FOLLOW.md).

**SSC5OK · SSC5PHOTO** — Nhấp khung hoặc đổi nhóm Ctrl → prepare_photo trước đồng bộ/ghi chú/OCR. Giữ Ctrl để chọn trên desktop gốc, thả để xem ảnh ghép. Khi dùng ảnh riêng, chọn lại thay vì kéo viền. Xác nhận → extract_final_selection_bgra → Photo::export ở kích thước gốc. Lỗi WGC → thông báo và đóng, không xuất ảnh cắt thay thế. [Chi tiết](WINDOW_PHOTO.md).

**SSWORK107** — Repo phát triển: `%USERPROFILE%/Dropbox/ALL MY SOFTWARE/Win-PrintScreen-Enhance`. Bản GitHub đã phát hành: `dist/`; bản chưa phát hành: `dist/test/<build>/`. Cargo và dữ liệu kiểm thử ở ngoài Dropbox.

**SS107PUBLIC · 22/12/2026** — v1.0.7 (2ffacf4) đã phát hành ba lựa chọn AfterSelection và đồng bộ với OcrDefault. Không thay luồng quay phim.

**SS107RC** — Chọn một trong ba chế độ ở tab Chụp ảnh. Bật công tắc khởi động OCR chọn Quét làm mờ chữ; tắt trở về Chụp ngay. Chọn Mở Ghi chú nhanh tắt OCR mặc định. Không áp dụng OCR mặc định cho quay video.

**SS106V55** — Sau chụp → Tự xóa hoặc giữ chuột phải → stroke → local_ink khi không có vùng phù hợp → nếu trúng ba chấm thì thêm vùng vào nét hiện tại. Không thêm chế độ hay đổi thao tác hoàn tác.

**SS106PUBLIC · 21/12/2026** — 95bec97: chụp → làm mờ → Bỏ mờ (rê để khôi phục cục bộ trong phiên) → hoàn tất hoặc hủy. Bỏ mờ không khôi phục dữ liệu từ ảnh đã xuất. Các mốc trước chỉ là lịch sử.

**SS104PUBLIC · 21/12/2026** — v1.0.4 public Latest, main = origin/main = d0821ef. Đã bỏ diagnostics.rs, lifecycle.log và observer khỏi bản phát hành. Những mục SS104P0/SS104GATE/SS104TRACE/SS104FLOW bên dưới là lịch sử Preview, không phải hướng dẫn cho bản public.

## SS104FLOW · Phân biệt đóng overlay và thoát ứng dụng

- Đóng lớp chụp: overlay.begin → overlay.destroy → overlay.children_destroyed → hub.overlay_finished (nếu gửi báo cáo thành công). Tiến trình chính vẫn phải hoạt động. overlay.report_failed là gửi báo cáo thất bại, không phải mã thoát.
- Xử lý ảnh riêng: capture.worker_begin → [capture.toast_return] → [capture.file_ready hoặc capture.write_failed] → capture.worker_end. Các nhánh tùy chọn có thể vắng; luồng này có thể xen kẽ với hủy overlay.
- Thoát có chủ đích: kiểm tra hub.quit_requested, hub.quit_message, hub.destroy, main.quit và return. Có thể có yêu cầu thay thế từ tiến trình khác. Đọc [SS104TRIAGE](CRASH_TRIAGE.md) để so mã thoát do observer ghi.

**v1.0.2 · Làm mờ chữ ngoại tuyến:** Chọn biểu tượng OCR nền pixel xám cạnh ống hút màu trên thanh chụp ảnh, chọn cửa sổ hoặc kéo vùng. Ảnh đóng băng; kéo qua chữ để làm mờ từng từ, có thể quét nhiều lần. Ctrl+Z hoàn tác, Enter tiếp tục sau khi đã che ít nhất một vùng, Esc hủy. Xem lại ảnh vì OCR có thể bỏ sót chữ hoặc nhận nhầm chi tiết hình ảnh.

**Smart Sweep Hybrid:** Trong ảnh đóng băng, giữ chuột trái trên chữ bị sót và lập tức lắc ngang nhanh hai vòng ngắn. Khi thấy cọ tròn, rê theo dòng rồi nhả để che toàn dải xanh. Giữ Shift trước khi kéo để che toàn vùng cam, kể cả hình ảnh. Ctrl+Z hoàn tác từng lần. Kéo bình thường chỉ chọn chữ OCR.

**Thanh công cụ Win11 Fluent:** Smart Select nằm riêng, sau vạch chia là Sửa ảnh, OCR và Lấy màu. Chọn Sửa ảnh để mở sẵn công cụ ghi chú sau khi chụp; chọn OCR để bắt đầu với thanh thu gọn. Hướng dẫn theo công cụ ở dưới thanh, mờ dần sau 5 giây.

**Bỏ mờ / Unblur (SS105UNBLUR):** Chọn vòng pixel gạch chéo, rê trái để lấy lại phần ảnh gốc dưới cọ. Chỉ với vùng đã che trong lần chụp này. Dùng chung thanh cỡ cọ, giữ phải để làm mờ, Ctrl+Z / Ctrl+Shift+Z hoàn tác / làm lại.

**Auto / Tự xóa:** Quét lại cùng chữ tối đa 5 mức. Smart Brush V3 (SS105SMARTV3): lọc biên nút màu, Auto tách từ trước khi ghép khối. Tự xóa và giữ chuột phải nối khoảng trống ngắn cùng hàng, ưu tiên mức mờ cao nhất của khối chữ sát hai đầu, nếu không có thì dùng mức Auto cao nhất của ảnh. Ctrl+Z tính lại mức. Tự xóa: rê chuột trái qua chữ để làm mờ như Auto. Tự xóa và Bỏ mờ hiện thanh chỉnh đường kính cọ (8–64 DIP). Auto giữ cỡ cọ đã chọn khi rê chuột phải. Nút Ghi chú nhanh (Quick notes) bên phải mở hoặc thu gọn nhóm công cụ; có vạch ngăn trước nút đóng ×. Kéo tay nắm hoặc hướng dẫn để dời cả cụm. Ctrl+Z trong ô chữ hoàn tác nội dung trước, sau đó đến đối tượng. Giữ chuột phải và rê để tẩy nhanh ở cả hai chế độ, thả ra để trở về chế độ trước. Ctrl+Z hoàn tác một nét, Ctrl+Shift+Z làm lại. Quét nét mới sẽ bỏ lịch sử làm lại. M đổi chế độ, Tab dời thanh nhanh. Khi chụp toàn màn hình, kéo tay nắm sáu chấm hoặc phần hướng dẫn ở đáy để di chuyển. Nền phức tạp có thể bị bỏ qua; kiểm tra ảnh trước khi nhấn Enter.

**Cài đặt → OCR:** Auto (mặc định khi cài mới) ưu tiên dò vị trí chữ. Chọn RustO Tiny hoặc VI Synth nếu cần nhận dạng nội dung. Chọn Từng từ / Liền khối để nối các từ gần nhau cùng dòng. Chọn Mịn hoặc ô pixel 4, 8, 12, 16 px. Có thể bật OCR khi chụp và ẩn hướng dẫn. [Đo trên ảnh mẫu](OCR_BENCHMARK.md).


## Win PrintScreen Enhance v1.0.3 · Luồng chụp và chỉnh sửa

**SS103FLOW** · Ảnh, Win11 Fluent:

- Sửa ảnh → chụp → thanh ghi chú mở sẵn. OCR → chụp → thanh thu gọn → nút ảnh mở ghi chú mà vẫn giữ vùng che.
- Quay lại Auto/Tự xóa → kiểm tra vùng che vẫn còn. Khi sửa chữ, Ctrl+Z hoàn tác nội dung trước đối tượng.
- Chọn công cụ → hiện hướng dẫn 5 giây → mờ trong 300 ms → không chặn chuột. Kiểm tra thêm trên DPI cao theo [kế hoạch](../ROADMAP.md).

**Cập nhật lần cuối:** `2026-12-20`
**Kho mã nguồn & Phát hành:** `https://github.com/pitroytech2/Win-PrintScreen-Enhance` (`v1.0.1` Public Release)
**Tệp thực thi trung tâm:** [`src/main.rs`](../src/main.rs) · [`src/ui_gates.rs`](../src/ui_gates.rs) · [`src/screen_recorder.rs`](../src/screen_recorder.rs) · [`src/hotkey_hook.rs`](../src/hotkey_hook.rs) · [`src/capture_overlay.rs`](../src/capture_overlay.rs) · [`src/hub_window.rs`](../src/hub_window.rs) · [`src/updater.rs`](../src/updater.rs) · [`src/win_integration.rs`](../src/win_integration.rs)

---

## 1. Sơ Đồ Máy Trạng Thái Phân Cấp (`HSM stateDiagram-v2`)

```mermaid
stateDiagram-v2
    [*] --> StartupDispatch: Khởi chạy WinPrintScreenEnhance.exe (Mặc định tự nâng quyền Administrator chuẩn UAC giống CrystalDiskInfo để bắt phím trên mọi cửa sổ Admin!)
    StartupDispatch --> ProtocolHandoffExit: Cờ --toast-open / --shell-open (Chạy ở Medium Integrity 0ms không bật UAC -> Mở thẳng UWP Snipping Tool / Video Trim chuẩn xác)
    StartupDispatch --> PostUpdateCleanup: Cờ --post-update <old_pid> (Chờ PID cũ thoát -> xóa .exe.old -> mở thẳng Tab Chung với quyền Admin)
    StartupDispatch --> SecondaryInstanceWake: Đã có Daemon Admin chạy cùng .exe (Qua ChangeWindowMessageFilterEx MSGFLT_ALLOW mở ngay Cài đặt 0.5ms không hỏi lại UAC)
    StartupDispatch --> RequestAdminElevation: Chưa có quyền Admin & chưa có Daemon cùng đường dẫn -> Gọi ShellExecuteExW("runas") nâng lên High Integrity (Administrator)
    RequestAdminElevation --> TrayBackground: Người dùng xác nhận UAC -> Khởi chạy Daemon Admin dưới System Tray (Đối chiếu & tự chữa Task Scheduler HighestAvailable Autostart)
    RequestAdminElevation --> HubVisible: Người dùng xác nhận UAC -> Mở Cửa sổ Cài đặt quyền Admin
    StartupDispatch --> TrayBackground: Đã có sẵn quyền Admin (ví dụ Task Scheduler ONLOGON HighestAvailable khởi động cùng Windows 0 hộp thoại UAC!)
    StartupDispatch --> HubVisible: Đã có sẵn quyền Admin & start_minimized_to_tray == false

    PostUpdateCleanup --> HubVisible: Mở Tab 5 Chung kèm thông báo Đã cập nhật thành công

    state RunningDaemon {
        TrayBackground: Chạy ngầm dưới System Tray (Menu: Chụp · Cài đặt · ✓ Khởi động cùng Win · ✓ Tạm dừng · Thoát)
        PausedStandby: Đang Tạm dừng (Gỡ WH_KEYBOARD_LL + UnregisterHotKey các phím riêng -> Trả ngay 0ms PrtScn & Win+Shift+S cho explorer.exe vốn luôn giữ nguyên đăng ký gốc)
        HubVisible: Cửa sổ Cài đặt 6 Tab (+20% chiều cao hiển thị trọn vẹn · Lưu kép SchemaVersion=20 · Đáy Sidebar: [Cập nhật] + [VI/EN] + [◐/☀/🌙])
        HubRecordingHotkey: Đang ghi tổ hợp phím tắt riêng cho 1 trong 6 chế độ (Khóa chuyển Tab & điều khiển khác)
        HubModalDialogOpen: Đang mở hộp thoại hệ thống IFileOpenDialog / ChooseColorW (Khóa tái nhập)
        ManualUpdateBusy: Luồng wpe-manual-update (WinHTTP /releases/latest -> Tải luồng % -> Kiểm tra SHA-256 -> MoveFileExW)

        TrayBackground --> PausedStandby: Tick "Tạm dừng Win PrintScreen Enhance" ở Tray Menu (Trả phím gốc cho Win ngay)
        PausedStandby --> TrayBackground: Bỏ tick "Tạm dừng Win PrintScreen Enhance" ở Tray Menu (Khôi phục bắt phím theo cấu hình)
        HubVisible --> PausedStandby: Tick "Tạm dừng" từ Tray khi cửa sổ đang mở (Khóa nhóm Phím tắt kèm lý do rõ ràng)
        PausedStandby --> HubVisible: Bỏ tick "Tạm dừng" từ Tray

        TrayBackground --> HubVisible: Nhấp chuột trái vào Tray / Mở lại ứng dụng
        HubVisible --> HubVisible: Bấm [VI/EN] hoặc [◐/☀/🌙] cạnh [Cập nhật] (Đồng bộ 2 chiều 0ms với Ngôn ngữ & Chế độ màu trong Tab Chung) / Cuộn chuột khung phải
        HubVisible --> TrayBackground: Bấm nút [X] tiêu đề (khi close_to_tray == true)
        HubVisible --> HubRecordingHotkey: Bấm ô phím tắt của 1 trong 6 chế độ chụp
        HubRecordingHotkey --> HubVisible: Nhấn tổ hợp hợp lệ / Delete xóa về Không dùng / Esc hủy
        HubVisible --> HubModalDialogOpen: Bấm "Chọn..." thư mục lưu hoặc "Màu khác..."
        HubModalDialogOpen --> HubVisible: Đóng hộp thoại hệ thống
        HubVisible --> ManualUpdateBusy: Bấm "Cập nhật" (Đáy Sidebar trái)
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
        SweepingBrightRegion --> ExecutingPhotoHandoff: Nhả chuột ở chế độ 📷 (khi không bật làm mờ OCR)
        SweepingBrightRegion --> OcrReview: TextExtractor
        OcrReview --> ExecutingPhotoHandoff: Enter sau khi che chữ
        OcrReview --> [*]: Esc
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

Toàn bộ trạng thái `enabled`, `highlight_recommended` và `tooltip` (cả lý do khóa `disabledReason` khi đóng cổng lẫn gợi ý thao tác khi mở cổng) của **Cửa sổ Cài Đặt 6 Tab (`HubUiGates`)**, **Thanh Chụp Đỉnh (`TopBarUiGates`)**, **Thanh Hậu Kỳ & Ghi Chú (`OverlayUiGates`)** và **Menu Khay Hệ Thống (`System Tray`)** được tính toán thuần hàm tại một nguồn chân lý duy nhất [`src/ui_gates.rs`](../src/ui_gates.rs) (chống triệt để `Trap A34`):

### 2.1. Cửa Sổ Cài Đặt 6 Tab Cuộn Dọc (`compute_hub_ui_gates`) & Menu Tray

| Phân nhóm / Điều khiển | Điều kiện **MỞ (`enabled = true`)** & Gợi ý thao tác | Điều kiện **KHÓA (`enabled = false`)** & Giải thích tự động (`disabledReason`) |
|---|---|---|
| **Sidebar (`6 Tab`):** `Hotkeys` (`Phím tắt`) · `Screenshot` (`Chụp ảnh`) · `ScreenRecord` (`Quay phim`) · `Ocr` · `Appearance` (`Giao diện`) · `General` (`Chung`) | `recording_slot.is_none() && !folder_dialog_open` | Tách bạch 100% `Tính năng` (`Chụp ảnh`, `Quay phim`) và `Giao diện`, gộp thẻ *Giới thiệu* xuống cuối Tab `Chung`. Khóa chuyển Tab khi đang ghi tổ hợp phím mới (*"Nhấn Esc hủy ghi phím tắt trước khi chuyển mục"*) hoặc đang mở hộp thoại hệ thống. |
| **Sidebar (Đáy trái — Cụm 3 nút ngang):** `BtnCheckUpdate` (`Cập nhật`, không icon) + `BtnCycleLanguage` (`[VI / EN]`) + `BtnCycleThemeMode` (`[◐/☀/🌙]`) | `BtnCheckUpdate`: `!update_busy && busy_reason.is_none()`; `BtnCycleLanguage` & `BtnCycleThemeMode`: `busy_reason.is_none()` — Đồng bộ 2 chiều tức thì với `ComboLanguage` và `ComboThemeMode` trong Tab `Chung` | Tự khóa kèm giải thích tiếng Việt/Anh rõ nguyên nhân khi đang tải cập nhật hoặc đang bận chụp/ghi phím. |
| **Tab 1 (`Phím tắt`):** **[Trên]** `TglInterceptPrtScn` · `TglInterceptWinShiftS`; **[Dưới]** `BtnRecordSlot[0..5]` (6 phím tắt riêng từng chế độ) | `!app_paused && !overlay_active && !handoff_busy && !folder_dialog_open` (và các dòng khác khóa khi 1 dòng đang ghi phím) | Khi `app_paused == true`: khóa toàn cụm phím tắt kèm giải thích *"Đang tạm dừng — Bỏ chọn 'Tạm dừng' ở khay hệ thống để chỉnh phím tắt"*. |
| **Tab 2 (`Chụp ảnh`):** **[Group 1]** `ComboDefaultSnipMode` + `SegFlowCaptureNow` / `SegFlowBlur` / `SegFlowQuickNotes`; **[Group 2]** `TglCtrlClickMultiWin` · `TglCaptureShowCursor` · `SegCornerTransparent/White` · `SegShadowRemove/Keep`; **[Group 3 — Sau khi chụp ảnh xong]** `RadioAfterShot(4)` (`Nhấn thông báo để mở Snipping Tool` · `Mở ngay Snipping Tool` · `Chỉ lưu vào Clipboard` · `Tạo và lưu ảnh ngay`); **[Group 4 — Lưu trữ ảnh (.png)]** `ComboSaveNameFormat` + `BtnPickSaveDir` / `BtnOpenSaveDir` | `busy_reason.is_none()` (`RadioAfterShot(OpenSnippingToolNow)` yêu cầu `snipping_tool_available`; `BtnOpenSaveDir` kiểm tra `is_valid_save_dir_path`) | Tách riêng `Sau khi chụp ảnh xong` và `Lưu trữ ảnh (.png)` thành 2 group thoáng mắt; đồng nhất tên gọi `Thanh công cụ`. |
| **Tab 3 (`Quay phim`):** **[Group 1 — Nguồn thu]** `TglRecordSysAudio` (**Bật**) · `TglRecordMicAudio` (**Bật**) · `TglRecordShowCursor` (**Bật**); **[Group 2 — Sau khi quay xong]** `RadioAfterVideo(2)` (`Mở trình cắt Video (Trim) ngay` · `Tạo và lưu video ngay`); **[Group 3 — Lưu trữ video (.mp4)]** `ComboVideoSaveNameFormat` + `BtnPickVideoSaveDir` / `BtnOpenVideoSaveDir` | `busy_reason.is_none()` (`BtnOpenVideoSaveDir` kiểm tra `is_valid_save_dir_path`) | Mặc định bật tất cả loại thu âm (`Loa máy` + `Microphone`); tách riêng `Sau khi quay xong` và `Lưu trữ video (.mp4)` thành 2 group rõ ràng. |
| **Tab 4 (`Giao diện`):** **[Group 1 — Khung viền vùng chọn]** `SwatchSmartColor[6]` + `BtnPickCustomSmartColor` · `SwatchVideoColor[6]` + `BtnPickCustomVideoColor` · `SegSmartBorderSolid/Dashed` · `TglSmartBorderGlow` (+ xổ dòng `SliderSmartGlowSize` chỉ khi Glow đang Bật); **[Group 2 — Thanh công cụ]** `SegTheme(4)` (`Windows 11 / macOS / Linux / Huawei`) + `SegPosResetEach/RememberLast` | `busy_reason.is_none()` (`SliderSmartGlowSize` chỉ hiển thị & mở khi `draft_config.smart_border_glow == true`) | Đồng nhất tên gọi `Thanh công cụ`; tự thu gọn dòng thanh trượt Glow khi tắt Glow. |
| **Tab 5 (`Chung`):** **[Group 1 — Khởi động & Khay]** `TglStartWithWindows` · `TglStartMinimized` · `TglCloseToTray`; **[Group 2 — Giao diện & Ngôn ngữ]** `ComboThemeMode` · `ComboLanguage`; **[Group 3 — Lưu cài đặt]** `BtnOpenConfigJson` · `BtnOpenConfigRegistry`; **[Group 4 — Giới thiệu]** `BtnOpenGitHubRepo` · `BtnOpenGitHubReleases` · `BtnOpenGitHubIssues` | `busy_reason.is_none()` (3 link GitHub mở khi `recording_slot.is_none() && !folder_dialog_open`) | Tách `Lưu cài đặt` và `Giới thiệu` thành 2 group riêng biệt; cửa sổ tăng +20% chiều cao hiển thị trọn vẹn mọi tab không cần cuộn. |
| **Footer (Dưới phải):** `BtnResetDefaults` (`Khôi phục mặc định`) · `BtnQuitApp` (`Thoát ứng dụng`) | `BtnResetDefaults`: `busy_reason.is_none() && draft_config != factory_default()`; `BtnQuitApp`: `!overlay_active && !video_recording_active && !handoff_busy && !folder_dialog_open && !update_busy` | `BtnResetDefaults` tự khóa mờ (Dirty-Check) khi toàn bộ cấu hình đã khớp mặc định (*"Đang ở cấu hình mặc định"*). |

### 2.2. Lớp Phủ Chụp, Công Cụ Ghi Chú (`Khoanh Vùng` + `Thinking Box`) & Thanh Quay Nổi (`compute_top_bar_gates`, `compute_overlay_ui_gates`, `compute_recorder_hud_gates`)

| Điều khiển trên Lớp phủ / Thanh hậu kỳ | Điều kiện **MỞ (`enabled = true`)** | Điều kiện **KHÓA (`enabled = false`)** & Hành vi dẫn hướng |
|---|---|---|
| **Thanh đỉnh:** `SegSnip [📷]` ↔ `SegRecord [🎥]` · `VideoFullScreen [⛶]` · `ModeDropdown` · `ToggleAdjust` · `ColorPicker` · `TextExtractor` · `Close` | `!handoff_busy` | Gạt qua lại `0ms` giữa `[📷 Chụp ảnh]` và `[🎥 Quay phim]`; nút `ToggleAdjust` bật nhanh chế độ hiện khung chọn & công cụ ghi chú sau khi chụp. |
| **Thanh hậu kỳ ảnh — Nhóm Ghi chú nhanh (`4 phong cách`):** `ToggleToolHighlight` (**Khoanh 2 chế độ** — **mặc định bật sẵn Khoanh khung**, nhấn lần nữa chuyển sang **Khoanh tự do**, phím `R`) · `ToggleToolThinking` (**Thinking Box** — phím `B`, nhấn giữ tại điểm mũi nhọn cần trỏ rồi kéo lên trên / xuống dưới để tạo hộp mây theo đúng hướng kéo + nhập tiếng Việt Unicode/IME) | `has_valid_selection && !handoff_busy` | Nút `Khoanh` luân chuyển trực quan giữa `Khoanh khung` (`[▢] / [◯]`) và `Khoanh tự do` (`[〰]`); thanh phụ hiện đủ 3 kiểu khoanh + 4 màu sắc; kết xuất thẳng vào Clipboard, tệp PNG và Snipping Tool. |
| **Thanh hậu kỳ ảnh — Tiến / Lùi lịch sử ghi chú:** `UndoAnnotation` (`[↶]`, `Ctrl + Z`) · `RedoAnnotation` (`[↷]`, `Ctrl + Shift + Z`) | `Undo`: `undo_count > 0`; `Redo`: `redo_count > 0` (cùng yêu cầu `has_valid_selection && !handoff_busy`) | Tự khóa mờ độc lập từng nút kèm giải thích tự động *"Chưa có ghi chú nào để hoàn tác"* / *"Chưa có thao tác nào để làm lại"*. |
| **Thanh hậu kỳ ảnh — Xuất & Kết thúc (`4 phong cách`):** `OpenSnipOcr` · `CopyOnly` · `SavePng` · `Reselect` · `Cancel` | `has_valid_selection && !handoff_busy` (`OpenSnipOcr` cần `snipping_tool_available`) | Khi đang gõ chữ trong `Thinking Box`, phím `Enter` chốt khung chữ (`Shift + Enter` xuống dòng), còn phím `Esc` thoát chế độ gõ chữ trước để không vô tình đóng mất ảnh đang chú thích. |
| **Thanh chuẩn bị quay & Thanh đang quay nổi:** `StartVideoRecord` · `ToggleSysAudio` · `ToggleMicAudio` · `TogglePause` · `StopAndFinish` · `Discard` | `!finalizing_busy` | Giữ nguyên luồng quay MP4 H.264/AAC phần cứng + bàn giao sang trình Trim Video gốc của Windows 11. |
