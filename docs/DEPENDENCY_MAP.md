# SmartSnip · Bản đồ phụ thuộc và hợp đồng dữ liệu

**SS108PUBLIC · 23/12/2026** — [v1.0.8](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/tag/v1.0.8) · tag `c1b95fb`. Chụp ngoài màn hình và quay bám cửa sổ đã phát hành. Xem [luồng ảnh](WINDOW_PHOTO.md) và [luồng video](VIDEO_FOLLOW.md).

**SSC5OK · SSC5PHOTO** — Ảnh: OverlaySession → prepare_photo → collect_photo → WindowKey + window_capture::snapshot hoặc crop_bgra_region → Photo::export → snipping_bridge. WindowSnap.rect_local là vùng chọn; SnapCandidate.rect là khung màn hình chưa cắt. Photo.view là vùng xem trước, Photo.bounds là kích thước và vị trí gốc. Video tiếp tục dùng VideoRequest. [Chi tiết](WINDOW_PHOTO.md).

**SSCORE-MAP · SSFOLLOW107 · v1.0.7 · e167007** — Phần 1–3 mô tả mã hiện có. Phần 4–6 là đích thiết kế; C1–C3 đã tách resize, lịch sử và ý định chọn nguồn video; SS-VIDEO-FOLLOW thêm nguồn WGC riêng cho WindowFrame. Phạm vi: binary Windows, module kiểm thử OCR và build.rs; không tính thư viện bên thứ ba là module nội bộ.

## 1. Luồng chạy hiện tại

Mũi tên chỉ hướng chuyển dữ liệu, không phải hướng import. Hub điều phối các phiên; không phải mọi lệnh đều đi qua hub (ví dụ xuất ảnh trong overlay).

```mermaid
flowchart TD
  Main[main: CLI và vòng đời] --> Hub[hub_window: khay, cài đặt, điều phối]
  Main --> Shell[win_integration: Windows, toast, mở trình sửa]
  Hot[hotkey_hook] -->|WM_APP_TRIGGER_CAPTURE| Hub
  Hub -->|cấu hình| Hot
  Hub --> Config[config + i18n]
  Hub -->|launch| O[capture_overlay]
  Snap[window_snap] -->|SnapCandidate| O
  O -->|ảnh| Edit[annotations + toolbar]
  O --> Review[ocr_review + eraser + smart_sweep]
  Review --> Blur[text_blur: engine và bộ lọc]
  Review -->|ghi chú| Edit
  O -->|kết xuất| Out[snipping_bridge: BGRA, clipboard, tệp]
  O -->|WM_APP_OVERLAY_FINISHED| Hub
  Hub -->|VideoRequest| Rec[screen_recorder: HUD + worker]
  Rec -->|Window| WGC[window_capture: WGC và D3D11]
  Rec -->|Region| GDI[BitBlt]
  Rec -->|MP4| Out
  Rec -->|WM_APP_RECORDER_FINISHED| Hub
  Hub --> Shell
  Hub --> Up[updater]
  Up -->|WM_APP_UPDATE_STATE| Hub
```

- Khởi động: xem [main.rs](../src/main.rs) cho CLI, phiên đã chạy, trợ lý shell, startup và post-update. [build.rs](../build.rs) biên dịch tài nguyên Windows; không nằm trong luồng UI.
- Trạng thái điều khiển: [ui_gates.rs](../src/ui_gates.rs) tính quyền tương tác theo trạng thái hub, overlay, thanh trên và HUD. [fluent_gfx.rs](../src/fluent_gfx.rs) phục vụ vẽ; i18n cung cấp nhãn. Kiểm tra cả phím tắt lẫn chuột, không chỉ trạng thái nút.
- Chi tiết: [luồng UI](UI_FLOW_STATE_GRAPH.md), [chức năng](FEATURE_MAP.md), [OCR](OCR_BENCHMARK.md), [kiến trúc](../ARCHITECTURE.md). Các mục ghi phiên bản cũ là lịch sử, ưu tiên kiểm tra lại mã.

## 2. Tra cứu tĩnh: sửa file nào, ai có thể bị ảnh hưởng?

Đường dẫn tính từ src/. Cột giữa là tham chiếu trực tiếp dạng `crate::tên` trong cả file, **kể cả test**. Cột cuối là chiều ngược của các tham chiếu đó, quy về module gốc. Không suy ra mọi cạnh đều chạy ở production. Không bao gồm gọi qua callback, tên import ngắn hoặc qua cha; xem phần bổ sung bên dưới.

| File | Dùng trực tiếp | File tham chiếu ngược |
|---|---|---|
| `annotations.rs` | fluent_gfx | capture_overlay, geometry, history |
| `annotations/marks.rs` | annotations, fluent_gfx | annotations |
| `capture_overlay/core_checks.rs` | capture_target | — |
| `capture_overlay/blur_tray.rs` | eraser, i18n, toolbar | ocr_review, eraser, toolbar |
| `capture_overlay/eraser.rs` | blur_tray, config, text_blur | — |
| `capture_overlay/geometry.rs` | annotations | — |
| `capture_overlay/history.rs` | annotations | — |
| `capture_overlay/marks.rs` | annotations | — |
| `capture_overlay/typing.rs` | note_input, win_integration | — |
| `hub_window/fit.rs` | hub_window | hub_window |
| `note_input.rs` | win_integration | main, capture_overlay |
| `capture_overlay/ocr_review.rs` | config, text_blur | — |
| `capture_overlay/smart_sweep.rs` | — | — |
| `capture_overlay/toolbar.rs` | — | — |
| `capture_overlay.rs` | annotations, capture_target, config, fluent_gfx, hotkey_hook, i18n, screen_recorder, snipping_bridge, text_blur, ui_gates, win_integration, window_snap | hub_window, main, screen_recorder |
| `capture_target.rs` | — | capture_overlay, core_checks, screen_recorder, window_capture, window_snap |
| `config.rs` | i18n, snipping_bridge | capture_overlay, eraser, fluent_gfx, hotkey_hook, hub_window, main, ocr_review, screen_recorder, snipping_bridge, text_blur, ui_gates, video_checks, win_integration |
| `fluent_gfx.rs` | config | annotations, capture_overlay, hub_window, screen_recorder, win_integration |
| `hotkey_hook.rs` | config | capture_overlay, hub_window, main, win_integration |
| `hub_window.rs` | capture_overlay, config, fluent_gfx, hotkey_hook, i18n, screen_recorder, snipping_bridge, ui_gates, updater, win_integration | main, win_integration |
| `i18n.rs` | — | capture_overlay, config, hub_window, screen_recorder, ui_gates, updater, win_integration |
| `main.rs` | capture_overlay, config, hotkey_hook, hub_window, snipping_bridge, updater, win_integration | — |
| `screen_recorder.rs` | capture_overlay, capture_target, config, fluent_gfx, i18n, snipping_bridge, ui_gates, win_integration, window_capture, window_snap | capture_overlay, hub_window, window_capture |
| `snipping_bridge.rs` | config | capture_overlay, config, hub_window, main, screen_recorder, win_integration |
| `text_blur/benchmark.rs` | — | — |
| `text_blur/glyph.rs` | — | — |
| `text_blur/hybrid.rs` | — | — |
| `text_blur/solo.rs` | — | — |
| `text_blur/surface.rs` | — | — |
| `text_blur.rs` | config | capture_overlay, eraser, ocr_review |
| `ui_gates.rs` | config, i18n | capture_overlay, hub_window, screen_recorder |
| `updater.rs` | i18n | hub_window, main |
| `video_checks.rs` | config | — |
| `win_integration.rs` | config, fluent_gfx, hotkey_hook, hub_window, i18n, snipping_bridge | capture_overlay, hub_window, main, screen_recorder |
| `window_capture.rs` | capture_target, screen_recorder | screen_recorder |
| `window_snap.rs` | capture_target | capture_overlay, screen_recorder |

**Quan hệ cha/con và tên rút gọn cần đọc cùng bảng:**

- capture_overlay/geometry.rs giữ phép resize 7 tay nắm ghi chú, history.rs giữ 64 snapshot, core_checks.rs chỉ chạy trong test.
- main khai báo các module gốc. capture_overlay khai báo toolbar và ocr_review; ocr_review khai báo eraser và smart_sweep (hai file cùng thư mục). Cả bốn dùng `super::*`: thay đổi trường của OverlaySession phải rà cả bốn dù không có import trực tiếp. Review gọi toolbar, eraser, smart_sweep; eraser dùng cả glyph, solo và surface qua text_blur.
- text_blur khai báo glyph, hybrid, solo, surface và benchmark (chỉ test). hybrid dùng glyph/solo; surface dùng RECT từ cha. benchmark kiểm tra qua cha và gọi hybrid/solo. Không dùng kết quả hộp OCR thay cho kết quả pixel sau render.
- Khi đổi tên module, rà cả `mod`, `#[path]`, `use super`, `WM_APP_*`, điểm tạo/hủy payload và test; cập nhật lại cả hai chiều bảng.

### Ba phụ thuộc hai chiều cần chú ý

| Cặp hiện tại | Vì sao phụ thuộc ngược | Hướng tháo khi đụng tới |
|---|---|---|
| capture_overlay ↔ screen_recorder | Overlay dùng draw_live_cursor_onto_dc; recorder dùng measure_text_px của overlay | Hai helper vẽ dùng chung chuyển về lớp vẽ Windows, không đưa HDC vào logic thuần. |
| config ↔ snipping_bridge | Config lấy sample_local_date_strings để xem trước tên; bridge cần cấu hình xuất | Truyền mẫu thời gian vào hàm định dạng; giữ đồng hồ và I/O ở ngoài. |
| hub_window ↔ win_integration | Hub gọi Windows, tích hợp hệ thống tham chiếu HUB_WINDOW_CLASS | Chuyển định danh giao tiếp sang module Windows nhỏ khi cần, không tạo event bus. |

## 3. Ma trận tác động và kiểm thử

| Thay đổi | Điểm sửa chính hiện tại | Rà lan truyền / ca phải giữ |
|---|---|---|
| Startup, tray, thoát, hotkey | main, hub_window, hotkey_hook, win_integration | CLI gọi lại, debounce, Esc chỉ đóng phiên, không mở overlay thứ hai khi đang quay |
| Cài đặt, DPI, VI/EN | config, hub_window, i18n, ui_gates, fluent_gfx | Nạp cấu hình cũ; AfterSelection Capture/Blur/Notes sau khởi động lại; kiểm tra phím và chuột ở nhiều DPI |
| Smart Select | window_snap, capture_overlay | Z-order, cửa sổ con, đa màn hình tọa độ âm; nhấp ≠ kéo; Ctrl nhiều cửa sổ; thử cả ảnh và video |
| Mặt nạ, bo góc, bóng | capture_overlay, snipping_bridge | Ảnh vùng, tự do, nhiều cửa sổ; nền ngoài; đối chiếu PNG và clipboard |
| Ghi chú, chỉnh chữ | annotations, capture_overlay, toolbar | Hit-test, kéo qua cạnh, resize, Ctrl+Z đối tượng khác undo của EDIT, bộ gõ, đóng EDIT trước overlay, đổi qua lại OCR |
| Nhận diện | text_blur và các module con | Ba engine, hai kiểu gộp, số rời, dấu, cờ, icon, viền nút; đối chiếu Vision Lab |
| Quét và cọ | ocr_review, smart_sweep, eraser | Quét 1–5 lượt, cọ trái/phải, bỏ mờ, undo/redo, ghi chú sau OCR, xác nhận và hủy |
| Quay | capture_overlay → hub_window → screen_recorder | Vùng/cửa sổ, HUD, con trỏ, mic/hệ thống, pause, stop, discard, đóng nguồn, lỗi ghi và Finalize |
| Lưu và hậu kỳ | snipping_bridge, win_integration, screen_recorder, capture_overlay | Copy/lưu/mở Snipping Tool thành công hoặc lỗi độc lập, giữ MP4 khôi phục khi lưu thất bại |
| Cập nhật | updater, hub_window, main | Sai hash, lỗi thay file/khởi động lại, rollback và post-update; dùng môi trường thử, không tự cài |

### Ca xuyên tính năng: cửa sổ di chuyển nhưng hình quay đứng yên

1. [SnapCandidate](../src/window_snap.rs#L31) → [hover](../src/capture_overlay.rs#L2666) chỉ có hwnd cho WindowFrame.
2. [Nhấp đơn](../src/capture_overlay.rs#L3630) giữ WindowSnap (hwnd, RECT local, DPI, bo góc). Kéo vùng hoặc chỉnh khung làm mất liên kết khi bounds thay đổi. Khi thêm nhiều cửa sổ, giữ snapshot ban đầu.
3. [Xác nhận](../src/capture_overlay.rs#L4186) kết hợp HWND với PID/TID đã ghi khi liệt kê cửa sổ. [VideoRequest](../src/capture_target.rs) → [hub](../src/hub_window.rs#L2978) → [recorder](../src/screen_recorder.rs#L243). Nếu danh tính không khớp thì từ chối, không đoán theo tọa độ.
4. [Worker](../src/screen_recorder.rs#L1612): chỉ Region được BitBlt (gồm frame khi dừng rất nhanh). Window dùng [Windows Graphics Capture](../src/window_capture.rs), frame pool free-threaded, staging D3D11 và BGRA bottom-up. Giữ khung MP4 chẵn ban đầu, fit/đệm đen khi resize, cắt tối đa 1 pixel khi làm tròn. Khi đổi kích thước hoặc tiếp tục, tạo pool/session mới trên **cùng item** để tránh mất frame khi cửa sổ đứng yên. Khi đóng, giữ phần hợp lệ; không fallback sang desktop. HWND + PID/TID giảm rủi ro tái sử dụng nhưng không phải khóa duy nhất tuyệt đối trước lúc bind.
5. [HUD](../src/screen_recorder.rs#L471) theo khung mỗi 40 ms; kéo HUD ghim vị trí thanh. Thu nhỏ/ẩn tạm dừng timeline chung, xóa buffer audio. WASAPI vẫn là âm thanh hệ thống/mic theo cấu hình, không phải âm thanh riêng từng app.
6. Kiểm thử opt-in: đặt SS_VIDEO_TEST_DIR ngoài Dropbox, chạy cargo test --release --locked --offline window_follow_fixture -- --ignored --nocapture trên desktop tương tác. Dùng popup tổng hợp, không đọc mic/loopback. synthetic_mp4_bench đo 90 frame sinh sẵn, không đo FPS desktop.

## 4. Hợp đồng đề xuất — không phải mã Rust đã tồn tại

Giữ một package, một binary. Chỉ tạo kiểu ở nơi đầu tiên có nhu cầu; chỉ chia sẻ khi có ít nhất hai bên dùng. Luồng phụ thuộc đích: UI → điều phối → nghiệp vụ → kiểu dữ liệu. Lớp Windows chuyển đổi ở biên; nghiệp vụ không gọi HWND, GDI, Registry, clipboard hoặc hub. Không thêm hàng đợi cho từng lần rê chuột.

| ID · chủ sở hữu | Đầu vào → đầu ra đề xuất | Quy tắc bất biến |
|---|---|---|
| D1 · geometry | Point và Rect gắn hệ ScreenPx, OverlayPx hoặc ImagePx; hàm đổi hệ nhận origin rõ ràng | Pixel vật lý, tọa độ có dấu; trái/trên thuộc vùng, phải/dưới không thuộc. Screen = Overlay + gốc desktop ảo; Image = Screen − gốc ảnh cắt trước khi đổi tỉ lệ. Chuẩn hóa, kiểm tra tràn và vùng rỗng. DPI chỉ đổi tại biên UI. |
| D2 · selection | SnapCandidate + thao tác xác nhận → Selection gồm target, bounds_at_commit, thông tin hiển thị tùy chọn | Không lấy hover làm đích sau khi xác nhận. WindowRef là khóa phiên opaque, không phải quyền sở hữu HWND. Không lưu khóa trong cấu hình. |
| D3 · điều phối | SessionId + Selection + bản chụp cấu hình → PhotoRequest hoặc VideoRequest; hủy là Cancelled riêng | PhotoRequest chứa AfterSelection và chính sách xuất ảnh riêng. VideoRequest chứa VideoSource, cài đặt âm thanh và chính sách xuất video. Không suy ra hành động từ nhãn UI hoặc chuỗi trạng thái. |
| D4 · editor | EditorState + thao tác + phím bổ trợ đã đọc → trạng thái mới và vùng cần vẽ lại | Preview không tạo lịch sử; commit một thao tác tạo một bước; cancel khôi phục; thao tác mới xóa redo. EDIT giữ lịch sử văn bản riêng. Không đổi thứ tự undo OCR/ghi chú trong đợt tách. |
| D5 · OCR và đầu ra ảnh | ImageId + ảnh BGRA chỉ đọc (width, height, stride, hướng hàng, alpha) + engine + vùng → hộp theo ImagePx → mặt nạ → ảnh kết xuất | Phân biệt không tìm thấy với lỗi. Giới hạn 0–5 mức; bỏ mờ chỉ vùng yêu cầu. Khi đã chọn che chữ, chỉ ảnh đã áp mặt nạ và ghi chú được đi tới clipboard, PNG, toast hoặc hậu kỳ. Lỗi không tự xuất bản gốc. |
| D6 · nguồn video | VideoSource + OutputSpec cố định → Frame kèm thời điểm đơn điệu, kích thước, stride, cách xử lý con trỏ hoặc SourceUnavailable | Nguồn sở hữu việc lấy hình. Encoder không biết HWND. Không vẽ con trỏ hai lần. HUD và khung theo cùng nguồn; vị trí HUD do người dùng di chuyển không bị reset mỗi frame. |
| D7 · đầu ra | Kết quả xử lý → Cancelled, Failed hoặc Completed với kết quả từng bước: lưu, copy, mở, đường dẫn khôi phục nếu có | Phân biệt NotRequested, Succeeded, Failed cho từng bước. Không suy ra đã lưu từ việc có file tạm; lỗi Finalize không báo thành công; không xóa bản khôi phục khi lưu thất bại. |
| D8 · vòng đời | SessionId + loại sự kiện + payload sở hữu rõ ràng → cập nhật đúng phiên hoặc bỏ kết quả cũ | Hub sở hữu phiên; mỗi phiên kết thúc một lần. Không truyền con trỏ DIB mượn sang worker. Trả quyền sở hữu payload đúng một lần kể cả gửi thất bại, hủy hoặc kết quả muộn. Giữ riêng thông báo thoát app. |
| D9 · cấu hình và cập nhật | AppConfig → tùy chọn tối thiểu của phiên; thay đổi UI → phần cấu hình thay đổi; UpdateEventPayload → trạng thái update | Không ghi đè cấu hình mới bằng bản cũ lúc đóng phiên. Giữ tương thích Registry, định dạng tên và kiểm tra tính toàn vẹn. Update không đi qua hợp đồng ảnh/video. |

<a id="video-target"></a>

## 5. Chi tiết D2/D3/D6 — phân loại trước khi chuyển giao

Ký hiệu dưới đây là mô tả kiểu, không phải yêu cầu tạo file ngay.

```text
SelectionTarget = Region(ScreenRect) | Window(WindowRef) | Monitor(MonitorRef)
                | MultiWindow(nonempty WindowSlice[]) | Freeform(ImageMask, ScreenRect)
PhotoRequest    = { session, selection, after_selection, output_policy }
VideoSource     = FixedRegion(ScreenRect) | FollowWindow(WindowRef, initial_bounds)
VideoRequest    = { session, source, audio, output_policy }
OverlayExit     = Cancelled | PhotoFinished(PhotoResult) | StartVideo(VideoRequest)
OverlayReport   = { session, ui_changes, exit }
FrameResult     = Frame | TemporarilyUnavailable(reason) | Ended(reason) | Failed(error)
```

| Thao tác | Ảnh | Video đề xuất |
|---|---|---|
| Nhấp WindowFrame, không chỉnh vùng | Dùng ảnh đã đóng băng, giữ metadata bo góc | FollowWindow theo đúng khóa, xác minh lại trước frame đầu |
| Kéo vùng kể cả trùng khít cửa sổ | Region | FixedRegion |
| Người dùng di chuyển/resize **khung chọn** sau nhấp | Chuyển Region khi thực sự thay đổi | FixedRegion; khác với di chuyển **cửa sổ đích** |
| ChildRegion, ClientArea | Vùng như hiện trạng | FixedRegion, không tự nâng thành toàn cửa sổ |
| MonitorFull | Monitor, lưu bounds | FixedRegion theo bounds màn hình đã chọn |
| Chọn nhiều cửa sổ hoặc vẽ tự do | Giữ từng lát theo thứ tự hoặc mặt nạ | Không hỗ trợ ở hợp đồng video ban đầu; không âm thầm quay hình chữ nhật bao ngoài |

**Thiết kế mục tiêu FollowWindow (hiện trạng xem mục 3):** Adapter Windows giữ ánh xạ khóa → cửa sổ và thông tin tiến trình trong suốt phiên, độc lập lifetime của overlay. Kiểm tra cửa sổ còn hợp lệ; nếu không xác nhận được danh tính, không bám theo handle tái sử dụng. Khi cửa sổ đổi màn hình/DPI, tính lại khung và toạ độ con trỏ cùng một lần. Khi đổi kích thước, giữ kích thước MP4 đã chốt, fit giữ tỷ lệ và đệm nền. Khi thu nhỏ/mất hình, dừng nhận hình và tiếng đồng bộ, thông báo và cho tiếp tục khi nguồn hợp lệ; nếu đóng, kết thúc phần hợp lệ đã ghi. Không tự rơi về quay desktop. Nếu backend không hỗ trợ, báo rõ và cho chọn vùng thủ công. Đánh giá Windows Graphics Capture riêng; BitBlt bám tọa độ không bảo đảm tránh cửa sổ khác che lên.

**Lịch sử C3 (đã thay bằng SSFOLLOW107):** trước tiên adapter từ D3 vẫn dùng FixedRegion theo RECT cũ, kể cả khi chọn cửa sổ; test việc bảo toàn khóa ở D2 riêng. Chỉ bật FollowWindow trong thay đổi tính năng khác sau khi kiểm chứng. Chưa đổi định dạng MP4, UI hoặc cấu hình.

## 6. Cổng kiểm chứng trước khi tách

- Ghi mốc Git, cấu hình, DPI và kết quả gốc. Dùng fixture không chứa dữ liệu cá nhân. So sánh cùng đầu vào trước/sau; ghi rõ ca chưa chạy. Test hợp đồng không cần cửa sổ; kiểm tra Win32 thực là lớp riêng.
- D1/D4: kiểm tra 7 tay nắm ghi chú (khung chọn riêng có 8), kéo vượt cạnh, tọa độ âm, vùng cực nhỏ, hủy; đối chiếu kết quả cũ và mới. D2/D3: cùng một RECT, nhấp và kéo phải có đích khác nhau. Di chuyển cửa sổ giữa chọn và xác nhận. Không giữ đích phiên trước sau Esc.
- D5/D7: kiểm tra ảnh cuối bằng pixel cho Auto, cọ trái/phải, Bỏ mờ, undo và các lỗi xuất. D8/D9: callback muộn, thoát overlay không thoát hub, đổi cấu hình giữa phiên, worker lỗi và dọn tài nguyên.
- D6 khi phát triển riêng: nguồn giả từ (x1,y1) đến (x2,y2); FixedRegion không dịch, FollowWindow bám nguồn. Kiểm tra cả hai đường lấy khung, resize, che khuất, thu nhỏ, đóng, màn hình phụ, audio sync, pause/resume và tệp khôi phục. Không chấp nhận lộ nội dung ở vị trí cũ.
- Mỗi đợt chạy test offline theo AGENTS.md, kiểm diff, so với baseline, ghi kết quả vào HANDOFF. Không gộp sửa lỗi, đổi engine hay viết lại renderer vào commit di chuyển code. Xem [lộ trình](../ROADMAP.md#ss-core).
