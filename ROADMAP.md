# SmartSnip · Kế hoạch sau v1.0.7

**SS107PUBLIC · 22/12/2026** — v1.0.7 đã public ở 2ffacf4. Chưa có yêu cầu triển khai tiếp. Các mục cần xem xét: Tiny còn 3 điểm chạm icon, chữ số rời, nhãn user-32; kiểm tra GUI VI/EN ở nhiều DPI, cọ trên nền màu, hiệu năng ghi chú nhanh, nhập tiếng Việt và tách core.

**SS107RC** — v1.0.7 cục bộ, chưa phát hành. Kiểm tra trực tiếp ba lựa chọn sau chọn vùng ở VI/EN, DPI và cửa sổ hẹp; thử đổi chế độ từ tab OCR, chụp/quay và khởi động lại. Ưu tiên xử lý 3 vùng icon còn chạm với RustO Tiny ở Liền khối và số lẻ; kiểm tra nhãn chữ trong khối toolbar user-32. Chưa tự đổi engine mặc định.

**SS106V55** — Ưu tiên kiểm tra bản thử V5.5 (chưa phát hành). Rê cọ qua dấu … ở hai nền, kiểm tra chuột phải, cọ nhỏ/lớn, Ctrl+Z và nút menu sát dòng. Đo lại ảnh sau khi render trước phát hành; không dùng kết quả hộp OCR thay cho kiểm tra cọ. Sau đó cân nhắc Tiny (18/498 điểm icon ở V5.4), tách core, độ mượt ghi chú và nhập tiếng Việt không cần nâng quyền. Chưa triển khai các mục sau.

**SS106PUBLIC · 21/12/2026** — Đã phát hành OCR, Smart Brush và Bỏ mờ tại 95bec97. Đã cập nhật trang tải tại bc74004. Tiếp: kiểm thử ảnh ngoài tập đã đo, thao tác Bỏ mờ/hoàn tác khi cửa sổ hẹp, kiểm tra chi phí nhận diện trước khi tối ưu tiếp. Các kế hoạch cũ không phải yêu cầu tự triển khai.

**SS104PUBLIC · 21/12/2026** — v1.0.4 public Latest, main = origin/main = d0821ef. Đã bỏ diagnostics.rs, lifecycle.log và observer khỏi bản phát hành. Những mục SS104P0/SS104GATE/SS104TRACE/SS104FLOW bên dưới là lịch sử Preview, không phải hướng dẫn cho bản public.

## SS104GATE · P0 — tự thoát sau khi chụp (đang mở)

Tạm hoãn SS-VI, SS-NOTES, SS-CORE và SS-OCR. Không gộp refactor với hotfix. Mốc public v1.0.3; v1.0.4 chỉ thử cục bộ. Xem [quy trình điều tra](docs/CRASH_TRIAGE.md).

- [x] Tái hiện lỗi vòng đời EDIT, sửa thứ tự hủy, kiểm tra 500 vòng ẩn, thêm log và observer.
- [x] Xác nhận observer khởi động cùng phiên chính trên máy thật.
- [ ] Đối chiếu các lần chụp thực, kết quả sau thông báo và tình trạng tiến trình. Nếu tái diễn, xác định PID, mã thoát, đường thao tác và bổ sung test tái hiện trước khi sửa.
- [ ] Kiểm tra hồi quy sau sửa và xin người dùng xác nhận độ ổn định trước khi cân nhắc public. Không kết luận hết lỗi chỉ từ việc không thấy log mới.

**SS103PLAN** · Mốc so sánh: [v1.0.3](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/tag/v1.0.3), commit `2d33874`. Bốn mục dưới đây **chưa triển khai**, chưa gán phiên bản. Ưu tiên độ chính xác trước tốc độ. Giữ bản EXE độc lập, không console, giao diện VI/EN và Smart Select nhấp/kéo.

## SS-VI · Gõ tiếng Việt trong ghi chú

- Tái hiện trước khi sửa: mở Thinking Box từ Sửa ảnh và từ OCR → Sửa ảnh. Gõ Telex `Tinhs nawng lamf mowf` → “Tính năng làm mờ”. Thử cả VNI, dán Unicode, chọn và thay chữ, Backspace, Ctrl+Z, Enter và mở lại ghi chú.
- Người dùng thấy gõ được khi UniKey chạy quyền Admin. Đây là cách tạm thời, chưa chứng minh nguyên nhân. So sánh quyền ứng dụng/bộ gõ, focus của EDIT, chuỗi nhập và phím tắt bị chặn. Không tự đổi quyền hệ thống hay mặc định yêu cầu nâng quyền bộ gõ.
- Điểm vào: `src/capture_overlay.rs` → `start_editing_thinking_cloud`, `annot_edit_subclass_proc`, `pull_text_from_edit_hwnd`, `undo_while_editing`. Test chèn Unicode không thay thế gõ thật.
- Đạt khi gõ được với bộ gõ thông thường, chữ trên ảnh xuất đúng như lúc nhập, Ctrl+Z hoàn tác chữ trước đối tượng. Ghi cấu hình nào còn lỗi.

## SS-NOTES · Tốc độ và độ mượt ghi chú nhanh

- Đo bản release trước khi sửa: ảnh mẫu 1080p/4K, DPI 100/150%, 1 và 20 đối tượng. Lặp cùng thao tác vẽ, kéo, thay kích thước, gõ chữ, đổi OCR ↔ ghi chú. Ghi p50/p95 thời gian xử lý mỗi khung và số lần vẽ lại toàn ảnh.
- Kiểm tra `active_dragging_annot_bounds`, `invalidate_full`, `push_undo_snapshot`, `schedule_adjust_clipboard_sync`. Chỉ tối ưu điểm đã đo: ví dụ giới hạn vùng vẽ theo biên cũ + mới, kể cả bóng và đuôi ghi chú.
- Đạt khi p95 giảm trên cùng máy, không lưu vệt, không mất nét cuối; kiểm tra undo/redo, ảnh xuất, chuyển chế độ và vùng bấm sau khi hướng dẫn mờ.

## SS-CORE · Tách logic khỏi Win32 theo từng bước

- Bắt đầu bằng test hiện trạng cho nhấp/kéo Smart Select, chuyển trạng thái, hủy và hoàn tác. Tách trước phép tính hình học hoặc thao tác lịch sử khỏi `src/capture_overlay.rs`; dùng `src/annotations.rs` và `src/ui_gates.rs` làm điểm đối chiếu.
- Core nhận dữ liệu/sự kiện và trả trạng thái hoặc yêu cầu vẽ. Giữ HWND, GDI, timer, bộ gõ, clipboard và lưu file ở lớp Windows. Không đồng thời viết lại renderer hay đổi định dạng cấu hình.
- Đạt từng bước khi test logic chạy không cần cửa sổ, kết quả trên cùng chuỗi thao tác không đổi, không đưa ảnh chưa che ra clipboard. Đo lại SS-NOTES sau mỗi lần tách.

## SS-OCR · Giảm sót chữ, bảo vệ icon

- Xem [bộ đo OCR](docs/OCR_BENCHMARK.md). So sánh Auto, quét bù và cọ thủ công trên cùng vùng đánh dấu. Ưu tiên dấu tiếng Việt, chữ ngắn, số đơn, /, #, chữ sát mép và icon cạnh chữ. Thêm ảnh kiểm chứng chưa dùng để tinh chỉnh.
- Theo dõi riêng độ phủ nét chữ, số icon bị che nhầm, độ chính xác đọc nguyên từ có dấu và thời gian lạnh/ấm p50/p95. Không dùng tỷ lệ đọc đúng để kết luận vùng che kín.
- Mục tiêu kiểm chứng: ≥99% từ tiếng Việt được che đủ nét và dấu trên tập gán nhãn, 0 icon bị che nhầm trên tập đó. Báo cả tử số/mẫu số và ca trượt; chưa khẳng định đã đạt. Chỉ tối ưu tốc độ sau khi so kết quả với v1.0.3.
- Điểm vào: `src/text_blur.rs`, `src/text_blur/{glyph,solo,benchmark}.rs`, `src/capture_overlay/{ocr_review,eraser}.rs`. Không đưa ảnh cá nhân vào Git hay chỉ mục.

## Trình tự đề xuất sau khi đóng P0

Tái hiện SS-VI và đo SS-NOTES trên bản gốc trước khi tách core. Mỗi thay đổi có test hồi quy riêng. Sau đó so sánh kết quả với mốc gốc, ghi rõ máy, DPI, cấu hình và phần chưa kiểm tra. Tách thay đổi mô hình OCR khỏi thay đổi giao diện để dễ tìm nguyên nhân nếu có lỗi.
