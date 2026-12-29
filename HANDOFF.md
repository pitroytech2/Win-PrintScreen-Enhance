# Bàn giao SmartSnip

**Đang giữ:** SmartSnip, phát hành v1.1.1, đang chờ GitHub Actions trên `main`.
**Trạng thái 29/12/2026:** Pitroy đã yêu cầu phát hành v1.1.1; bản công khai lúc này vẫn là v1.1.0. Gồm thanh làm mờ mới (SSBLUR): tách mờ chữ và mờ ảnh, làm mờ ảnh bằng Khung hoặc Cọ, nút OK, tooltip, chữ Việt – Anh thống nhất; nút Snipping Tool gọn hơn; hai thanh căn giữa theo vùng chọn, không tính nút Snipping Tool. Đã kiểm: 150 test đạt, 30 bỏ qua mặc định; ảnh vẽ thử đúng; đã soát mã độc lập thanh và cọ, sửa cả 6 điểm. Chưa kiểm: nhấn OK và Snipping Tool ở bước làm mờ trên app thật, các giao diện macOS, Linux, Huawei.
**Mốc:** nhánh main, commit phát hành `1cc5be2` (mã nguồn ở `70b8e85`), đã push. Tag `v1.1.1` chưa kiểm là đã có. Sau đó chỉ có commit bàn giao này, chưa push. Không còn file mã nào chưa commit. `dist/` gốc trên máy vẫn là bản cũ, Pitroy dùng tính năng cập nhật nên không thay. `tools/__pycache__/` có từ trước, không commit.
**Bước kế tiếp:** Khi build của `main` đạt, gắn tag `v1.1.1` rồi kiểm bản phát hành có đủ EXE và mã kiểm tra.
**Kiểm lại:** `$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'SmartSnip-build\target'; cargo test --locked --offline --quiet` phải thấy 150 passed, 0 failed, 30 ignored.
**Đã thử mà hỏng:** Test giả định máy không có quyền Admin thì hỏng trên GitHub Actions. Luôn push `main`, đợi build đạt rồi mới gắn tag.
**Chờ Pitroy:** không. Đã chốt: tên nút để dài, không thu còn icon; hai nút Bỏ mờ không đụng vùng của nhau; không làm phím số đổi công cụ; changelog và tên commit chỉ ghi chung chung, không giải thích cơ chế.

## Lịch sử kiểm thử trước v1.0.8

**SSC5OK · SSC5PHOTO · 23/12/2026** — Pitroy xác nhận bản thử ổn. Repo Dropbox Win-PrintScreen-Enhance, main, commit tính năng d363923 sau e167007. [Smart Window Capture](docs/WINDOW_PHOTO.md) gồm cả file mới `src/capture_overlay/photo.rs`. Bản thử v1.0.7 `dist/test/SS-WINDOW-PHOTO-20261223-032720/WinPrintScreenEnhance.exe` (13.434.368 byte); đã đối chiếu SHA-256 với SHA256SUMS.txt. Không phải EXE GitHub cùng phiên bản.

Kết quả lượt build trước: debug/release mỗi lượt 93 đạt, 25 bỏ qua mặc định; WGC ngoài màn hình/bị che, ghép + mặt nạ giả lập, stress 500, Vision Lab 264/264 khớp, 8/8 hash render khớp. Đã commit mã nguồn tại d363923, đối chiếu tag GitHub v1.0.7 (2ffacf4). Changelog đã được duyệt và phát hành ở mốc SS108PUBLIC. Không suy ra đã thử từng ca DPI hỗn hợp, OCR thu nhỏ hay GPU chậm từ phản hồi chung. C4 và phần còn lại của C5 chưa hoàn tất. Không tự commit, push, phát hành hoặc thay dist gốc.

Tra cứu: dùng `SSC5OK` ở 2Context (Win-PrintScreen-Enhance) và Context Mode. Bảy tài liệu: HANDOFF, ROADMAP, ARCHITECTURE, docs/WINDOW_PHOTO, DEPENDENCY_MAP, FEATURE_MAP, UI_FLOW_STATE_GRAPH.

## Lịch sử các mốc trước

**SSFOLLOW107** — main e167007. Build thử dist/test/SS-VIDEO-FOLLOW-20261223-003111 v1.0.7, chưa public. [Hành vi, số đo, hướng dẫn thử](docs/VIDEO_FOLLOW.md). Nhấp WindowFrame → WGC; kéo → BitBlt. Release 91 đạt, 25 bỏ qua lượt thường; đã chạy riêng fixture cửa sổ, stress 500, encoder, core_bench và Vision Lab v55 (264 kết quả không đổi). Test ban đầu bị treo khi thiếu PCM và khi đóng WGC cùng luồng UI; đã sửa fixture và chạy lại thành công. Log ngoài Dropbox: %LOCALAPPDATA%/SmartSnip-build/CORE-63563f7. Chờ Pitroy thử DPI, tiếng thật, lưu/Trim; không tự public.

**SSCORE-C3** — main 63563f7, v1.0.7 local dist/test/C3-20261223-001504. Chuyển VideoRequest tới recorder; vẫn quay cố định. C2 → C3 release 87 → 89 đạt, 23 bỏ qua lượt thường; stress 500 mỗi bản, Vision Lab v55 88 × 3 trùng boxes/merged. Benchmark core_bench 12 lượt xen kẽ mỗi bản CPU 4, 8 ca trùng chữ ký pixel cuối, trung vị p95 -6,3% đến +2,7%. Log %LOCALAPPDATA%/SmartSnip-build/CORE-721f7e1. Chưa đo video thật hay giao diện ngoài fixture. Chờ Pitroy thử trước SS-VIDEO-FOLLOW; không dùng HWND cũ nếu chưa xác thực.

**SSCORE-C2** — main C0 89e9811, C1 df33863, C2 721f7e1. v1.0.7 thử: dist/test/C2-20261222-234821. 84 → 87 test đạt (23 bỏ qua ở lượt thường); stress 500/500 mỗi bản. Vision Lab smart5/v55 88 ảnh × 3 engine: boxes/merged giống nhau, không đo độ đúng mới. core_bench release tổng hợp, 8 khung/scale/số lượng, chữ ký pixel cuối trùng. 6 lượt tự do p95 render -1,8 đến +9,8%; đo lại 12 lượt xen kẽ mỗi bản cố định CPU 4, 100 mẫu/ca/lượt sau 5 warmup: trung vị p95 render -5,5 đến +2,3%, 4K 150% 20 đối tượng 2,763 → 2,827 ms. Không phải độ trễ GUI. Log ngoài Dropbox: %LOCALAPPDATA%/SmartSnip-build/CORE-bc47016. Chờ Pitroy thử GUI, DPI, IME và video; không bắt đầu C3 hoặc push.

**SSCORE-MAP** — main bc47016 · v1.0.7. [Bản đồ](docs/DEPENDENCY_MAP.md): 24 file Rust trong src, 55 cặp file → module dạng crate::, 9 hợp đồng dự kiến. Nhấp đơn mất khóa cửa sổ trước khi chuyển RECT sang recorder. [Roadmap](ROADMAP.md#ss-core) chờ Pitroy duyệt C0–C2; C3 giữ hành vi, SS-VIDEO-FOLLOW riêng. Chỉ tài liệu, chưa chạy GUI, benchmark hoặc sửa Rust.

**SSCORE-DECISION** — main bc47016 · v1.0.7. Sau $gai và $frp, đã đối chiếu Alacritty, Lapce, COSMIC Files, Zed. Chốt đề xuất: một package/binary, module theo tính năng; thử capture_overlay/geometry.rs cho apply_annot_rect_resize sau test đối chiếu, giữ Win32 ngoài phép tính. Chưa đổi crate, thuật toán hay lịch sử undo; chờ Pitroy duyệt. $cai không có slot khả dụng, không phải mọi tài khoản đều hết quota. Chưa build hoặc benchmark.

**SSCORE-RESEARCH** — main bc47016 · v1.0.7. Đối chiếu Cargo, Rust Reference, iced và Win32: giữ một package, chia module theo tính năng, tách logic thuần khỏi tác động Windows. Thử resize trước; chưa cần lib.rs/workspace. $cai hết hạn mức, cần nghiên cứu lại qua $cai trước triển khai theo yêu cầu Pitroy. Chưa sửa Rust, build hoặc đo hiệu năng.

**SSCORE-AUDIT** — Đánh giá trên main bc47016, chưa sửa Rust. 24 file src/*.rs (tính cả thư mục con), 39.035 dòng; capture_overlay.rs 7.876 dòng, hub_window.rs 5.938 dòng. Trong 30 commit gần nhất chạm src, hai file đổi lần lượt 14 và 15 lần. Đề xuất thử tách hình học resize ghi chú (apply_annot_rect_resize) sau test hiện trạng, rồi lịch sử đối tượng riêng với undo của EDIT; tách bố cục Settings theo tab ở đợt khác. Không tách crate hoặc đổi Win32 lúc này. Chưa benchmark tốc độ hay chạy app vì chỉ phân tích. Chờ Pitroy duyệt phạm vi.

**SSWORK107** — Repo phát triển: `%USERPROFILE%/Dropbox/ALL MY SOFTWARE/Win-PrintScreen-Enhance`. Bản GitHub đã phát hành: `dist/`; bản chưa phát hành: `dist/test/<build>/`. Cargo và dữ liệu kiểm thử ở ngoài Dropbox.

Mốc bc47016, tag v1.0.7 = 2ffacf4. Repo Dropbox đã có sẵn, không sao chép Git. Cả hai project 2Context trỏ cùng thư mục. Đã xác minh SHA-256 EXE và SHA256SUMS.txt v1.0.7 khớp GitHub, giữ v1.0.1 tại dist/archive/1.0.1 (file đang khóa đổi tên previous-running.exe), RC1/RC2 tại dist/test. Đã kiểm ADS bỏ qua Dropbox. Push dry-run qua tài khoản chủ repo đạt sau khi sửa lỗi 403 bằng helper Git cục bộ. Đã cập nhật 19 tài liệu gồm 11 README, kiểm tra git diff --check và cú pháp PowerShell. Context Mode chạy tại gốc Dropbox đã index 19 tài liệu; @2c và Context Mode tìm được SSWORK107. AGENTS.md tại cc/SmartSnip chỉ thêm chỉ dẫn chuyển nơi làm việc. Không build, chưa push thật, chưa chạy ứng dụng. Các mốc cũ bên dưới chỉ là lịch sử, thư mục releases cũ và repo cc không bị xóa. Bước tiếp: mở workspace Dropbox, áp dụng AGENTS.md.

**SS107PUBLIC · 22/12/2026** — Đã phát hành GitHub Latest v1.0.7 (tag 2ffacf4, gồm sửa số 8 RC2). CI main 51002905207 và tag 51002905250 đạt. Đã tải lại WinPrintScreenEnhance.exe từ GitHub: ProductVersion 1.0.7, 13.420.032 byte, SHA-256 4eaf1b13fba0253c5821d5b8416bb0bbf34927ea1ab235a3e1ab9e3b2b48ea43 khớp SHA256SUMS.txt và digest GitHub. Không dùng hash RC2 cục bộ. 84 test thường + 22 release. Không cài bản phát hành. Xem ROADMAP và docs/OCR_BENCHMARK.md. Các mốc RC dưới đây là lịch sử.

**SS107RC2** — 96a482f + diff local chưa commit. Sửa số 8 trắng trên nút màu, bản thử %LOCALAPPDATA%/SmartSnip-build/releases/1.0.7-rc2/WinPrintScreenEnhance.exe. 84 test thường + 22 release đạt, git diff --check sạch. Chưa chạy desktop. Tiếp: thử trên ảnh gốc chưa che chữ số phía trước, chưa public.

**SS107RC** — Sau bc74004, v1.0.7 thử cục bộ. Thêm ba lựa chọn sau chọn vùng, OCR V5.5 và bảo vệ icon khi dùng cọ. 84 test thường, 21 release bổ sung, 88 ảnh × 3 engine; xem docs/OCR_BENCHMARK.md. EXE %LOCALAPPDATA%/SmartSnip-build/releases/1.0.7-rc1/WinPrintScreenEnhance.exe SHA256 35B1DAA378308E115B18A6C532A2705DB3B4B8390EFDEAC35CA7EAEA94FD2268. Chưa thử GUI thật, chưa push/tag/public. Tiếp: kiểm tra cài đặt VI/EN, Tiny còn 3 điểm chạm khi tự động.

**SS106V55** — SmartSnip V5.5 thử cục bộ trên main bc74004 + diff. Cọ Tự xóa/chuột phải: bắt dấu ba chấm đen trên nền trắng khi rê lệch tâm, không đổi Auto. Test 143 vị trí: 99 → 143 đạt. 83 test thường + v54_toolbar_and_dots đạt; chưa thử desktop, chưa chạy lại toàn bộ benchmark. Xem docs/OCR_BENCHMARK.md và ROADMAP.md. EXE %LOCALAPPDATA%/SmartSnip-build/releases/1.0.6-smart-v5.5/WinPrintScreenEnhance.exe SHA256 E8447B57354AC03F65A9727B7D741FC82529FEB9565D95129AD60602D8141056. Không ghi dist, không đổi phiên bản, chưa public.

**SS106V54** — bc74004 + diff local V5.4. Sửa icon chọn vùng nét đứt, cho cọ bắt dấu ba chấm. 83 test thường + 20 release bổ sung (đặt SS_V54_DIR=%LOCALAPPDATA%/SmartSnip-build/vision-lab/smart5/v54), git diff --check. 87 ảnh × 3 engine × 2 bản, xem docs/OCR_BENCHMARK. EXE %LOCALAPPDATA%/SmartSnip-build/releases/1.0.6-smart-v5.4/WinPrintScreenEnhance.exe SHA256 99A35FC5DA522207A101353101F85C2AB21DC1CCA903CF00B3A05314FF150AC9. Không chạy desktop, không đổi dist/version, chưa public. Tiếp: thử trực tiếp với dấu …, giữ Auto tránh menu; Tiny còn 18 điểm chạm icon.

**SS106V53** — bc74004 + diff local V5.3. VI Synth: số lẻ, tách từ, chống lấn; bảo vệ cờ khi quét lại. 82 test thường + 19 release bổ sung, git diff --check, Vision Lab 86 PNG (xem docs/OCR_BENCHMARK). EXE %LOCALAPPDATA%/SmartSnip-build/releases/1.0.6-smart-v5.3/WinPrintScreenEnhance.exe SHA256 3C82E38553E53B4199B1944CCE83E568F2A74371E3B635546BB392CFC4FF47E0. Chưa chạy desktop, không đổi phiên bản/dist, chưa public. Tiếp: thử VI Synth Liền khối trên desktop, kiểm tra điểm icon user-29 và khi nối dòng user-24/26.

**SS106V52** — bc74004 + diff local V5.2: bắt láng giềng lượt đầu cả ba engine, lọc icon gọn, không sửa cọ. 82 test thường + 16 release bổ sung (500 vòng), git diff --check; 85 PNG × 3 engine trước/sau xem docs/OCR_BENCHMARK. 293 lượt quét mô phỏng: VI Synth/Tiny trúng 261→269, lấn 48→48, Auto 293 và không lấn. EXE %LOCALAPPDATA%/SmartSnip-build/releases/1.0.6-smart-v5.2/WinPrintScreenEnhance.exe SHA256 0B3D0816E962EC66EA2F82CA8A03568325A7BB2600F3DBB665DBE84467100F5F. Chưa chạy desktop thật, không đổi phiên bản hoặc dist, chưa public. Tiếp: xem các hộp rộng và số lẻ ở hai engine đọc chữ, kiểm tra người dùng với VI Synth.

**SS106TY** — Chẩn đoán V5.1 bc74004 + diff local, không sửa engine. Từ button1.png gốc đặt theo hai khung mới (không coi ảnh đã mờ là đầu vào gốc), test riêng Review 3 lượt cùng vùng: Auto phủ tỷ ngay, Tiny và VI Synth bỏ lượt 1, repairs thêm lượt 2, lượt 3 giữ. Khung đầu refine thấy 26×31, runs=1, không đủ điều kiện giữ. Chưa xác nhận engine người dùng. Tiếp: thử kiểm tra khe kẹp giữa hai từ cùng dòng trên Tiny/VI Synth, giữ kiểm thử bảo vệ icon.

**SS106V51** — bc74004 + bản thử V5.1, cải thiện chữ trắng trên nút và từ cuối dòng. Xem docs/OCR_BENCHMARK.md. 81 test thường, 15 release bổ sung gồm 500 vòng overlay, Vision Lab 81 PNG. EXE %LOCALAPPDATA%/SmartSnip-build/releases/1.0.6-smart-v5.1/WinPrintScreenEnhance.exe SHA256 44EE11526BF91A8C2F3E70FDD2B1CC9387A1796E267782707ED6FE5CA24DC3EC. Không tăng phiên bản, không thay dist hoặc public. Chưa chạy desktop thật. Tiếp: thử thêm ảnh gốc với DPI và vùng cắt khác, xác minh cờ Mỹ khi quét lại và khi dùng cọ.

**SS106V5** — bc74004 + thay đổi cục bộ Smart OCR V5. Xem ARCHITECTURE và docs/OCR_BENCHMARK. 81 test thường, 14 release bổ sung (500 vòng overlay), Vision Lab 53+26 PNG đạt. Build thử %LOCALAPPDATA%/SmartSnip-build/releases/1.0.6-smart-v5/WinPrintScreenEnhance.exe (SHA256 9BE2E751969DB8933E36D53EDC0DFE5493D0784A9022FB15108A08829C6A7DFB). Không đổi phiên bản, dist, không public. Chưa chạy trên desktop thật. Tiếp: thử Auto trên ảnh chưa dùng tinh chỉnh, đặc biệt số 0 cạnh icon tròn, nhãn nhiều dấu và toolbar; rà lại 13 điểm chữ chưa phủ trên ảnh đã mờ trước khi cân nhắc nới lọc.

**SS106VISION** · WebHarness UC-03: bc74004 + test vision_lab_export, không sửa engine. 79 test thường đạt, 14 ignored; hai test release web_short_words và vision_lab_export đạt hai lượt. Grid sót 10/720 từ và 2/240 số, chạm 0/240 ký hiệu. Thử UI: “Đã gửi” phủ 113/242 pixel, sao/viền không chạm. Báo cáo cục bộ %LOCALAPPDATA%/SmartSnip-build/vision-lab/run2/report.html. Bước tiếp: kiểm tra nhãn trên nút với mẫu độc lập, chưa đo thao tác cọ.

**SS106PUBLIC · 21/12/2026** — Tag v1.0.6 = 95bec97, main = origin/main bc74004 (11 README + 2 SVG tải không ghim phiên bản, thêm SHA-256 và Bỏ mờ). GitHub Actions main và tag tại 95bec97 đạt. Đã kiểm tra Latest và tải lại EXE 13.386.752 byte, ProductVersion 1.0.6, SHA-256 42f3af3997324388f3fc77c853eef5fdad3693c13288df60ac518af28b6ae53d khớp GitHub và SHA256SUMS.txt. Bản build cục bộ riêng, không dùng hash của nó để kiểm tra gói GitHub. 79 test + 13 release, 500 vòng overlay đạt; git diff --check đạt. Chưa ký, chưa chạy app trên desktop và chưa kiểm thử cập nhật tại chỗ. Tiếp: kiểm tra UI hẹp, Bỏ mờ và hồi quy OCR trên ảnh mới. Tài liệu bàn giao giữ cục bộ. Các mốc phía dưới là lịch sử.

**SS105LABEL** — Nhãn Bỏ mờ / Unblur bên icon trên cả thanh OCR và Ghi chú nhanh. Bản cục bộ %LOCALAPPDATA%/SmartSnip-build/releases/1.0.5-smart-v4-label, có compare.html, code.diff, benchmark.csv. Không đổi phiên bản, không public. 79 test + 13 ignored release đạt; chưa xác minh trực quan trên desktop.

**SS105UNBLUR** — main fd4cfaa + V2/V3/V4 cục bộ. Không public. EXE thử %LOCALAPPDATA%/SmartSnip-build/releases/1.0.5-smart-v4/WinPrintScreenEnhance.exe. Đã thử 53 ảnh thật + 12 WebHarness, 78 thường và 13 ignored release, gồm 500 vòng overlay. SS_V4_POINTS gồm PNG 1208c237,b3cd4bb1,c8bf1059,aec0ba91 ngăn bằng dấu ;. Cần kiểm tra tương tác thực trên nhiều DPI, bộ ảnh mới độc lập, nhất là các dãy từ ngắn cạnh nhau và nút đơn sắc.

**SS105SMARTV3** — main fd4cfaa + thay đổi cục bộ V2/V3, chưa public. Bản thử %LOCALAPPDATA%/SmartSnip-build/releases/1.0.5-smart-v3/WinPrintScreenEnhance.exe. Cần mang theo src/text_blur/surface.rs và các tệp V2 chưa theo dõi. 75 test thường + 11 ignored release đạt gồm 500 vòng overlay. Đã thử 52 ảnh và 12 canvas, xem docs/OCR_BENCHMARK.md. Chưa thử chuột thật, tiếp: test DPI, nền chuyển sắc, chữ tối trên nút sáng, icon đơn sắc, các từ có dấu sát nhau.

**SS105BRUSHV2** — main fd4cfaa + Auto Hybrid V2 cục bộ. Bản thử riêng %LOCALAPPDATA%/SmartSnip-build/releases/1.0.5-smart-brush-v2/WinPrintScreenEnhance.exe, không publish. Lỗi không tạo nét trên chữ Tải nền xanh đã tái hiện trước khi sửa. 73 test thường + 10 ignored release đạt, gồm 500 vòng overlay. smart_brush_real_gaps: SS_BRUSH_IMAGES là chuỗi đường dẫn PNG cách nhau bằng dấu ; theo thứ tự ff3e9bf1,29c842c7,b17b2c84,2fe7dfb0,4a6c9f17. 10 tình huống × 2 nút, có dựng lại khối mờ từ ảnh đã che, có thử Auto thật trên ảnh mới. Chưa kiểm tra nhập chuột trực tiếp trên desktop. Tiếp: thử trên nhiều DPI, cạnh icon và nền ảnh phức tạp.

**SS105HYBRIDV2** — main fd4cfaa + thay đổi cục bộ, chưa phát hành. Bản thử 1.0.5: %LOCALAPPDATA%/SmartSnip-build/releases/1.0.5-hybrid-v2/WinPrintScreenEnhance.exe (13 277 184 byte). Auto dùng bộ lọc patch, VI Synth kiểm tra vùng khó, lọc biểu tượng. Không bỏ sót assets/patch.bin khi chuyển máy. 72 test thường + 9 ignored release đạt (gồm 500 vòng overlay); xem docs/OCR_BENCHMARK.md. Chưa chạy EXE trên dữ liệu thật. Tiếp: thử chọn Auto, kiểm tra mất chữ ở nhãn gạch dưới và nhầm icon vẽ tay/loa, đo chi phí tải VI Synth, thử ảnh mới độc lập trước khi phát hành.

**SS105VIRESEARCH** — fd4cfaa. Chỉ nghiên cứu ngoài repo tại %LOCALAPPDATA%/SmartSnip-build/vi105research, không sửa app. Segoe UI 13/16/20 px hai nền, 20 mẫu Việt x 6, đo phủ toàn bộ nét tương phản >=80, không phải đọc đúng. Auto 120/120, số 54/60, chạm ký hiệu 12/60. VI Synth 96/120, số 0/60, ký hiệu 0/60. Thử refine(None) cho một chữ cái ngoài ASCII: 120/120, 0/60 số, 0/60 ký hiệu. Cần test ảnh thật mới và icon trước khi sửa. bench.log, alt.log, accent.log là các lần chạy khác nhau; scratch đang ở biến thể cuối.

**SS105I18NDOC** — main = origin/main fd4cfaa. Đã đồng bộ 10 README với bản EN, chuyển VI sang văn phong tài liệu. Kiểm tra tệp liên kết nội bộ, ảnh, mục chính và git diff --check đạt. Chưa duyệt giao diện từng bản trên GitHub. Khi đổi phiên bản cần kiểm tra lại huy hiệu ở mọi ngôn ngữ. Không đổi EXE.

**SS105INTRO** — main b0b100e, README EN/VI và GitHub About cập nhật. Kiểm tra liên kết nội bộ, ảnh, git diff --check đạt. Không đổi EXE v1.0.5. Chưa đo đối chiếu tốc độ với Windows; cần benchmark trước khi công bố hệ số.

**SS105PUBLIC** — v1.0.5 public Latest, main và tag ec4979f. Guide OCR VI/EN 4 dòng, Ctrl+Shift+Z làm lại. 71 test + 8 release đạt (500 vòng overlay), CI main và tag thành công. Tải lại EXE từ GitHub, ProductVersion 1.0.5 và SHA256SUMS khớp. Chưa ký theo yêu cầu. Chưa thử trực tiếp cửa sổ hẹp; bước tiếp kiểm tra hướng dẫn VI/EN trên desktop. Tài liệu nội bộ giữ cục bộ.

**SS105GUIDE** — main d0821ef, bản thử 1.0.5-preview chưa phát hành. Đã thay ảnh OCR 775×225, VI hiện đầy đủ, EN chỉ hiện thanh công cụ. Cập nhật Cargo và CHANGELOG song ngữ. 71 test thường + 8 test release đạt, 500 vòng overlay; build release OK. Kiểm tra trực tiếp Cài đặt → OCR ở cả hai ngôn ngữ trước khi phát hành; badge README vẫn trỏ bản công khai 1.0.4.

**SS104TRAY** — main d0821ef, thử nội bộ 1.0.4-tray. Auto thu gọn, Manual mới hiện cỡ cọ; chuẩn hóa nhãn VI/EN và ngăn nút × trên thanh Ghi chú nhanh. Kiểm tra render ẩn VI/EN, 71 test thường + 8 test release đạt (500 chu kỳ); build release OK. Chưa chạy trên desktop thật; thử phím M, chuột phải, kéo thanh sát mép và kiểm tra đa DPI.

**SS104BLUR5** — main d0821ef, bản thử 1.0.4-blur5 chưa phát hành. Đồng bộ thanh sau chụp, tăng lên 5 mức và cho cọ kế thừa mức Auto. 70 test thường + 8 test release riêng đạt (500 chu kỳ overlay); build release OK. Đã kiểm tra ảnh render 150%; tiếp theo thử trực tiếp chuyển Auto → cọ, Ctrl+Z và kéo thanh ở nhiều DPI.

**SS104THREE** — main d0821ef, preview %LOCALAPPDATA%/SmartSnip-build/releases/1.0.4-three-bars/WinPrintScreenEnhance.exe. Win11 Fluent: OCR | Ghi chú nhanh | Snipping Tool; OCR thu gọn còn hai icon, ghi chú thu gọn giữ chữ. 68 test thường, 500 vòng ẩn release và diff check đạt. Đã xem bản vẽ DIB giả lập; chưa thử thao tác desktop, cần kiểm tra DPI, kéo cụm và chuyển chế độ. Chưa commit/public.

**SS104ICONS** — main d0821ef, local v1.0.4-icons. OCR Auto dùng cùng nền pixel và glyph trước/sau chụp; đổi icon ghi chú sang bong bóng đuôi trái; nút màu dùng vòng viền theo màu, không đổi bố cục, chỉ báo hoặc thao tác. 68 test thường đạt, git diff --check sạch, build %LOCALAPPDATA%/SmartSnip-build/releases/1.0.4-icons/WinPrintScreenEnhance.exe. Chưa mở UI thật; xem ở DPI 100/150% và giao diện sáng/tối. Chưa commit/public.

**SS104PUBLIC · 21/12/2026** — v1.0.4 public Latest, main = origin/main = d0821ef. Đã bỏ diagnostics.rs, lifecycle.log và observer khỏi bản phát hành. Những mục SS104P0/SS104GATE/SS104TRACE/SS104FLOW bên dưới là lịch sử Preview, không phải hướng dẫn cho bản public. Preview: 14/14 lượt hoàn tất trong hơn 9 giờ, không có lỗi ghi nhận. Release: 67 test thường + 7 OCR + stress 500/500, CI main/tag đạt, SHA256 EXE khớp 6f6b329a6a26b4253d345eac44033c8cd6a2f81ac2e370889ee563f71c9fcc91. Không tự thay app đang chạy. Nếu lỗi tái diễn, kiểm tra đúng đường dẫn bản chạy và PCA/WER trước; log cũ chỉ của Preview. Nhánh codex/preview-1.0.4-local chứa lịch sử riêng, không đẩy lên GitHub.

## SS104P0 · ĐỌC TRƯỚC — tự tắt sau chụp, đang theo dõi

**Chưa xác nhận hết lỗi.** Đọc [quy trình điều tra](docs/CRASH_TRIAGE.md) và [P0](ROADMAP.md) trước mọi mục SS103. Context Mode: SS104P0, SS104TRIAGE, SS104LIFE, SS104FLOW. Nếu chỉ mục cũ, ưu tiên file trong workspace và git status.

17:52:23 ngày 20/12/2026 (UTC+7): v1.0.4 Preview chạy từ 17:48:35, PID chính 49452, observer 78000 đang chờ đúng PID. Lần chụp thực 17:52:48–17:52:50 đã qua toast_return, file_ready, worker_end rồi children_destroyed và hub.overlay_finished. Lúc 17:53:50 cả hai PID vẫn chạy. Một lần thành công không đủ đóng P0. Đây là ảnh chụp trạng thái, không dùng PID cố định. Lần tới đọc lại log trước khi mở hoặc build gì. Không tự đóng app, không tự chạy lại, không ghi đè bản đang thử. Nếu người dùng báo “lại tự tắt”, tìm exit target, so PID, giờ và đường dẫn PCA; báo kết quả trước khi sửa.

**SS104LOCAL** — Code và src/diagnostics.rs đã commit local tại 03cb5df. Không phát hành, đổi phiên bản hay đẩy Git khi chưa có xác nhận. Mốc SS103NEXT bên dưới là lịch sử, không bắt đầu bằng lỗi Telex.

**SS104PREVIEW** — mốc gốc 2d33874 → 03cb5df, bản public vẫn là 1.0.3. Bản thử 1.0.4 tại %LOCALAPPDATA%/SmartSnip-build/releases/1.0.4-preview/WinPrintScreenEnhance.exe (SHA256 6C08D426A87AB88938FCF2E3AFC4C07408B8A3B5C4EE0375C77B2155F8FD6158). Chưa push hoặc tạo tag.

20/12: Windows PCA có 4 lần EXE thoát bất thường sau ghi ảnh cache khoảng 2,12 giây (0xc0000409 / 0xc000041d). Chưa có stack hay PID xác nhận nguyên nhân. Tái hiện test đỏ ngay vòng đầu khi OverlaySession bị giải phóng trước WM_NCDESTROY. Đã đổi vòng đời, thêm lifecycle.log và observer riêng bản thử. 69 test thường, 7 OCR release, stress_overlay_close_500 release 500/500 (3,08 s) đạt; git diff --check sạch. Đã kiểm tra observer ghi log ở đường dẫn giả lập và test chờ process con trả mã 42. Chưa test desktop/clipboard/toast thực.

Tiếp: chờ người dùng thử chụp, ghi chú, OCR, thông báo, chờ > 3 giây sau chụp, xem %LOCALAPPDATA%/PitroyTech/WinPrintScreenEnhance/lifecycle.log. Phân biệt pid app / toast / observer. Chưa public cho tới khi được duyệt. Các mục dưới là mốc cũ.

**SS103PUBLIC** — main = v1.0.3 = 2d33874, đã public Latest. CI main/tag thành công, 66 + 7 test local đạt. EXE GitHub 13,105,152 bytes, ProductVersion 1.0.3, SHA256SUMS khớp. Chưa chạy overlay thật; thử DPI cao và đổi OCR ↔ sửa ảnh. Các ghi chú trước là lịch sử.

## SS103NEXT · Phiên tiếp theo

Đọc [kế hoạch](ROADMAP.md) → [kiến trúc](ARCHITECTURE.md) → mục tương ứng trong docs. Mã tìm Context Mode: SS103PLAN, SS-VI (gõ tiếng Việt), SS-NOTES (độ mượt), SS-CORE (tách logic Win32), SS-OCR (độ phủ dấu và icon). Nếu khác máy, đọc file trước vì chỉ mục là cục bộ.

**Bắt đầu:** tái hiện lỗi Telex với UniKey quyền thường ở cả hai đường vào ghi chú. Người dùng xác nhận nâng quyền UniKey giúp gõ được; chưa sửa gốc. Đo khung hình bản release trước khi refactor. Không coi số test đạt là kết quả benchmark độ mượt hay 99% OCR.

Lần cập nhật tài liệu sau phát hành chỉ sửa tài liệu cục bộ, chưa đổi code/tag. Không tự chạy trên dữ liệu thật, đổi quyền, commit hay phát hành.

## Lịch sử trước khi public v1.0.3

**SS103BAR** — main 93d0f02 → v1.0.3 local, chưa commit/push. Giữ thay đổi SS102DOCK, tách Smart Select, gộp thanh sửa ảnh Win11 Fluent, dùng chung icon, hướng dẫn mờ sau 5 giây. Changelog 2 ý. Nhớ đưa src/capture_overlay/toolbar.rs vào commit khi được yêu cầu. 66 test thường và 7 test release ignored đạt; git diff --check sạch. Build %LOCALAPPDATA%/SmartSnip-build/releases/1.0.3-preview/WinPrintScreenEnhance.exe xác nhận ProductVersion 1.0.3. Chưa chạy UI thật; thử tiếp DPI cao, kéo thanh, thu/mở ghi chú và vùng click sau khi hướng dẫn mờ.

**SS102DOCK** — main 93d0f02, giữ 1.0.2/changelog, chưa commit/push. Nút ảnh cuối thanh mở/thu Ghi chú nhanh cùng cụm, không bỏ Review; đồng bộ nhập Unicode và Ctrl+Z chữ → đối tượng. 64 test thường + 7 ignored release đạt, git diff --check sạch. %LOCALAPPDATA%/SmartSnip-build/releases/1.0.2-dock/WinPrintScreenEnhance.exe. Đã thử EDIT Win32 ẩn bằng EM_REPLACESEL, chưa chạy overlay thật. Thử tiếp UniKey/Telex/VNI, kéo thanh ở DPI cao và thu/mở khi đang sửa ghi chú, xuất ảnh.

**SS102NOTEPANEL** — main 93d0f02, giữ nguyên 1.0.2 và CHANGELOG, chưa commit/push. Thanh OCR gọn, icon vòng pixel, bút chì chốt OCR và mở Ghi chú nhanh canh phải. 62 test + 7 ignored release và git diff --check đạt. %LOCALAPPDATA%/SmartSnip-build/releases/1.0.2-notes/WinPrintScreenEnhance.exe ProductVersion 1.0.2. Chưa chạy UI thật; thử vẽ/ghi chú sau che và vị trí thanh trên màn hình nhỏ.

**SS102PUBLIC** — 2026-12-20 main và tag v1.0.2 = 93d0f02, đã public Latest. CI main 50591995030 và tag 50591994912 đạt. Local 60 test thường đạt, 7 ignored đã chạy release ở SS102SLIDER. Đã tải EXE GitHub 13080064 bytes, SHA256 2e80a396d8191f851965988bb4a0a1b387a4a25b2f3e82d18605b26c30cfa838 khớp SHA256SUMS.txt và digest, changelog song ngữ. Chưa chạy UI/autoupdate thật; bước tiếp thử trên Windows và cân nhắc cập nhật actions Node 20. Không dùng hash build local thay cho release GitHub.

**SS102NOTES** — main d45a01f. Đã rút gọn CHANGELOG.md song ngữ theo bản Pitroy sửa, đối chiếu lại nhánh lưu MP4 và Clipboard trong screen_recorder.rs. Chỉ sửa tài liệu, git diff --check đạt. Chờ duyệt trước khi phát hành, chưa kiểm thử UI trên máy thật.

**SS102SLIDER** — main d45a01f = v1.0.1 GitHub Latest. Đã chuẩn bị v1.0.2, chưa commit/push/tag/release. Chờ Pitroy duyệt CHANGELOG.md trước khi public. Diff bằng index tạm: 18 tệp đã theo dõi + 22 tệp mới trong assets/src/tools/docs. Không đưa AGENTS/HANDOFF/ARCHITECTURE cục bộ vào bản public. 60 test thường + 7 test ignored release đạt; git diff --check đạt. Bản thử %LOCALAPPDATA%/SmartSnip-build/releases/1.0.2-slider/WinPrintScreenEnhance.exe SHA256 4022B60A06B13536FDF8F24E4B5AF2078FF5921894F7B0742865794E8CF84543. Chưa chạy UI: thử thanh trượt và rê phải trên máy thật. Giữ dist.

**SS102GLOW** — main HEAD d45a01f, chưa commit. Hướng dẫn OCR VI/EN còn 4 dòng, Auto/cọ quét lần hai tăng độ mờ, thanh chụp có viền ngoài và quầng theo màu chọn. Bản thử %LOCALAPPDATA%/SmartSnip-build/releases/1.0.2-glow/WinPrintScreenEnhance.exe SHA256 6C55C021604C3C46BC5F675A369F7882AC287A40C1F7E2E4AA4C673983820B72. Giữ dist. 59 test thường và 7 ignored release đạt, build release và git diff --check đạt. Chưa chạy app: thử độ sáng trên nền sáng/tối và DPI khác nhau, kiểm tra rê phải lặp lại và Ctrl+Z.

**SS102PARITY** — main HEAD d45a01f, chưa commit. Manual và Auto dùng chung render_masks, giữ chuột phải để tẩy tạm thời. Đã cập nhật hướng dẫn VI/EN. Release %LOCALAPPDATA%/SmartSnip-build/releases/1.0.2-parity/WinPrintScreenEnhance.exe SHA256 43F17D7CA8CC3B10966C8D44FD5F205B071403BFE2A92874D77B9087814142F7, giữ dist. 57 test thường + 7 test ignored release đạt, git diff --check đạt. Chưa chạy UI thật: kiểm tra chuyển cọ khi thả nút, mất capture và độ mượt khi nhiều vùng ở 4K.

**SS102BRIDGE** — main HEAD d45a01f, 1.0.2 chưa commit. Tự xóa nối qua khe chữ cùng hàng (cả khi thiếu box OCR), kiểm tra lại từ ngắn, cập nhật hướng dẫn VI/EN. Bản thử %LOCALAPPDATA%/SmartSnip-build/releases/1.0.2-bridge/WinPrintScreenEnhance.exe SHA256 66042D941FB3149C410B2305D86988353F348AC7BFADC126CB0DAA97DDED9135. Không thay dist.
Kiểm tra: 56 test thường, 6 test ignored release, build release và git diff --check đạt. 5 vùng chữ sót trên ảnh 14 đều qua phép thử cọ. Chưa chạy UI thật: thử rê qua độ/và giữa các vùng Auto, kiểm tra Ctrl+Z, dòng sát nhau và icon đơn sắc sát chữ (có thể bị nối nhầm).

**SS102RING** — main HEAD d45a01f, 1.0.2 chưa commit. Con trỏ Manual chỉ còn vòng rỗng. Ink không ghi đè vùng đã blur/mosaic khi preview hoặc áp dụng. Bản thử %LOCALAPPDATA%/SmartSnip-build/releases/1.0.2-ring/WinPrintScreenEnhance.exe SHA256 91E38461DD24BC295739CEC46BC4809346187BB84426BB8E17E15BA3581C1ADB. Giữ dist.
- Build release, git diff --check, 54 unit + 5 ignored release đạt. Kiểm tra ảnh gốc mẫu 13, Auto trước Manual, Mịn và Pixel 8 không thay đổi vùng đã che. Chưa xác minh UI thật; thử thêm giao một phần với nhiều dòng, DPI khác.

**SS102ERASER** — main HEAD d45a01f, 1.0.2 chưa commit. Review thêm Auto/Tự xóa, cọ lọc nét chữ, thanh kéo được ở đáy màn hình, phím M và Tab. Thêm src/capture_overlay/eraser.rs khi commit. Bản thử %LOCALAPPDATA%/SmartSnip-build/releases/1.0.2-manual/WinPrintScreenEnhance.exe, 12.993.536 byte SHA256 4D953288F42EA8AEF4A3ECFE86F9C22163B30B6541A16D65740359A514EBA4B0. Không đổi dist.
- Build release, git diff --check, 53 unit và 5 ignored release đạt với 13 ảnh và bộ font. Xem docs/OCR_BENCHMARK.md. Chưa chạy app thật; bước tiếp thử chuyển mode, di chuyển cụm khi full app/full screen, DPI và nền phức tạp.

**SS102SOLO** — main HEAD d45a01f, 1.0.2 chưa commit. Review.retry chạy mạng Solo cho ô nhỏ không chạm từ hoặc vùng mờ. Hướng dẫn OCR VI/EN đã đổi. Thêm assets/solo.bin, src/text_blur/solo.rs, tools/{train_solo,solo_fixtures}.py khi commit. Bản thử %LOCALAPPDATA%/SmartSnip-build/releases/1.0.2-solo/WinPrintScreenEnhance.exe, 12.960.768 byte SHA256 000C9FAAE5664FDA491F269B5D929CF5BBB33D0BD57EC762258F8F6F3C6DB6FD. Giữ dist.
- 51 test đạt, thêm 4 ignored release đạt trên 12 PNG và bộ font tổng hợp (xem docs/OCR_BENCHMARK.md). Build release locked offline và git diff --check đạt. 7 đạt 18/18, 4 đạt 14/18. Chưa chạy UI thật hoặc tái hiện lần quét đầu trên ảnh chưa che. Bước tiếp: kiểm tra ảnh gốc bảng, số 4 và ký tự đặc biệt, nhiều DPI.

**SS102RESWEEP** — main HEAD d45a01f, 1.0.2 chưa commit. Review quét thường chạm vùng mờ để che bù chữ còn sót cùng dòng, preview trực tiếp, Ctrl+Z theo lần kéo. Hướng dẫn OCR VI/EN đã đổi. Bản thử %LOCALAPPDATA%/SmartSnip-build/releases/1.0.2-resweep/WinPrintScreenEnhance.exe, SHA256 E29EFB10D87C8ECDA5811FEB9ED2BAFB0AB1264B14E84C8108120027B4FDC801. Không ghi đè dist.
- 50 test đạt, thêm 3 test ignored release đạt trên 11 PNG, gồm trường hợp giả lập sót “về” trên ảnh gốc quét chạm bên trái/phải. Build release locked offline và git diff --check đạt. Chưa chạy UI thật. Thử tiếp nền ảnh phức tạp và icon đơn sắc liền chữ.

**SS102SWEEP** — main HEAD d45a01f, 1.0.2 chưa commit. Smart Sweep Hybrid trong Review: lắc ngang hai vòng ngay khi nhấn, cọ theo dòng, Shift + kéo che nguyên vùng, hướng dẫn OCR Việt/Anh. Khi commit nhớ src/capture_overlay/smart_sweep.rs và ocr_review.rs chưa track. Giữ dist. Bản thử %LOCALAPPDATA%/SmartSnip-build/releases/1.0.2-smart-sweep/WinPrintScreenEnhance.exe 12.762.112 byte, SHA256 9AC30CE747537B7DC7461597B77A6294770C1C741B7117A723D5232D46F58E7D.
- Cargo test locked offline: 48 đạt (gồm 1.280 đường kéo mô phỏng ở 4 DPI, cọ, che cưỡng bức, hoàn tác). Build release và 2 test ignored release riêng đạt trên 11 PNG (SS_STRICT_AUTO=1); git diff --check đạt. Không đổi detector hay model.
- Chưa chạy giao diện thật. Bước tiếp theo thử độ nhạy với chuột/touchpad, cuộn thẻ OCR ở màn hình nhỏ, đổi DPI, phím Shift, mất capture và Ctrl+Z khi OCR đang chạy.

**SS102GLYPHVI** — main HEAD d45a01f, 1.0.2 chưa commit. Glyph huấn luyện lại, đổi kiểm tra viền màu và dò dấu/thân chữ lân cận. Thêm src/text_blur/coverage.csv cùng các file chưa track của SS102GLYPH khi commit. Giữ dist. Bản mới %LOCALAPPDATA%/SmartSnip-build/releases/1.0.2-auto-glyph-vi/WinPrintScreenEnhance.exe, SHA256 3F1DB8CBD60F34CCD316D34B37D36C0CCFCE0A368CDE68072BAD83853018D3A0.
- 43 test đạt, 2 ignored chạy riêng release đạt (SS_STRICT_AUTO=1, 11 PNG). Build release locked offline và git diff --check đạt. Xem docs/OCR_BENCHMARK.md: 243/243 mẫu Việt ảnh gốc, 0/192 điểm icon toàn bộ. Chưa kiểm tra đầu ra đã làm mờ hoặc UI thực tế.
- Tiếp theo dùng ảnh độc lập, nền phức tạp và DPI khác. Hybrid chỉ là đề xuất: giữ chuột rồi lắc để xem trước nét cần che, nhả để áp dụng một lần hoàn tác; chưa bật cử chỉ.

**SS102VIMASK** — main HEAD d45a01f, benchmark Auto Glyph trên 2 ảnh mới; không đổi mã app, model hay EXE. Xem docs/OCR_BENCHMARK.md và CSV cục bộ. Ảnh gốc Auto che trọn 107/120 mẫu Việt có dấu, 110/120 sau nối khối, 22/22 Anh. Đã chạy harness release 5 lượt đo, git diff --check; không chạy lại unit test vì chỉ cập nhật tài liệu. Chưa kiểm chứng pixel sau blur. Tiếp theo giữ nguyên ảnh gốc làm mốc, kiểm tra khung bị mất ở detector hay refine trước khi sửa.

**SS102GLYPH** — main HEAD d45a01f, 1.0.2 chưa commit. Thử detector PP-OCRv6 Small/Medium, nhiều icon nhầm hơn nên giữ Tiny + bộ phân loại Glyph riêng cho Auto. Xem ARCHITECTURE.md, docs/OCR_BENCHMARK.md, assets/OCR_MODELS.md. Nhớ thêm assets/glyph.bin, src/text_blur/glyph.rs, tools/train_glyph.py khi commit. Bản thử %LOCALAPPDATA%/SmartSnip-build/releases/1.0.2-auto-glyph/WinPrintScreenEnhance.exe, 12.755.968 byte, SHA256 211D3D3D37EEF75D855CA1451AE17ED744FCB51CFC985A59D82433BB9A4FF665. Giữ nguyên dist.
- 42 test đạt, 2 ignored chạy riêng release đạt (SS_STRICT_AUTO=1, 9 PNG), build release locked offline và git diff --check đạt. 155/155 điểm chữ, 0/173 điểm icon. Tổng trung vị 2291,1 so với 2275,1 ms.
- Chưa chạy UI thật hay đánh giá độc lập. Tiếp theo thử ảnh gốc chưa che, nền ảnh phức tạp, icon dạng chữ, độ phủ dấu và pixel thực tế sau nối khối.

**SS102EDGE** — main HEAD d45a01f, 1.0.2 chưa commit. Auto thêm dò mép trên/dưới, dấu /, cải thiện số 1 và chữ kèm dấu phẩy. Xem ARCHITECTURE.md và docs/OCR_BENCHMARK.md. Bản mới %LOCALAPPDATA%/SmartSnip-build/releases/1.0.2-auto-edge/WinPrintScreenEnhance.exe, SHA256 01762624B0040B2733288DB99F1AD9CCD3F38FD8BE41E63B87760558DDFFF29A. Giữ nguyên dist.
- 41 test đạt, 2 ignored chạy riêng release đạt (SS_STRICT_AUTO=1, 8 PNG), build release locked offline và git diff --check đạt. 7 ảnh 134/134, 0/139 icon; tổng trung vị 1475 so với 1473 ms. Ảnh mới 9/9, 0/16 icon.
- Chưa chạy UI thật. Tiếp theo thử ảnh độc lập, mép trái/phải, nền phức tạp, icon nét chéo và vùng sau nối khối.

**SS102PRECISION** — main HEAD d45a01f, 1.0.2 chưa commit. Auto bổ sung short_text và recover_stems, không thay đổi engine khác. Xem ARCHITECTURE.md và docs/OCR_BENCHMARK.md. Bản mới %LOCALAPPDATA%/SmartSnip-build/releases/1.0.2-auto-precision/WinPrintScreenEnhance.exe, SHA256 454EF9E03C3C9E52A8434BBFDF6C98B5DB9F72AF327A9FF16B6EC5FB25A7002D. Không ghi đè dist.
- 40 test đạt, 2 ignored chạy riêng release đạt (SS_STRICT_AUTO=1, 7 PNG), build release locked offline và git diff --check đạt. 5 ảnh cũ 105/105, 0/124 icon, tổng trung vị 891,3 so với 900,1 ms. Chat bổ sung 22/22, 0/15 icon; bảng trắng 1/7.
- Chưa chạy UI thật. Tiếp theo kiểm tra ảnh độc lập, DPI, vùng sau nối khối, nét sát mép trên và dấu /; chưa xác minh số đơn trên nền phức tạp.

**SS102AUTOHAND · 20/12/2026** — main HEAD d45a01f, v1.0.2 chưa commit. %LOCALAPPDATA%/SmartSnip-build/releases/1.0.2-auto-vi/WinPrintScreenEnhance.exe · 12.659.712 byte, SHA256 F8F81EBEA992728F4CBBD5783941943169B18250BA9F9A7B349D4C9342F12029. Giữ nguyên dist. Đã kiểm tra nhị phân nhúng Tiny, VI Synth nén, ảnh hướng dẫn và không còn Ocrs.
- Xem SS102AUTO và docs/OCR_BENCHMARK.md. Auto mặc định cài mới; ai đang dùng Tiny cần chọn Auto. Thêm assets/vi-synth/ và src/text_blur/benchmark.rs khi commit. Hai ONNX cũ chưa track đã có bản lưu trong thư mục benchmark/ocrs/assets ngoài repo. Ảnh hướng dẫn gốc 513×95, không kéo giãn.
- 38 test đạt, 2 ignored đã chạy riêng release đạt. Build release locked offline, git diff --check đạt. Auto 104/105 điểm chữ, 0/124 icon bị chạm. Chưa chạy app thật, chưa xác minh trực quan DPI và Registry. Tiếp theo thử chữ số đơn, cụm từ ngắn, vị trí sát biên ô và độ trễ xem trước thực tế.


**SSVIBENCH · 20/12/2026** — main HEAD d45a01f, chỉ khảo sát và đo, không đổi mã hay EXE của SmartSnip. Đọc docs/OCR_BENCHMARK.md mục SSViSynth. Harness ngoài repo: %LOCALAPPDATA%/SmartSnip-build/benchmark/vi_compare, không đưa dữ liệu tham chiếu vào Git hoặc chỉ mục. 4 ảnh × 7 lượt sau khởi động mỗi cấu hình. Tiny nhanh hơn, VI Synth nén cho tiếng Việt tốt hơn nhưng bỏ sót “to”. Chưa tích hợp, không chạy app thật; nếu được giao triển khai cần phân biệt đọc chữ với che chữ và đo lại ở DPI khác.


**SS102DUALHAND · 20/12/2026** — main HEAD d45a01f, v1.0.2 chưa commit. Bản mới %LOCALAPPDATA%/SmartSnip-build/releases/1.0.2-dual-ocr/WinPrintScreenEnhance.exe SHA-256 CED60D8F827F19F2C6E4E8483DB8A5BB29F43A4137CCB8E4C2B7E14E13A6B98B. Đã xác nhận EXE chứa ảnh hướng dẫn và cả hai bộ mô hình. Giữ dist nguyên trạng.
- RustO Tiny mặc định, Ocrs tùy chọn. Xem SS102DUAL và docs/OCR_BENCHMARK.md. Thêm tab OCR, tùy chọn mịn/4/8/12/16, từng từ/liền khối, bật mặc định và hiện hướng dẫn. Khi commit cần thêm assets/ppocrv6-tiny, assets/ocr-guide.png, các tệp mới từ lượt trước và tài liệu.
- cargo test --locked --offline --quiet: 36 đạt, 1 ignored đã chạy riêng và đạt trên cả hai engine. Build release locked offline và git diff --check đạt. Không chạy app thật; chưa kiểm tra bằng mắt tab OCR ở nhiều DPI hay thay đổi Registry. Từ có dấu còn nhận dạng kém; kiểm tra lại trước khi gửi ảnh.


**SS102PIXEL · 20/12/2026** — main HEAD d45a01f, v1.0.2 chưa commit. Bản mới %LOCALAPPDATA%/SmartSnip-build/releases/1.0.2-pixel/WinPrintScreenEnhance.exe · SHA-256 B05948B05A347AE74E71C8816DD72C2E184898616AD6A4141181D96CBE818BEB. Giữ bản cũ, không đổi dist. Nút OCR pixel xám trước chọn màu, hướng dẫn theo theme ngoài ảnh, lọc icon + chia ô. Giữ Ocrs; RustO/PP-OCRv6 Tiny mới khảo sát, chưa benchmark.
- Test locked offline 31 đạt, 1 ignored đã chạy riêng với SS_BROWSER_FIXTURE là ảnh tham chiếu Firefox do người dùng cung cấp (không lưu ảnh trong repo). 24/31 điểm icon bị che trước sửa, sau sửa 0/31; 20 điểm nhãn kiểm tra sau sửa đều trúng. Không phải độ chính xác tổng quát. Build release và git diff --check đạt.
- Chưa chạy giao diện thật. Thử tiếp full screen (không chỗ thì ẩn hướng dẫn), DPI cao và chữ một ký tự, độ trễ ảnh 4K.


**SS102BLUR · 20/12/2026** — main HEAD d45a01f, v1.0.2 cục bộ chưa commit. OCR ngoại tuyến + thanh viền xanh, sửa lỗi video, mất capture, xác minh updater và rollback khi CreateProcessW lỗi. Đọc SS102ARCH. Khi commit nhớ cả src/capture_overlay/ocr_review.rs, src/text_blur.rs, hai ONNX và assets/OCR_MODELS.md.

- cargo test --locked --offline --quiet: 28/28 đạt, gồm OCR thật trên ảnh chữ GDI tổng hợp, vùng quét và hoàn tác, phục hồi MP4, digest và rollback tệp giả. git diff --check đạt. Build release locked offline thành công, PE GUI subsystem 2, FileVersion 1.0.2, 18.687.488 byte.
- %LOCALAPPDATA%/SmartSnip-build/releases/1.0.2/WinPrintScreenEnhance.exe · SHA-256 9583708417391D8CE5E7E6FB7042767C2C4D7C05733EEEED50FD054FDF22F1EE. Không đổi dist, chưa phát hành.
- Chưa chạy app trên desktop thật. Tiếp theo: thử cửa sổ chữ Việt nhỏ xen ảnh, nhiều DPI, Ctrl+Z, Esc, Enter và Clipboard trước/sau. Kiểm tra video hết dung lượng, mất chuột và cập nhật thật chỉ khi được phép. OCR làm mờ khung từ, có thể nhận thiếu hoặc nhầm; không phải cơ chế xóa dữ liệu bảo mật.

## Lịch sử

**SS101BASE · 20/12/2026** — main, HEAD d45a01f, v1.0.1. Ban đầu working tree sạch. Thêm AGENTS.md, ARCHITECTURE.md và HANDOFF.md theo mẫu Wakeup and Ping. Không đổi mã ứng dụng hay dist.

- PowerShell: cargo test --locked --offline --quiet đạt 22/22, không bỏ qua. Target: %LOCALAPPDATA%\SmartSnip-build\target. Chưa build release, chưa thử giao diện, phím thật, ghi màn hình thật hoặc updater.
- Ưu tiên đề xuất, chưa sửa: screen_recorder.rs bỏ qua kết quả write_mf_sample_bytes; khi lưu chính và đổi tên dự phòng cùng lỗi vẫn trả đường dẫn dự phòng. Trạng thái có thể báo đã copy dù clipboard tắt hoặc lỗi. Đây là kết quả đọc mã, chưa tái hiện trên máy.
- Nếu được giao sửa: test bằng thư mục tạm và lỗi I/O giả lập. Kiểm tra đường dẫn còn đọc được, giữ tệp gốc khi chuyển lỗi và chỉ báo thành công theo kết quả thực. Sau đó kiểm tra mất capture khi kéo và updater thiếu digest.
