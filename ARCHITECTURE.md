# SmartSnip · bản đồ bảo trì v1.1.1

**SS111PUBLIC · 29/12/2026** — [v1.1.1](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/tag/v1.1.1) · tag `1cc5be2`. Gồm SSBLUR bên dưới. Thanh ghi chú và thanh làm mờ căn giữa theo vùng chọn, không tính nút Snipping Tool (`toolbar::SNIP_TAIL_DIP`); thanh nào người dùng đã kéo thì giữ nguyên chỗ.

**SSBLUR · 29/12/2026** — Đã phát hành ở v1.1.1. Mờ chữ và mờ ảnh là hai lớp riêng trong `ocr_review.rs`: `Sweep.image` cho biết nét thuộc lớp nào, `MaskLevels` giữ `restored` cho chữ và `image_restored` cho ảnh. Thứ tự vẽ: ảnh gốc → mờ chữ → phần bỏ mờ chữ → mờ ảnh; phần bỏ mờ ảnh hiện lại lớp chữ bên dưới, không lấy ảnh gốc, nên chữ đã che không lộ ra. Cọ bỏ mờ chữ bỏ qua phần đang nằm dưới vùng ảnh mờ. Sau mỗi lần vẽ, app so vùng mờ với phần đã khôi phục để ẩn hoặc hiện hai nút Bỏ mờ. Cọ tô ảnh chép từ một bản mờ sẵn của cả ảnh (`Review.soft`, tính một lần khi chọn Cọ), nên mỗi lần rê chỉ tốn một lượt chép; `Sweep.shape` giữ hình nét cọ. `blur_tray.rs` giữ danh sách nút, vị trí, tooltip và phần vẽ; `eraser.rs` chỉ còn cọ và việc di chuyển thanh.

**SS110PUBLIC · 29/12/2026** — [v1.1.0](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/tag/v1.1.0) · tag `34c5946`. Gồm SSMARKS, SSVITYPE và SSHUBFIT bên dưới.

**SSHUBFIT · 29/12/2026** — `src/hub_window/fit.rs` quyết định cỡ và vị trí cửa sổ Cài đặt: cao tối đa 70% màn hình, chỉ thu nhỏ khi cỡ mong muốn vượt mức đó, không thấp hơn 420 DIP phần nội dung và luôn nằm trong vùng làm việc. Tính lại khi đổi DPI, đổi thiết lập màn hình, kéo xong hoặc mở lại từ khay, vì hai màn hình cùng tỉ lệ thu phóng không gửi thông báo DPI.

**SSVITYPE · 29/12/2026** — App tự nâng quyền Admin để bắt phím ở cửa sổ Admin, nên Windows chặn bộ gõ quyền thường (UniKey) gửi phím vào lớp phủ. Khi app đang có quyền Admin, `src/note_input.rs` mở chính EXE này với `--note-input` ở quyền của Explorer: một ô EDIT ngoài màn hình nhận bàn phím. `src/capture_overlay/typing.rs` hỏi ô đó mỗi 15 ms để lấy chữ, vị trí con trỏ và phím Enter, Esc, Ctrl+Z. Phía Admin chỉ đọc, không mở nhận thông điệp nào. Ô gõ chết, hoặc ba lần liền không trả lời trong 250 ms, thì app giữ chữ, lấy lại bàn phím, dùng tạm ô EDIT cũ và mở ô mới (tối đa ba lần). App chỉ tin ô EDIT nằm trong chính tiến trình của cửa sổ gõ. App không có quyền Admin thì không dùng đường này. Ô gõ tự thoát khi lớp phủ đóng.

**SSMARKS · 29/12/2026** — Đường thẳng, mũi tên, chữ và số là các biến thể mới của `AnnotationItem`; dạ quang là `FreehandStroke { marker: true }`. Chữ dùng chung ô EDIT ẩn với bong bóng để gõ tiếng Việt, khung chữ luôn đo lại theo nội dung. Chữ để trống bị bỏ khi chốt, nên nơi nào giữ chỉ số ghi chú qua `commit_active_thinking_edit` phải kiểm lại số lượng. Số kế tiếp tính từ các số đang có, không giữ bộ đếm riêng. Hoàn tác và làm lại bị bỏ qua khi chuột đang kéo dở, vì đổi danh sách giữa chừng làm mất hoặc nhân đôi ghi chú. Chuột phải khi đang gõ chỉ hủy lần kéo, không khôi phục danh sách cũ. Hàng màu và cỡ là `annot_subbar_rect`, dựng lại cùng thanh chính ở mọi giao diện; `place_post_bar_near_selection` chừa sẵn chỗ cho nó ở giao diện Windows 11. Lăn chuột và nút cỡ cùng đi qua `apply_size`. `fill_round_rect_aa` bỏ qua phần ruột khi nền trong suốt; test so từng điểm ảnh với cách tính đầy đủ.

**SS108PUBLIC · 23/12/2026** — [v1.0.8](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/tag/v1.0.8) · tag `c1b95fb`. Ảnh và video dùng chung WindowKey, nhưng nguồn ảnh chụp một frame và phiên quay có vòng đời riêng. Xem docs/WINDOW_PHOTO.md và docs/VIDEO_FOLLOW.md.

**SSC5OK · SSC5PHOTO** — Ảnh cửa sổ: [quy tắc và kiểm thử](docs/WINDOW_PHOTO.md). Overlay giữ vùng tương tác riêng với khung gốc; `src/capture_overlay/photo.rs` chọn nguồn, ghép và chiếu tọa độ OCR/ghi chú khi xuất. window_capture.rs dùng chung nguồn WGC với video; không đổi VideoRequest.

**SSFOLLOW107** — Sau C3, [nguồn video](docs/DEPENDENCY_MAP.md) tách WindowFrame (WGC, định danh kiểm tra theo PID/TID) khỏi Region (BitBlt). Không tự hạ xuống desktop. Đóng đích kết thúc phiên, thu nhỏ tạm dừng cả hình và tiếng.

**SSCORE-C3** — VideoRequest mang ý định Window/Region và bounds màn hình qua OverlayFinishReport → hub → recorder. Ở 63563f7 cả hai còn dùng vùng cố định. Từ e167007, WindowFrame quay bám cửa sổ; Region vẫn cố định. [Chi tiết](docs/DEPENDENCY_MAP.md).

**SSCORE-C2** — capture_overlay/geometry.rs tách phép tính resize (RECT chỉ là dữ liệu), history.rs sở hữu undo/redo đối tượng (64 bước); OverlaySession vẫn quản lý input, cache, clipboard, redraw và EDIT. Test tổng hợp trong core_checks.rs. Chưa thay đổi đích video.

**SSCORE-MAP** — [Phụ thuộc hiện tại và hợp đồng đề xuất](docs/DEPENDENCY_MAP.md) · [Các đợt chờ duyệt](ROADMAP.md#ss-core). Chưa thay luồng runtime.

**SSWORK107** — Repo phát triển: `%USERPROFILE%/Dropbox/ALL MY SOFTWARE/Win-PrintScreen-Enhance`. Bản GitHub đã phát hành: `dist/`; bản chưa phát hành: `dist/test/<build>/`. Cargo và dữ liệu kiểm thử ở ngoài Dropbox.

**SS107PUBLIC · 22/12/2026** — Bản phát hành v1.0.7 = 2ffacf4. Luồng AfterSelection và xử lý số 8 trong surface() bên dưới đều đã phát hành.

**SS107RC2** — surface() nhận thêm chữ số 8 hẹp có hai khoảng rỗng khép kín trước bộ lọc từ rộng. Dùng chung cho recover_buttons và cọ.

**SS107RC** — AppConfig::after_selection đọc OcrDefault và FreezeAndAdjust hiện có, ưu tiên OCR nếu cấu hình cũ bật cả hai. set_after_selection ghi trạng thái loại trừ nhau. Ba nút ở HubTab::Screenshot và công tắc OcrDefault cùng dùng API này. Sau chụp: eraser::icon_strip kiểm tra mũi tên thu nhỏ; hybrid loại dải nút và biểu tượng sóng âm trước khi trả hộp.

**SS106V55** — Cọ trong eraser.rs: Tool::stroke → local_ink → add_link. Riêng cụm ba chấm ngang, tâm cọ phải nằm trong chiều ngang cụm, sai lệch dọc tối đa min(bán kính, 8 px) thay vì 4 px. Không đổi bộ lọc tự động hay kích thước vùng che.

**SS106V54** — hybrid::control_outline loại khung nét đứt rỗng giữa, kể cả dấu cộng ở góc. eraser::Tool::local_ink kiểm tra 3 đỉnh ngang cách đều trên dải mỏng ngay dưới cọ, dùng add_link như nét thường. Cả Tự xóa và giữ chuột phải dùng stroke. Không mở rộng Auto sang icon menu ….

**SS106V53** — Sau recover_row_labels, riêng VI Synth bổ sung recover_stems + isolated_glyphs, filter_extra xét cả hàng nhưng chỉ lọc hộp mới, dò nhãn cạnh các neo mới rồi split_words như Auto. read_words không loại số ASCII đơn ở VI. Bộ lọc chung xét thêm viền màu, neo rộng từ 7 px. Ở overlay, khi vá vùng gần mặt nạ cũ, kiểm tra cả tỷ lệ pixel bão hòa để tránh màu đối lập triệt tiêu khi tính trung bình. Không thay cọ thủ công.

**SS106V52** — Auto, VI Synth và Tiny chạy chung recover_buttons → filter_controls (chỉ vùng gọn cho hai engine đọc chữ) → recover_row_labels. Auto giữ split_words. Cả ba gọi hybrid::recover_neighbours trước khi giao hộp cho lớp phủ: tối đa 256 khe cùng hàng, xác nhận bằng patch logit, nét, màu và khoảng cách; chỉ thêm hộp chữ rời. Không dùng vùng vừa thêm làm neo cho vòng tìm khe đó. Không thay repairs, merge_lines, cọ hoặc lịch sử.

**SS106V51** — Sau detector, surface::recover_buttons dò nét sáng trên nền màu đồng nhất, tối đa 128 lượt, yêu cầu nền trở lại phía dưới và hai dải trống kẹp chữ. Nhận riêng số 0 hẹp. Dùng cả Auto, Tiny, VI Synth. Riêng Auto, hybrid::compact_tail dò dải hẹp sát dòng để cứu tối đa hai từ cuối khi dòng phía trên lấn vào vùng dò rộng. Không sửa cọ.

**SS106V5** — Auto, bản thử trên bc74004: sau hybrid::exclude_controls (loại thêm vòng rỗng nằm ngang đứng riêng), hybrid::recover_row_labels đọc ảnh BGRA gốc trước split_words. Từ tối đa 2.048 hộp ban đầu, row_candidate dò hai phía theo chiều cao hàng, dừng khi đổi nền hoặc gặp hộp đã nhận; không lan từ hộp vừa cứu. Dùng độ tương phản, nét dọc, dấu rời, patch logit và solo::find cho cụm hẹp cùng hàng. Không nạp model mới, không thay VI Synth/Tiny, cọ hay UI.

**SS106PUBLIC · 21/12/2026** — Tag 95bec97: Auto dùng src/text_blur/hybrid.rs, surface.rs và assets/patch.bin. Smart Brush và Bỏ mờ nằm trong capture_overlay/eraser.rs và ocr_review.rs. CI lấy ghi chú từ CHANGELOG.md và xuất EXE + SHA256SUMS.txt khi push tag. README luôn trỏ releases/latest/download/.

**SS105UNBLUR** — Auto thêm control_outline và tách từ theo dải giữa, giữ biên gốc. eraser::icon_strip bảo vệ dãy icon khi fallback. Nút Unblur có trên cả hai thanh, dùng chung toolbar::unblur_icon. Trái: Tool::restore_at nội suy đường cọ, chỉ giữ khoảng đã che theo từng dòng trong Sweep.restore. Review::mask_levels phát lại theo thứ tự, loại khoảng bị che lại; Restored::paint sao chép đúng byte từ source sau render, trước ghi chú. Phải = Manual tạm thời. Không thể phục hồi ảnh đã mờ sẵn.

**SS105SMARTV3** — Auto giữ detector V2. Với hộp bị loại, surface::surface phân biệt chữ sáng với nền màu bằng màu chủ đạo và các cột nét kẹp giữa nền. hybrid::refine_boxes ưu tiên khe cùng hàng, VI Synth kiểm tra thêm ảnh nhị phân 2× của vùng nhỏ. split_words chia ở giữa khoảng trống theo cỡ chữ trước hits; hits bỏ đệm mép tối đa 2 px. Chỉ ghép Liền khối lúc render. Cọ trái/phải dùng chung surface và kiểm tra biên khi nối; Shift vẫn là che vùng tường minh.

**SS105BRUSHV2** — Review::erase_at → Tool::link + stroke cho Manual và chuột phải. bridge xét cả hai cạnh trước khi giới hạn khoảng cách một phía; extract_inner so nền cục bộ, không loại nút xanh chỉ vì màu bão hòa. Khi không có ứng viên, local_ink lấy vùng nét tương phản quanh cọ. add_link gộp mẫu trước khi render. apply_brush_levels đọc mức khối kề trước khi tăng mức, tránh tăng mức khối gốc do chạm cạnh. Không đổi Auto Hybrid V2.

**SS105HYBRIDV2** — Auto: text_blur::locate chạy Tiny từng tile, refine tách chữ. hybrid::validate kiểm tra độ tương phản và dấu, giữ ngữ cảnh cùng dòng. hybrid::refine_boxes xét vùng bị loại và khe hẹp, dùng patch 16×16 + tỷ lệ, đưa tối đa 48 mẫu chưa chắc/tile qua VI Synth theo lô; lỗi xác minh không xóa kết quả ban đầu. Sau phục hồi glyph và nhánh dự phòng, exclude_controls lọc hình học trước khi trả hộp. glyph::predict dùng chung suy luận với trọng số riêng. tools/train_patch.py tạo patch.bin trong thư mục làm việc, bản nhúng ở assets/patch.bin. VI Synth cho phép refine không giới hạn độ dài với một chữ Latin có dấu. Không đổi luồng UI.

**SS105REDO** — OCR Review.history di chuyển nét giữa sweeps và redo. Nét hoàn tác khi OCR chưa xong được tính lại khi làm lại sau khi có kết quả. Nét mới hợp lệ xóa redo; ghi chú vẫn có lịch sử riêng.

**SS104TRAY** — eraser::bar_dip, slider và hit dùng trạng thái Tool.manual để tính chiều rộng và vùng bấm. Cọ tạm thời bằng chuột phải không mở thanh chỉnh cỡ. Thanh Ghi chú nhanh Fluent có vạch ngăn riêng trước Cancel.

**SS104LEVELS** — Thanh sau chụp dùng chung BAR_HEIGHT (34 DIP), tỷ lệ và kiểu viền/bóng. OCR review tính mask_levels theo lịch sử quét, tối đa 5 mức mỗi vùng. Cọ trái/phải lấy mức Auto cao nhất còn hiệu lực làm mức tối thiểu khi quét; hoàn tác tính lại từ lịch sử. Mịn tăng số lượt, Pixel nhân cạnh ô theo mức.

**SS104THREE** — Preview Win11: layout_editor đặt OpenSnipOcr cuối, giữ chung khung kéo nhưng vẽ ba nền tách nhau 12 DIP; eraser.rs định kích thước thanh thu gọn. toolbar::blur_icon dùng chung trước/sau chụp. Edit dùng accent, chỉ gạch chân công cụ.

**SS104PUBLIC · 21/12/2026** — v1.0.4 public Latest, main = origin/main = d0821ef. Đã bỏ diagnostics.rs, lifecycle.log và observer khỏi bản phát hành. Những mục SS104P0/SS104GATE/SS104TRACE/SS104FLOW bên dưới là lịch sử Preview, không phải hướng dẫn cho bản public.

## SS104TRACE · Chẩn đoán trước khi thay đổi overlay

Xem [SS104TRIAGE](docs/CRASH_TRIAGE.md). Có ba luồng cần phân biệt: UI chính đóng overlay, MTA xử lý ảnh và helper WinRT. Dòng cuối trên một luồng không nhất thiết là nơi lỗi xảy ra. Observer là tiến trình thứ hai cùng EXE, chỉ theo dõi handle của tiến trình chính; không giám sát trực tiếp helper. Không suy ra tiến trình chính bị crash chỉ từ tên EXE trong PCA.

## SS104LIFE · 1.0.4 thử nghiệm

OverlaySession::launch giữ quyền sở hữu cho tới khi CreateWindowExW thành công. WM_DESTROY đánh dấu closing và tắt timer; WM_NCDESTROY sau khi EDIT con bị hủy mới xóa GWLP_USERDATA, thu hồi Box và gửi báo cáo. Không dùng con trỏ cũ sau CallWindowProcW nếu EDIT đã mất. Bài stress dùng DIB tổng hợp, Win32 overlay ẩn, crop, WM_CLOSE, kiểm tra cửa sổ con và lấy lại báo cáo; không kiểm chứng WinRT.

src/diagnostics.rs ghi lifecycle.log theo giờ địa phương, v/PID/TID/vai trò, xoay khi app khởi động nếu ≥2 MiB. Bản thử build với SMARTSNIP_PREVIEW_WATCH=1 tại thời điểm biên dịch: tiến trình --observe-exit chờ handle tiến trình chính để ghi mã thoát kể cả fail-fast. Không tự khởi động lại. Build thường không tự bật observer. SEH chỉ ghi mã và địa chỉ nếu Windows gọi bộ lọc; mã thoát không thay thế crash dump.

## SS103BOUNDARY · Ranh giới hiện tại và kế hoạch

Hiện tại `capture_overlay.rs` vẫn điều phối sự kiện Win32, nhập chữ, undo, vẽ và xuất ảnh. `toolbar.rs` chỉ tách bố cục/hiển thị và timer; chưa phải core độc lập. `ocr_review.rs` giữ vùng che và chuyển chế độ; `eraser.rs` xử lý cọ. Đừng tạo lịch sử mới hoặc làm mất vùng che khi đổi công cụ.

- Nhập liệu: đối chiếu `note_edit_syncs_unicode_replacements_and_undo` và `unicode_edit_accepts_vietnamese_and_yields_to_object_undo` với gõ thật qua UniKey. Test hiện có không xác minh chênh quyền giữa hai tiến trình.
- Hiệu năng: đo riêng xử lý input, vẽ lại và đồng bộ ảnh. Chưa có số đo xác nhận nút thắt.
- [ROADMAP.md](ROADMAP.md) mô tả hướng tách core và tiêu chí kiểm tra, không phải chức năng đã có. Các mục SS102 bên dưới là lịch sử; khi khác nhau ưu tiên mã tại v1.0.3 và mục SS103BAR.

## SS103BAR · Thanh chọn Win11 Fluent

`capture_overlay/toolbar.rs` dùng chung edit_icon và layout_editor cho ảnh. Sửa ảnh mở trực tiếp thanh dài; OCR giữ Review khi mở ghi chú (notes_from_ocr), chọn lại Auto/Tự xóa để quay về. Bảng màu chỉ bật theo yêu cầu. Video và các theme khác giữ layout riêng.

`restart_guide` đặt lại TIMER_GUIDE sau thao tác chọn. Sau 5 giây, guide_tick vẽ mờ dần trong 300 ms rồi dừng timer. Khi ẩn, hướng dẫn không còn là vùng kéo; tay nắm vẫn dùng được.

## SS102DOCK · Ghi chú nhanh mở rộng trong OCR

Review vẫn giữ source, sweeps và lịch sử OCR. Nút ảnh riêng ở cuối thanh mở bộ công cụ hậu kỳ nối sang phải, nhấn lại để thu. Tool::dock tính vị trí và dịch cụm theo giới hạn màn hình; kéo hướng dẫn hay tay nắm di chuyển cả cụm. Khi notes_from_ocr bật, review_input chỉ xử lý thao tác trên cụm OCR; thao tác vẽ, nhập chữ, undo đối tượng và xuất đi qua editor hiện có. Khi gập, paint_review ghép preview annotation vào back_dib; bản xuất vẫn lấy full_dib đã làm mờ rồi ghép ghi chú. Không tự chép/lưu khi chỉ mở cụm. EDIT Unicode đồng bộ EN_CHANGE, thay đoạn và IME; Ctrl+Z ưu tiên undo nội dung rồi mới undo đối tượng.

## SS102SLIDER · Cỡ cọ

Tool::radius dùng chung cho vòng tròn, Tool::link và Tool::stroke bằng chuột trái Manual hoặc giữ chuột phải. Thanh trượt nằm cạnh Manual, đường kính 8–64 DIP, mặc định 20 mỗi phiên Review. Kéo với capture riêng, không tạo nét hay đổi chế độ. WM_CANCELMODE/WM_CAPTURECHANGED thoát kéo.

## SS102GLOW · Quét lần hai và viền thanh chụp

Review::render_masks đếm nét Auto và khung cọ theo từng từ trước khi gộp dòng. Từ được quét từ hai lần trở lên nhận thêm một lượt blur hoặc mosaic với cạnh ô gấp đôi. Không nhân thêm theo số mẫu chuột trong một nét. Ctrl+Z dựng lại từ ảnh gốc. Không thay đổi Shift hay cọ lắc. Thanh Win11 dùng active_border_rgb_tuple, viền ngoài và quầng bo góc giảm bậc hai trong 9 DIP trên back_dib; hit-test giữ nguyên.

## SS102BRIDGE · Tự xóa nối cùng hàng

Review::erase_at lấy các vùng mờ đã chốt làm mốc. Tool::link nội suy đường cọ, tìm mốc trong tầm hai chiều cao dòng mỗi bên. Nếu hai mốc chồng dọc ít nhất 2/3 và khe không quá ba chiều cao dòng, nối cả khe; một mốc thì nối tới mép cọ. Bỏ qua nền đều không có nét, vùng nhiều màu hoặc thiếu màu nền trội. Preview và apply dùng chung render_masks. Sweep.extra lưu phần nối chung với Sweep.brush_words để hoàn tác một nét. Không đổi Auto.

**SS101ARCH** — Rust Win32, binary WinPrintScreenEnhance. Đường dẫn dưới đây tương đối với src/. Xem docs/FEATURE_MAP.md về tính năng và docs/UI_FLOW_STATE_GRAPH.md về trạng thái UI.

| Luồng | Điểm đọc và ranh giới cần kiểm tra |
| --- | --- |
| Khởi động | main.rs kiểm tra quyền, phiên đã chạy và chuyển yêu cầu đến hub_window.rs. config.rs quản lý JSON và Registry. |
| Phím tắt | hotkey_hook.rs chạy vòng lặp riêng, hook, watchdog và debounce. Kiểm tra cả trạng thái tạm dừng và overlay đang mở. |
| Chọn và sửa | capture_overlay.rs xử lý chuột, vẽ và điều phối chọn vùng; window_snap.rs nhận diện cửa sổ; annotations.rs xử lý chú thích. Thử cả nhấp, kéo, hủy và mất quyền bắt chuột. |
| Ảnh | snipping_bridge.rs giữ chỗ tên bằng create_new, ghi PNG và hỗ trợ mở Snipping Tool. win_integration.rs xử lý tác vụ nền và clipboard. |
| Video | screen_recorder.rs ghi mẫu, Finalize, chuyển MP4 từ Cache, trả WorkerDonePayload. UI quyết định sao chép và yêu cầu mở Trim qua win_integration.rs. Tách bạch tệp tồn tại, lưu lâu dài, copy thành công và mở thành công. |
| Cài đặt | hub_window.rs kết hợp ui_gates.rs (điều kiện bật/tắt), i18n.rs và fluent_gfx.rs. Khi sửa trạng thái kiểm tra cả lúc đang ghi và đang hoàn tất. |
| Cập nhật | updater.rs chọn asset, tải và kiểm tra trước khi thay EXE. Kiểm tra riêng trường hợp thiếu digest. |

## SS102ARCH · OCR, lưu và cập nhật

- TextExtractor ở thanh trên chỉ dành cho ảnh, độc lập với Snipping Tool. OpenSnipOcr ở thanh hậu kỳ vẫn là thao tác mở trình chỉnh sửa ngoài.
- capture_overlay/ocr_review.rs: Review trong AdjustingSelection chặn luồng nhập, timer đồng bộ và xuất ảnh mặc định. Worker chỉ nhận bản cắt BGRA, trả kết quả qua kênh riêng cho từng phiên. TIMER_OCR nhận khung từ và dịch sang tọa độ màn hình ảo. Không gửi văn bản nhận diện đi đâu.
- text_blur.rs: Ocrs + RTen đọc hai ONNX từ include_bytes!. Mỗi lần quét hoặc hoàn tác, khôi phục từ bản cắt gốc rồi làm mờ từng khung từ giao vùng quét. Enter khi đã che ít nhất một từ gọi execute_default_confirm; Esc đóng không xuất. Đây là làm mờ theo hình chữ nhật, không phân đoạn từng nét chữ.
- Ghi video: lỗi WriteSample/Finalize không được coi là thành công. persist_video giữ đường dẫn thật; loại recovery_ và recording_active_ khỏi dọn cache tự động. Updater chỉ nhận đúng tên EXE, yêu cầu SHA-256 và thử khôi phục nếu thay tệp hoặc CreateProcessW thất bại.

### SS102PIXEL
- Nút OCR trước ống hút màu. place_hint chỉ dùng khoảng trống dưới/trên/phải/trái vùng ảnh; nếu không đủ chỗ thì ẩn. Theme lấy từ flyout_bg, flyout_stroke và text_primary.
- Ảnh lớn hơn 1536×1152 được xử lý từng ô, chồng lề 48 px mỗi phía. refine tách lại theo tương phản cột ở độ phân giải gốc. Bỏ dự đoán một ký tự và cụm quá hẹp để giảm nhầm icon; chữ ngắn hoặc mờ có thể mất. Không dùng kết quả OCR như bảo đảm đã xóa thông tin.

### SS102DUAL · Cài đặt OCR

- HubTab::Ocr / hub_window.rs: thẻ lựa chọn và hướng dẫn từ assets/ocr-guide.png. AppConfig lưu ocr_tiny, ocr_pixel, ocr_block, ocr_hint, ocr_default vào JSON và Registry. Mặc định RustO, mịn, từng từ, hướng dẫn bật, không ép OCR khi chụp.
- recognize_tiny sử dụng rusto-core 0.4.1 (PP-OCRv6 Tiny, Lines, max 1536). include_bytes! nhúng trọng số và từ điển; loader cần đường dẫn nên giải nén riêng ba tài sản vào TempDir cho từng lần nhận diện, xóa khi thoát hàm. Không ghi ảnh vào đó. Khi RustO trả lỗi, thử Ocrs. Không nhận diện ra chữ không đồng nghĩa lỗi engine.
- tiled + refine dùng chung. Cắt sát nét chữ trên ảnh gốc, giữ các dấu tách rời, lọc khối màu nhỏ. merge_lines chỉ gộp những khung đã chọn, chồng dọc ít nhất 2/3 chiều cao lớn và cách ngang tối đa 2/3 chiều cao nhỏ. mosaic tính trung bình BGR, giữ alpha; mức 0 dùng blur mịn.

### SS102RING · Chặn hiện lại nét chữ

- Manual chỉ vẽ viền tròn trong suốt ở con trỏ. Ink.paint bỏ qua mọi pixel đã che bằng mask chữ nhật, kể cả giao một phần. Preview dùng Review.masked, khi dựng lại dùng danh sách vùng vừa áp. finish_erase bỏ nét bị che toàn bộ để tránh tạo bước hoàn tác rỗng.

### SS102ERASER · Auto / Tự xóa

- Mỗi phiên Review bắt đầu Auto; M chuyển chế độ. Khi đứng ngoài vùng chụp không đủ chỗ hoặc khung chụp chiếm ≥90% mỗi chiều màn hình, layout đặt cụm giữa đáy. Tab đổi vị trí, kéo hướng dẫn hoặc tay nắm để đổi tâm, giới hạn theo active_mon_local. Thanh vẫn hiện khi ẩn gợi ý. Hit-test cụm trước thao tác chỉnh ảnh. Chỉ vẽ vào back_dib, không ghi điều khiển vào full_dib.
- Manual dùng Tool.stroke theo đường rê và các khung OCR chạm bán kính 10 DIP. Ưu tiên cả từ chạm cọ; khi không có khung thì dò Solo cục bộ. extract lấy trung vị biên trên và dưới, kiểm tra nền phẳng, tỉ lệ nét, bão hòa và Glyph cho khung gần vuông. Dải nét chỉ dùng để kiểm tra chữ chưa bị che. Không chạy Windows OCR.
- SS102PARITY: chuột phải tạm kích hoạt cọ, không đổi tool.manual. Chỉ nhả đúng nút mới chốt; mất capture huỷ pending. Review::render_masks dùng lại ảnh gốc cho preview và commit, gộp brush_words và phần nối với Auto nếu bật Liền khối, dùng chung mask Mịn hoặc Pixel. Ctrl+Z bỏ toàn bộ một lượt rê. Chờ ảnh từ worker trước khi dùng Manual. Không đổi model hay cơ chế quét Auto. Trường hợp từ dính thành khung dài có thể xóa cả cụm; icon đơn sắc giống chữ vẫn có thể nhầm.

### SS102SOLO · Ký tự đứng riêng

- Review.retry giữ ưu tiên repairs khi chạm vùng cũ. Nếu không có phần quét bù và không giao word/mask, thử solo::find trên vùng nhỏ 5–144 × 8–80 px từ ảnh gốc. Khi nhận ảnh OCR, Review.detected xử lý lại thao tác đang đợi. Không chạy thêm mạng trên toàn ảnh hoặc can thiệp Smart Select.
- Màu nền lấy từ trung vị biên, phân đoạn bằng độ tương phản cột, loại cụm màu đậm/đối xứng dạng khung. Tối đa 10 ứng viên, 16×16 + tỉ lệ. Lớp số có thêm ngưỡng thử. Kết quả là khung xem trước/lưu trong Sweep.extra, không xuất chuỗi. Chữ liền nét, dấu nhỏ, icon dạng chữ và ảnh nền phức tạp có thể gây lỗi. Shift + kéo vẫn che cưỡng bức.

### SS102RESWEEP · Quét bù theo vùng đã che

- Review.masked lưu các hình chữ nhật thật sau merge_lines, vùng vẽ tay và phần quét bù đã áp. Không lấy ô kéo cũ làm mốc. Chạm vùng đã mờ khi chưa bật cọ khóa nhận dạng lắc cho đến khi nhả.
- Review.repairs tìm nét trong ảnh gốc ở bên trái/phải mốc, trong phần giao theo chiều dọc với ô mới. Chỉ xét dải cao 3–96 px; dừng ở vùng đã che, khung OCR lân cận hoặc khoảng trống, giới hạn ngang bốn lần chiều cao. Loại vùng có độ lệch màu trung bình lớn. Đây là phép dò tương phản, không gọi lại model, không bảo đảm phân biệt mọi icon đơn sắc.
- paint_review làm mờ thử ngay trên back buffer. Nhả chuột lưu phần bổ sung vào Sweep.extra cùng lần kéo thường. Sau Ctrl+Z dựng lại từ ảnh gốc và cập nhật danh sách mốc. Mất capture chỉ bỏ preview. Shift và cọ tròn tiếp tục che nguyên vùng theo yêu cầu thủ công.

### SS102SWEEP · Smart Sweep Hybrid

- Chỉ trong Review khi ảnh đã đóng băng. Drag trong src/capture_overlay/smart_sweep.rs ghi trạng thái riêng mỗi lần nhấn trái bên trong vùng chụp. Shift lúc nhấn khóa chế độ che nguyên hình chữ nhật. Thao tác thường vẫn chỉ chọn các khung OCR giao vùng kéo.
- Cọ kích hoạt khi đi 4 chặng ngang đổi chiều 3 lần (hai vòng qua lại), mỗi chặng ≥14 DIP và ≥60% biên độ tính đến lúc đó, trong 110–850 ms tính từ nhấn. Biên độ ngang >72 DIP, lệch dọc >10 DIP, quá hạn hoặc ra ngoài khi chưa bật cọ sẽ khóa kéo thường đến khi nhả. Không kích hoạt mới lúc nhả. Không có hook chuột toàn hệ thống.
- Brush bám chiều cao khung chữ cùng dòng gần nhất (≤96 DIP); nếu không có thì lấy dải 20 DIP. Dò tương phản hai mép ngang trong bản gốc để tránh cắt nét; giới hạn nửa chiều cao dòng mỗi bên. Đây là che nguyên dải xem trước, không loại icon bên trong. Shift che nguyên vùng cam. Cả hai đều cắt theo vùng chụp và không tham gia merge_lines.
- Khi nhả, lưu một Sweep, dựng lại từ source, áp mọi vùng cũ theo chế độ Mịn/pixel. Ctrl+Z bỏ lần quét cuối. Mất capture / WM_CANCELMODE bỏ thao tác đang kéo. Enter khi có vùng đã che, Esc hủy. Khi OCR trả lỗi vẫn chuyển ảnh gốc về Review để có thể che tay. Nếu đang đợi OCR, các vùng đã thả được áp khi nhận kết quả. Không đổi Smart Select hoặc cơ chế nhận dạng.

### SS102GLYPHVI · Bộ lọc mới của Auto

- Giữ detector Tiny và thay trọng số Glyph bằng bản huấn luyện chữ Việt đủ tổ hợp dấu. isolated_glyphs kiểm tra màu trung bình của vùng thay vì loại ngay khi có viền màu do hiển thị chữ. Không coi dấu phía trên là icon. Sau khi Glyph chấp nhận, word_envelope dò thân chữ hẹp liền kề rồi dò dấu trên/dưới với giới hạn theo chiều cao. Chỉ xử lý ứng viên chưa được che ở tâm; không bảo đảm bắt được mọi chữ trên nền phức tạp.
- Không đổi cơ chế Review, Smart Select, hoàn tác hay hai lựa chọn OCR thủ công. Chưa có cử chỉ lắc chuột.

### SS102GLYPH · Auto Tiny + Glyph

- Auto giữ detector Tiny. Trong refine, mạng phân loại Glyph kiểm tra cụm nhiều nét gần vuông trong khung rộng (ví dụ loa). Sau recover_edges và recover_stems, isolated_glyphs duyệt thành phần tương phản chưa che trên độ phân giải gốc, lấy mẫu 12×12 và tỷ lệ khung. Chỉ bổ sung dự đoán mạnh, tính thêm dấu rời phía trên. Không giải mã chuỗi, không thêm DLL, không thay đổi Tiny/VI Synth thủ công.
- Bộ lọc ưu tiên UI tương phản rõ, giới hạn cao 8–34 px, tối đa 2048 ứng viên qua lọc hình học mỗi ảnh. Dễ sót nét nhạt, font lạ, ảnh nhiều chi tiết hoặc nhầm icon hình chữ. Xem assets/OCR_MODELS.md và docs/OCR_BENCHMARK.md.

### SS102EDGE · Bổ sung cho SS102PRECISION

- Auto: sau ghép ô, recover_edges xét dải 12 px ở hai mép trên/dưới của ảnh thật, gom nét tương phản chạm mép trên nền ổn định, bỏ vùng đã có khung và cụm quá sặc sỡ hoặc đặc. Không áp dụng lên đường nối ô. Không phục dựng nội dung bị cắt.
- recover_stems dùng chung lượt quét thưa để dò dấu / (một nét chéo mảnh, độ dốc ổn định) và số 1 (cho phép thiếu dòng lân cận nếu hình thân/móc đủ rõ). refine giữ chữ có dấu phẩy thấp. # vẫn qua bộ lọc short_text cũ. Không thay đổi Tiny hoặc VI Synth.
- Giới hạn: hình học không phân biệt chắc chắn nét chéo trang trí với dấu /, không bổ sung riêng cho mép trái/phải. Xem docs/OCR_BENCHMARK.md.

### SS102PRECISION · Auto

- Chỉ nhánh dò vị trí (n = None) trong refine dùng short_text: đo mật độ, nét rời và đối xứng theo hàng trên ảnh gốc để xét lại số đơn và từ ngắn; lọc thêm dấu ba chấm và icon dạng sóng.
- Sau ghép ô, nếu có khung chữ, recover_stems quét thưa mỗi 5 hàng tìm thân đứng có móc trái giống số 1 bị detector bỏ qua. Chỉ thêm gần dòng chữ đã phát hiện, tránh thanh dọc, không dùng khung mới làm mốc. Chưa đảm bảo với số đứng riêng không có dòng lân cận hoặc glyph bị cắt. Không đổi Tiny, VI Synth, điều kiện fallback hay cách nối khối.

### SS102AUTO · Thay thế SS102DUAL

- OcrEngine::Auto ưu tiên TextDetector::run + refine, không tải recognizer khi có vùng chữ. Nếu trống thử VI Synth, lỗi khởi tạo dò vị trí thử Tiny. Tiny và VI Synth dùng read_words, chung detector và chia ô. VI Synth giải nén vi.pack vào TempDir, khi lỗi dùng Tiny. Không gửi ảnh ra mạng.
- OcrEngine trong Registry (0 Auto, 1 Tiny, 2 ViSynth) và ocr_engine trong JSON. Khi thiếu giá trị mới, OcrTiny/ocr_tiny cũ true → Tiny, false → ViSynth. Cài mới mặc định Auto. Người đã chọn Tiny cần bấm Auto để dùng đường nhanh.
- Hình hướng dẫn: giới hạn 360 DIP, không phóng quá 513 × 95 px, thu nhỏ bằng Lanczos3 và cache một kích thước. src/text_blur/benchmark.rs kiểm tra 5 PNG tham chiếu cục bộ qua SS_OCR_SAMPLES.

## SS Workspace

**SSWORK107** — Repo phát triển: `%USERPROFILE%/Dropbox/ALL MY SOFTWARE/Win-PrintScreen-Enhance`. Bản GitHub đã phát hành: `dist/`; bản chưa phát hành: `dist/test/<build>/`. Cargo và dữ liệu kiểm thử ở ngoài Dropbox.

- Đọc `../DROPBOX_SYNC_WARNING.md` trước thao tác trong Dropbox. Chỉ đồng bộ code, tài liệu, Git. Không tạo target trong repo. Dùng 2Context project `Win-PrintScreen-Enhance` (alias `SmartSnip`).
- Sau khi build thành công với `$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA "SmartSnip-build/target"`, dùng PowerShell tại gốc repo. Không ghi đè bản cũ. Nếu dist chưa được bỏ qua thì dừng để kiểm tra dữ liệu trước khi gắn cờ.
```powershell
$ErrorActionPreference = 'Stop'
if ((Get-Content -LiteralPath dist -Stream com.dropbox.ignored).Trim() -ne '1') { throw 'Check dist' }
$build = Get-Date -Format 'yyyyMMdd-HHmmss'
foreach ($dir in 'dist/test', "dist/test/$build") {
    if (!(Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Path $dir | Out-Null }
    Set-Content -LiteralPath $dir -Stream com.dropbox.ignored -Value 1
    if ((Get-Content -LiteralPath $dir -Stream com.dropbox.ignored).Trim() -ne '1') { throw $dir }
}
$file = 'WinPrintScreenEnhance.exe'
$out = "dist/test/$build"
if (Test-Path "$out/$file") { throw 'Build exists' }
Copy-Item "$env:CARGO_TARGET_DIR/release/$file" "$out/$file"
"$((Get-FileHash "$out/$file").Hash.ToLower())  $file" | Set-Content "$out/SHA256SUMS.txt" -Encoding ascii
```
- Chỉ cập nhật dist gốc sau khi GitHub Latest phát hành, tải lại EXE và SHA256SUMS.txt, kiểm phiên bản và hash trùng GitHub, lưu bản cũ vào dist/archive. Không tự tắt app. GitHub Actions chạy ở runner riêng.
- Kiểm tra quyền bằng `git push --dry-run origin main`. Chỉ push thật khi được yêu cầu. Không dùng đường dẫn cũ trong lịch sử bàn giao.
