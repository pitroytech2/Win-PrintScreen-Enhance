# SmartSnip · Kiểm thử và đo OCR

**SSWORK107** — Repo phát triển: `%USERPROFILE%/Dropbox/ALL MY SOFTWARE/Win-PrintScreen-Enhance`. Bản GitHub đã phát hành: `dist/`; bản chưa phát hành: `dist/test/<build>/`. Cargo và dữ liệu kiểm thử ở ngoài Dropbox.

**SS107PUBLIC · 22/12/2026** — GitHub v1.0.7 = 2ffacf4. 84 + 22 kiểm thử đạt. Trên 88 ảnh cũ, hộp Auto (Từng từ và Liền khối) không đổi sau sửa số 8. Kiểm thử riêng ảnh eight.png đạt 5/5. Không suy rộng sang chữ số khác.

**SS107RC2** — eight_on_button cần SS_VISION_DIR/eight.png bên cạnh bộ v55. Trên ảnh đã che một phần, 3 engine + cọ + chuột phải trước sửa 0/5, sau sửa 5/5 (Mịn, Liền khối); so pixel ngoài vùng nhãn nút gồm mũi tên và viền. Hộp Auto của 88 ảnh cũ không đổi.

**SS107RC** — V5.5 → 1.0.7. SS_VISION_DIR=%LOCALAPPDATA%/SmartSnip-build/vision-lab/smart5/v55; vision_lab_export với SS_VISION_ENGINE=auto/vi/tiny, SS_VISION_OUT là tệp mới. Đặt SS_RENDER_BOXES trỏ tới kết quả tương ứng rồi chạy brush_render_guard. 60 ảnh người dùng, 26 Lab, 2 khung dựng lại. Không đo phiên âm.
- Liền khối: Auto / VI Synth / Tiny phủ 1736 / 1720 / 1505 trên 1748 mục chữ và 480 / 480 / 0 trên 480 số. Chạm icon 0 / 0 / 3 trên 499, viền 0/24. Tiny trước sửa chạm 18 và phủ 1506; bỏ hộp nguyên thanh công cụ user-32 giảm một điểm chữ. Trung vị nhận diện trên 60 ảnh thực lần lượt 94 / 254 / 143 ms, một lượt mỗi engine.
- Mô phỏng Review::erase_at → finish_erase → apply, Liền khối, Pixel 4, bán kính 10 px, rê ±3 px tại điểm chữ/số, hoặc tâm hộp/tâm ảnh khi thiếu nhãn và kiểm tra thêm mũi tên. So với nguồn trên từng vùng đánh dấu. Trước sửa có 2/3/6 vùng chạm mỗi chế độ; sau sửa cả 3 engine không chạm 499 vùng icon và 24 viền mỗi chế độ. Ảnh xuất giống nhau giữa cọ và chuột phải. 79/76/76 ảnh có pixel đổi mỗi chế độ, phần còn lại không có thay đổi. Không thay thế thử GUI hoặc kiểm tra mọi vị trí.

**SS106V55** — V5.5 chỉ sửa cọ. Test v54_toolbar_and_dots cần SS_V54_DIR như V5.4 và thêm dots-light.png (ảnh mới). Chạy cargo test --locked --offline v54_toolbar -- --ignored. Cọ bán kính 10 px, x=771..781 và y=238..250: trước 99/143, sau 143/143 vị trí có vùng che phủ dấu … nền trắng. Giữ 4 điểm sáng/tối cũ và icon chọn vùng. Đo hình học nét cọ, không phải ảnh xuất hay tỉ lệ OCR. Số liệu ba engine bên dưới thuộc V5.4.

**SS106V54** — V5.3 → V5.4, SS_V54_DIR=%LOCALAPPDATA%/SmartSnip-build/vision-lab/smart5/v54. Vision Lab block-{auto,vi,tiny}.html dùng hộp merged cho cả hai bản. 59 ảnh người dùng + 26 Lab + 2 khung dựng lại. 1 lượt release mỗi bản và engine, chạy tuần tự. Đo độ phủ mục tiêu chứ không chấm phiên âm.
- Hai nhãn cũ user-24 (1196,1599), user-26 (1198,1601) nằm ở khoảng trắng giữa Tài và khoản, cả hai vẫn được nối. Dùng vùng icon thật [1125,1152) × [1586,1614) cho cả hai bản, không sửa truth cũ. Theo nhãn cũ VI Synth 3→2; theo nhãn đúng 1→0 (user-29). Cọ bắt 4/4 dấu … ảnh mới, dựa trên vùng nét, không tính là mục tiêu Auto.
- Liền khối Auto / VI Synth / Tiny: điểm chữ trên 59 ảnh 282/294, 272/294, 248/294; Lab 1452/1452, 1446/1452, 1256/1452; số đơn 480, 480, 0 trên 480; chạm icon /498: 0→0, 1→0, 20→18. Không chạm 24 viền, 484 ký hiệu. Không có mục đạt thành trượt cả hai kiểu hộp. Trung vị ms nhận diện trên 59 ảnh: 90→93,8; 225,8→221,5; 117,3→125,2. Không kết luận tăng tốc từ một lần chạy.

**SS106V53** — V5.2 → V5.3 VI Synth, vision_lab_export release, SS_VISION_ENGINE=vi. %LOCALAPPDATA%/SmartSnip-build/vision-lab/smart5/v53/{truth,base,try3}.json, report.html. 58 PNG người dùng (kể cả ảnh đã che, không suy đoán nội dung đã mất), 26 Lab và 2 khung dựng lại. Gate: 532 mục cải thiện, không hồi quy. Đo độ phủ, không chấm phiên âm.
- 53 ảnh cũ: Từng từ 224→247/271 điểm, chạm icon 4→1/425; Liền khối 226→249, chạm 6→3. Còn user-29 (241,58), thêm user-24 (1196,1599) và user-26 (1198,1601) khi nối. Số 7 user-16 đã phủ. Xem recognize, không dùng số read_words thô của mask_benchmark để kết luận về VI.
- vi_word_sweeps trên hai ảnh nhãn: 269→293/293 lượt có hộp trúng, lấn tâm từ khác 48→0. Lab: từ/nhãn 1420→1446/1452, số 0→480/480, giữ 480 ký hiệu. Giữ 24/24 viền toàn bộ bộ đo. Không có điểm bảo vệ mới bị chạm ở cả hai chế độ.
- vi_repeat_sweep_preserves_flag_pixels: button1.png gốc, Pixel 4, 3 lượt toàn ảnh mỗi chế độ. Trước sửa Liền khối lần 2 đổi 1390/1424/1390 pixel ba cờ Mỹ. Sau sửa 0 pixel thay đổi ở cả 5 cờ mỗi lượt. Chạy đồng thời kiểm thử nên không kết luận tốc độ.

**SS106V52** — V5.1 → V5.2 local (bc74004 + diff), chạy vision_lab_export release hai phiên bản với SS_VISION_ENGINE=vi/tiny/auto. Báo cáo %LOCALAPPDATA%/SmartSnip-build/vision-lab/smart5/neighbor/report-{vi,tiny,auto}.html. 57 ảnh người dùng + 26 Vision Lab + 2 khung dựng lại từ ảnh gốc. Không coi ảnh đã che là ảnh gốc. Từ “tỷ” đo trên tiêu đề gốc bằng first_sweep_neighbours, hai khung và ảnh sót chữ; ảnh mới thứ hai đã che từ nên chỉ đo icon. Cả 3 engine đều phủ ngay. Không có mục từng đạt chuyển thành trượt ở Từng từ hay Liền khối.
- 53 ảnh cũ (Từng từ): Auto 258→258/271, VI Synth 223→224, Tiny 222→223. Điểm bảo vệ chạm /425: Auto 0→0, VI Synth 8→4, Tiny 28→22. Liền khối: Auto 2→2, VI Synth 9→6, Tiny 29→24. Cặp ảnh nút 22/22 nhãn/chi tiết, không chạm 16 vùng icon và 8 viền sau sửa.
- Lab: 1.440 từ + 12 nhãn nút. Auto 1452→1452, VI Synth 1342→1420, Tiny 1177→1256. Chữ số đơn tách biệt: giữ 480/480 Auto, 0/480 ở hai chế độ đọc chữ; không có hàng xóm chữ để bù. Không chạm 480 ký hiệu, 12 viền và 12 sao.
- Đây là độ phủ hình học, không phải chất lượng phiên âm. Lượt đo chạy song song với kiểm thử nên không dùng để kết luận tốc độ.

**SS106V51** — So bản thử V5 → V5.1. 53 PNG cũ + 26 Vision Lab: hộp Auto giống hệt, vẫn 258/271 điểm, 0/425 điểm bảo vệ và 0/293 lấn từ. Trong 13 tâm chưa phủ, kiểm tra vùng 51×29 quanh tâm: 5 không có tương phản >55 so với trung vị; 8 còn lại nằm trên nền, gần chữ, dấu hoặc icon (gồm dấu +, biểu tượng commit). Không đổi nhãn gốc, không coi đó là 13 từ bị sót.
- Hai ảnh tỷ giá mới (một ảnh đã mờ, một gốc): so bằng Vision Lab %LOCALAPPDATA%/SmartSnip-build/vision-lab/smart5/buttons/comparebtn3.html. 17 nhãn/từ trên nút 12 → 17; 5 mô tả tiền tệ 1 → 5. Không chạm 10 vùng cờ 60×60, 6 icon, 8 viền (đo thêm đường cong). Chỉ đo vùng đánh dấu, không tính là hai giao diện độc lập. Không tái hiện việc làm mờ cờ Mỹ trên ảnh gốc ở V5 Auto. Test ignored button_labels_and_flags: SS_BUTTON_DIR chứa button0.png, button1.png. Cả 3 engine × 2 chế độ ghép kiểm tra chữ nút, cờ, icon; riêng Auto kiểm tra mô tả tiền tệ.
- ABBA trên 55 PNG, trung bình mỗi ảnh qua hai lượt Auto release, median / p95 / tổng: 92.9 ms / 792.9 ms / 10.11 s → 81.5 ms / 751.0 ms / 9.82 s. Không đo thời gian giao diện.

**SS106V5** — Bản thử local bc74004, so sánh Auto trước/sau bằng vision_lab_export release (đọc kích thước thật từ PNG và đối chiếu manifest). Vision Lab evaluate.mjs --gate đạt, 0 hồi quy. Lưu riêng %LOCALAPPDATA%/SmartSnip-build/vision-lab/smart5/checkrc.html và extra/checkrc.html, không đưa ảnh vào repo.
- 53 PNG người dùng: 257 → 258/271 điểm chữ (thêm Synth), 0 → 0/425 điểm bảo vệ; 50 ảnh dùng points.json cũ, 3 ảnh cuối đánh dấu lại theo mẫu, gồm nút, cờ, mũi tên. Thêm 9 hộp, không mất hộp. Không coi điểm trống/đã pixel hóa là bằng chứng sót chữ. Báo cáo chính gộp điểm chữ với 720 từ grid nên tách riêng khi đọc. 293 lượt quét không lấn tâm từ bên cạnh; nhóm vi 129/129 ở cả hai kiểu ghép.
- 12 grid gốc: từ 710 → 720/720, số 238 → 240/240, chạm 0/240 ký hiệu. Nút 5 → 6/6 (Đã gửi). 12 grid bổ sung Verdana, Times New Roman, Consolas, Segoe UI 14/17/20 px: 713 → 720/720, 238 → 240/240, ký hiệu chạm 2 → 0/240. Nút mới 3 → 6/6. Cả hai bộ không chạm 12 sao, 12 viền nút. Đây là độ phủ nét trên tập tinh chỉnh, không phải độ chính xác phiên âm hay đánh giá mù.
- ABBA release, 2 lần mỗi engine, trung bình mỗi ảnh rồi lấy median/p95 và tổng trên 53 PNG (chỉ recognize): 82.7/750.9 ms, 9.17 s → 77.7/744.4 ms, 9.11 s. Hộp giống từng lượt.

**SS106VISION** · WebHarness UC-03: chạy web-harness/vision-lab/smartsnip.ps1 -Repo <checkout> từ gốc WebHarness-General. Test ignored vision_lab_export đọc SS_VISION_DIR/truth.json, ghi SS_VISION_OUT mới; web_short_words giữ riêng 12 ảnh qua SS_WEB_FIXTURES. 2 lượt: 710/720 chữ, 238/240 số, 240/240 ký hiệu bảo vệ. PNG thứ 13 thử 6 nút: 5 nhãn đủ nét (“Đã gửi” 113/242), không chạm sao hay viền. Không đo độ chính xác đọc chuỗi.

**SS106PUBLIC · 21/12/2026** — 95bec97: trước phát hành chạy đạt 79 test thường, 13 test release bổ sung gồm 500 vòng overlay. Web: còn thiếu 10 mẫu chữ và 2 mẫu số, chạm 0 ký hiệu. Số liệu SS105LABEL là so sánh trước phát hành trên tập cố định, không phải cam kết cho mọi ảnh.

**SS105LABEL** — So trực tiếp module Auto tag v1.0.5 ec4979f và V4 có nhãn trên bộ SS105UNBLUR: điểm chữ 251 → 257/271, chạm bảo vệ 55 → 0/425, lấn 48 → 0/293, Web VI 663 → 710/720, số 235 → 238/240, ký hiệu chạm 35 → 0/240. Hộp V4 có nhãn giống V4 trước khi thêm nhãn trên 65 ảnh.

**SS105UNBLUR** — V3 so với bản thử V4. Tệp cục bộ %LOCALAPPDATA%/SmartSnip-build/hybrid105/v4bench/compare-v4.csv. 53 PNG do người dùng gửi, thêm 16 điểm bảo vệ trên ảnh 1c8688db (không tính chữ đã che). Hộp Auto lặp lại ổn định trong ABBAAB. 257/271 điểm chữ cả hai; 4 → 0/425 điểm chạm icon hoặc viền. 293 lượt quét ngang theo coverage.csv (v4_word_sweeps_do_not_hit_neighbour_centres), 10 → 0 lượt chạm tâm nhãn khác, không mất lượt. Phủ nét nhóm vi trên hai ảnh 129/129; Web 710/720 tiếng Việt, 238/240 số, 0/240 chạm ký hiệu cả hai. Trung vị/p95 Auto 91,6/768,1 → 89,0/749,1 ms; tổng trung vị 53 ảnh 9196,3 → 9213,3 ms. Không đo tổng thời gian hiển thị UI. Tập tinh chỉnh, không phải cam kết cho ảnh mới. Kết quả này đếm nhóm vi riêng; 243 ở báo cáo cũ gồm 120 vi và 123 extra.

**SS105SMARTV3** — V2 cục bộ SS105BRUSHV2 so với V3 (cùng v1.0.5). Báo cáo cục bộ %LOCALAPPDATA%/SmartSnip-build/hybrid105/v3bench/compare-v3.csv. Hai phiên bản chạy Auto release xen kẽ ABBAAB (không tính giải mã PNG/UI), 52 ảnh thật (50 ảnh cũ + ff3e9bf1, 1a28ea29), 12 canvas như dưới. Mỗi ảnh lấy trung vị 3 lượt. Hộp trên 52 ảnh ổn định. 251 → 257/271 điểm chữ, chạm nhầm 6 → 4/409 điểm bảo vệ. Vẫn chạm loa, icon OCR và 2 ảnh nét vẽ. Trung vị 82,95 → 73,9 ms; p95 727,4 → 715 ms. Web: 710/720 Việt, 238/240 số, chạm 0/240 ký hiệu, không đổi.

Mô phỏng quét ngang khoảng [left,right) ở center_y của từng nhãn coverage.csv (ảnh 10,11), xét hộp chạm theo hits, trước merge_lines. Có hộp ở 293/293 hai bản; lấn tâm nhãn khác 48 → 10. Không phải độ chính xác phiên âm. Kiểm tra cọ trên ff3e9bf1: rê không hộp OCR qua 2 đường biên, cờ, lịch, chevron đều tạo vùng thừa V2; V3 0/5, cả khi có khối sát bên. Kiểm tra lại smart_brush_real_gaps. Đây là bộ hồi quy đã dùng khi tinh chỉnh, không phải tập độc lập.

## SS105HYBRIDV2 · thử nghiệm trên fd4cfaa

Đo Auto release cục bộ, không đo đọc đúng văn bản hay thời gian render UI. 50 PNG gửi trong hội thoại, gồm cả ảnh đã che và ảnh chỉ có icon. Điểm kiểm tra là vị trí mẫu trong hộp OCR, không phải toàn bộ nội dung. Chạy xen kẽ A/B/B/A/A/B; lấy trung vị ba lần mỗi ảnh, p95 theo hạng 48/50. Không đổi hộp qua ba lần. Dữ liệu cá nhân không đưa vào repo. Báo cáo tại %LOCALAPPDATA%/SmartSnip-build/hybrid105/compare.csv và points.json.

| Chỉ số | Auto cũ | V2 |
|---|---:|---:|
| 12 ảnh hồi quy: điểm chữ / icon chạm | 156/156 · 0/194 | 156/156 · 0/194 |
| 38 ảnh bổ sung: điểm chữ / icon chạm | 94/111 · 55/201 | 94/111 · 6/201 |
| Trung vị / p95 (ms) | 48,9 / 439,7 | 78,5 / 728,8 |
| Tổng 50 trung vị (ms) | 6349,7 | 7950,3 |
| Web: phủ đủ mẫu Việt | 663/720 | 710/720 |
| Web: phủ đủ số | 235/240 | 238/240 |
| Web: chạm ký hiệu | 35/240 | 0/240 |

Điểm chữ tổng không tăng: lấy lại Auto trên ảnh bef491a4 nhưng mất Synth trên 723d546d. Còn nhầm biểu tượng ở 1208c237, c0697342, b3cd4bb1, c8bf1059, aec0ba91, b2e829b8. Không suy rộng thành độ chính xác chung. Kiểm thử ink riêng trên def3900f đạt 120+123 mẫu ở cả hai kiểu vùng mờ.

WebHarness: dùng canvas như tools/ocr-fixtures.html (4 phông × 3 cỡ × 2 nền, 12 PNG). Đặt SS_WEB_FIXTURES trỏ đến file UTF-8 liệt kê đường dẫn, chạy cargo test --release --locked --offline web_short_words -- --ignored --nocapture. Điểm chữ cần phủ mọi pixel có độ tương phản >80, ký hiệu chạm 1 pixel đã tính sai. Bộ này dùng cả khi tinh chỉnh, không phải tập đánh giá độc lập. Trọng số patch học từ chữ và ký hiệu tổng hợp, không dùng ảnh người dùng.

## SS103OCR · Mốc v1.0.3 (2d33874)

7 kiểm thử release đánh dấu ignored đã chạy đạt với bộ mẫu cục bộ. Đây là kiểm thử hồi quy, không phải lần đo tốc độ mới hoặc xác nhận đạt 99% tiếng Việt. Khi đo lại, ghi số từ che đủ dấu / tổng từ có nhãn, số icon bị che / tổng icon, kết quả nhận dạng nội dung riêng và độ trễ theo [SS-OCR](../ROADMAP.md). Không đưa dữ liệu ảnh riêng tư vào báo cáo.

## Số liệu lịch sử · 1.0.2

## SS102PARITY · SS_PARITY_FIXTURE

Ảnh 1243×1418: mô phỏng rê phải qua chữ trên nút dưới bên trái, 3 khung. Preview và kết quả sau thả khớp từng byte với quét Auto cùng chữ ở Mịn và 8 px Liền khối; undo khôi phục ảnh gốc. Kiểm tra tổng hợp thêm 4/12/16 px và Từng từ. Phép đo điểm sáng ở các fixture trước tiếp tục kiểm tra vùng nét được nhận diện, không phải màu sau khi làm mờ.

## SS102BRIDGE · Ảnh 14 (SS_BRIDGE_FIXTURE)

manual_gap_fixture dùng Auto trên PNG 1222×1017 rồi mô phỏng cọ bán kính 10 px, bước 5 px, không cung cấp mốc. Số pixel sáng còn sót (G > 100) trước → sau: độ 201 → 0, và 148 → 0, ô 0 → 0, đã gõ 203 → 0, v 0 → 0. Không thay đổi hàng cách tâm >17 px. Đây không phải tỷ lệ OCR toàn ảnh. Test tổng hợp manual_bridge_without_ocr_previews_and_undoes_as_one_stroke kiểm tra riêng khe không có box OCR giữa hai vùng che, preview, hoàn tác và dòng kế tiếp cho Mịn và 8 px.

## SS102ERASER · Manual trên ảnh thứ 13

Thêm SS_MANUAL_FIXTURE là ảnh 1483×945 có viền xanh, bên cạnh biến môi trường SS102SOLO. Kiểm tra manual_review_fixture: crop (71,62)–(1297,798), nhận diện bằng Auto, mô phỏng cọ bán kính 10 px theo 6 đường ngang. Chấm riêng các dải ±14 px quanh đường rê. Bốn dải chữ tại y=110,157,377,591 có 713/713, 455/455, 974/974, 713/713 pixel sáng G>100 chuyển thành G<90. Không đổi pixel nền tối có cả ba kênh ≤30 trong các dải. Quét hàng biểu tượng y=733 và nền trống y=300 giữ nguyên ảnh từng byte; thêm kiểm tra nền nhiễu tổng hợp. So sánh preview với ảnh sau áp dụng và Ctrl+Z trên hàng đầu. Đây là mẫu dùng để sửa bộ lọc, không chứng minh an toàn trên mọi nền ảnh hay icon. Chưa kiểm thử chuột vật lý hoặc DPI thực tế.

## SS102SOLO · Ký tự cô lập · 12 ảnh

- Ảnh 12 là bảng tối 1249×1062 đã che một phần, số 7 còn rõ. Trước sửa, quét **lại** bằng Auto đã tìm thấy khung [284,253)–[296,271); không tái hiện được nguyên nhân ảnh gốc. Sau sửa, kiểm tra cả khung Auto và quét cục bộ [267,240)–[320,284) không dùng từ lân cận: phủ hết pixel G > 100 của số trong vùng x=275..311, y=245..279. Hai điểm đường kẻ không bị chạm.
- Giữ nguyên kiểm tra 11 ảnh SS102GLYPHVI. Quét thử ô 34×34 quanh từng điểm icon cũ: 0/192 điểm tâm bị chạm. Các vị trí này được dùng tinh chỉnh, không phải ảnh độc lập. Không đo toàn bộ pixel icon hay phiên âm.
- Bộ dựng chữ riêng: Cambria, Segoe UI Light, Bahnschrift, cỡ 17/23/29 px, hai cực tính. Kiểm tra từng ký tự trong ô 48×48. Đạt nếu khung chứa mọi pixel có tương phản ≥64 so với nền. Số 176/180 (0–9 lần lượt 18,18,18,18,14,18,18,18,18,18); chữ Latin 684/936; chữ Việt có dấu 311/360; ký tự đặc biệt 216/306. Không tạo khung cho 216 mẫu biểu tượng Segoe UI Symbol. Đây là phép thử riêng của bộ quét nhỏ, không cộng vào tỷ lệ Auto trên ảnh.
- Chạy tools/solo_fixtures.py ngoài repo, đặt SS_SOLO_FIXTURES trỏ tới solo-fixtures.dat, SS_LOCAL_ICONS=1, SS_STRICT_AUTO=1, SS_ROUNDS=0, SS_BROWSER_FIXTURE=A và SS_OCR_SAMPLES theo thứ tự cũ thêm ảnh 12. Chạy cargo test --release --locked --offline --quiet -- --ignored --nocapture --test-threads=1.

## SS102GLYPHVI · 11 ảnh · Auto Glyph → Auto Glyph VI

Huấn luyện trên 75.594 mẫu chữ và ký hiệu dựng từ font, không dùng pixel từ các ảnh đánh giá. Các ngưỡng lọc có tinh chỉnh trên các mẫu cũ. Thêm 123 mẫu tiếng Việt ở 13 dòng khác của cùng ảnh gốc sau khi chỉnh; chúng không phải ảnh độc lập. Không đồng nhất độ phủ với đọc đúng chuỗi hay độ an toàn của ảnh xuất.

So cặp bằng harness release vi_compare/probe ngoài Git, giữ mã Glyph và trọng số cũ riêng, đổi thứ tự mỗi vòng, 1 lượt làm nóng và 7 lượt đo. Trung vị ms từ BGRA đến khung, không bao gồm UI, nối khối, vẽ hay lưu tệp. Cả hai chế độ kiểm tra điểm icon khi chọn toàn ảnh.

| Ảnh | Glyph ms | Glyph VI ms | Kiểm tra bản mới | Chạm icon |
|---|---:|---:|---|---:|
| Firefox A |35,1|36,3|20/20 điểm|0/31|
| Firefox B |71,0|69,3|15/15 điểm|0/31|
| Firefox C |111,5|116,1|4/4 điểm|0/36|
| Hội thoại tối |363,3|364,1|38/38 điểm|0/4|
| Cài đặt |317,1|317,6|28/28 điểm|0/22|
| Bảng trắng |337,9|339,7|7/7 điểm|—|
| Chat tối |201,4|202,7|22/22 điểm|0/15|
| Danh sách tối |212,5|210,2|9/9 điểm|0/16|
| Bảng tối |454,9|461,6|12/12 điểm|0/18|
| Đã che |150,7|147,6|9/9 Việt, 7/7 số|0/3|
| Gốc |500,8|510,1|243/243 Việt, 22/22 Anh, 12/12 số|0/16|
| Tổng trung vị |2756,2|2775,3|+0,7%|0/192|

Ảnh gốc: 120 mẫu Việt cũ Từng từ 107 → 120, Liền khối 110 → 120. Phần bổ sung 116 → 123 và 117 → 123. Số 8 → 12. Anh 22 → 22. Riêng thay model mà chưa sửa bước lọc chỉ đạt 108 và 110 trên 120 mẫu cũ. Xem SS102VIMASK để biết tiêu chí điểm ảnh. src/text_blur/coverage.csv chỉ lưu tọa độ và nhóm của ảnh 10–11, không lưu nội dung hoặc ảnh. Chạy như SS102AUTO với 11 đường dẫn SS_OCR_SAMPLES theo thứ tự bảng, SS_BROWSER_FIXTURE là A, SS_STRICT_AUTO=1 và SS_ROUNDS=0 để kiểm tra, 7 nếu cần đo ba chế độ OCR.

## SS102VIMASK · Auto Glyph 1.0.2 · kiểm tra cả nét và dấu

Hai PNG mới không dùng để tinh chỉnh. Harness vimask cục bộ ngoài repo dùng cùng mã release, đo từ BGRA đến danh sách khung (1 lượt làm nóng, trung vị 5 lượt luân phiên). Giả định chọn toàn ảnh, chấm trước/sau merge_lines. Không đo phiên âm, vẽ hay ảnh sau áp hiệu ứng. Báo cáo từng mẫu tại %LOCALAPPDATA%/SmartSnip-build/reports/SS102VIMASK/vi-coverage.csv (ngoài Git).

Ảnh gốc 1347×1933: 11 dòng mẫu (Y 100, 131, 163, 291, 323, 354, 626, 986, 1130, 1204, 1235) và 4 số ở bảng. Dải [Y−14,Y+14), các cột có pixel G > 100, tách tại ít nhất 5 cột trống, gán nhãn theo nội dung. Tính đạt khi toàn bộ pixel G > 100 trong mẫu thuộc vùng che, có tính dấu câu dính liền. Chỉ chấm nhóm tiếng Việt chứa ký tự ngoài ASCII, một số từ tiếng Anh và số. Các lần xuất hiện lặp lại được tính riêng. Không so trực tiếp với benchmark điểm giữa cũ.

| Engine | Việt Từng từ | Việt Liền khối | Anh (cả hai) | Số (cả hai) | Điểm icon chạm | ms |
|---|---:|---:|---:|---:|---:|---:|
| Auto Glyph | 107/120 | 110/120 | 22/22 | 8/12 | 0/16 | 477,0 |
| Tiny | 109/120 | 109/120 | 22/22 | 4/12 | 1/16 | 751,0 |
| VI Synth | 109/120 | 109/120 | 22/22 | 4/12 | 0/16 | 1787,3 |

Auto Liền khối bỏ hẳn ở (3), ô, lẻ; chưa phủ hết loại, mặt, về, rê, và. Từng từ còn sót một phần giá, trị, lỗi. Ảnh đã che 1209×678 quét lại: Auto 9/9 Việt và 7/7 số (127,7 ms); Tiny và VI Synth đều 8/9 Việt, 2/7 số (152,9 và 251,7 ms); cả ba 0/3 điểm đầu dòng. Đây là ảnh khác ngữ cảnh, không thay thế kiểm tra ảnh gốc.

## SS102GLYPH · so sánh 9 ảnh

Thử thay riêng detector trong Auto Edge, giữ bộ lọc cũ. Nguồn [RustO](https://huggingface.co/byrizki/rusto-models/tree/7cde0edc638527d8c1b716ed5bfea73c7233830b), FP32 RTen. Small (9.974.528 byte, SHA256 27F02A3966072DABF3AE657B9FF48F675717D6095D83CFD7B8AA4879716FD4D1) đạt 147/155, chạm 5/173 điểm icon, tổng 4444,1 ms. Medium (62.178.176 byte, SHA256 E3A9CD4EB391F6D40D0634E4EED4F6A95132BA77B4B7D07DAC53A7485E7AE2BA) đạt 148/155, chạm 12/173 điểm icon, tổng 25439,1 ms. Mỗi bản nặng chạy một lượt làm nóng và một lượt đo, nạp tệp cục bộ, chỉ dùng để sàng lọc. Trên ảnh cuối riêng Small 6/12, 3/18 icon (920,6 ms); Medium 7/12, 2/18 (5423,7 ms). Không đóng gói hai bản nặng.

So cặp Auto Edge và Auto mới (Tiny + Glyph) trong cùng tiến trình release vi_compare/probe ngoài Git, đối chứng edge.rs lưu trước sửa. Một lượt làm nóng, 7 lượt luân phiên, trung vị ms từ BGRA đến danh sách khung.

| Ảnh | Edge | Glyph | Điểm chữ cũ → mới | Chạm icon cũ → mới |
|---|---:|---:|---:|---:|
| Firefox A | 40,4 | 41,7 | 20 → 20/20 | 0 → 0/31 |
| Firefox B | 73,6 | 77,1 | 15 → 15/15 | 0 → 0/31 |
| Firefox C | 121,9 | 123,5 | 4 → 4/4 | 0 → 0/36 |
| Hội thoại tối | 387,3 | 394,7 | 38 → 38/38 | 0 → 0/4 |
| Cài đặt | 368,9 | 373,3 | 28 → 28/28 | 0 → 0/22 |
| Bảng trắng | 383,2 | 378,3 | 7 → 7/7 | — |
| Chat tối | 218,7 | 219,6 | 22 → 22/22 | 0 → 0/15 |
| Danh sách tối | 226,4 | 227,6 | 9 → 9/9 | 0 → 0/16 |
| Bảng tối 1435×1629 | 454,7 | 455,3 | 6 → 12/12 | 1 → 0/18 |
| Tổng | 2275,1 | 2291,1 | 149 → 155/155 | 1 → 0/173 |

SS_OCR_SAMPLES hỗ trợ thêm 9 đường dẫn theo thứ tự trên. SS_STRICT_AUTO=1 kiểm tra thêm cả hai chữ số 43, hai chữ và dấu sắc trong có. Ảnh cuối chấm 6, và, 7, B, 1, a, c, có, /, 43, đè, 9:48; không chấm dấu câu giữa các viên chữ. Chấm điểm trong khung, không chấm phiên âm, thời gian vẽ hay pixel cuối sau nối khối. Ảnh đã làm mờ một phần và dùng điều chỉnh ngưỡng, không phải bộ kiểm tra độc lập. Không dùng làm dữ liệu huấn luyện.

## SS102EDGE · Auto · chữ sát mép và dấu đơn

So cặp Auto Precision → Auto Edge trong cùng tiến trình release bằng harness vi_compare/probe cục bộ, bản đối chứng là precision.rs lưu trước sửa. Một lượt làm nóng rồi 7 lượt xen kẽ, trung vị ms từ BGRA đến khung chữ (không vẽ/blur/ghi Clipboard).

| Ảnh | Cũ ms | Mới ms | Điểm chữ cũ → mới | Điểm icon bị chạm cũ → mới |
|---|---:|---:|---:|---:|
| Firefox A | 39,8 | 39,4 | 20 → 20/20 | 0 → 0/31 |
| Firefox B | 75,1 | 72,4 | 15 → 15/15 | 0 → 0/31 |
| Firefox C | 117,9 | 115,6 | 4 → 4/4 | 0 → 0/36 |
| Hội thoại tối | 362,4 | 371,3 | 38 → 38/38 | 0 → 0/4 |
| Cài đặt | 318,1 | 320,8 | 28 → 28/28 | 0 → 0/22 |
| Bảng trắng | 348,7 | 347,2 | 1 → 7/7 | không chấm |
| Chat tối | 211,0 | 208,3 | 22 → 22/22 | 0 → 0/15 |
| Tổng 7 ảnh | 1473,0 | 1475,0 | 128 → 134/134 | 0 → 0/139 |
| Riêng ảnh danh sách tối 1354×908 | 213,7 | 212,2 | 3 → 9/9 | 0 → 0/16 |

Giữ nguyên nhãn cũ (chữ Google trong wordmark là hai điểm chữ). Bảng trắng đã có #, thêm / và 5 điểm ở mép trên. Ảnh bổ sung kiểm tra 3 điểm sát mép trên, đo, hai số 1, số, a, c, cùng các dấu đầu dòng, nút và con trỏ. Các mẫu dùng tinh chỉnh, không phải tập độc lập. Không đo phiên âm hay toàn bộ pixel sau nối khối. Chưa kiểm chứng với ảnh tự nhiên, chủ đề và DPI khác.

SS_OCR_SAMPLES nhận 5, 7 hoặc 8 đường dẫn theo thứ tự bảng; SS_STRICT_AUTO=1 kiểm tra toàn bộ điểm chữ và icon. SS_ROUNDS=0 để chạy riêng kiểm tra độ phủ, SS_BROWSER_FIXTURE là A. Lệnh và phương pháp kiểm tra các engine trong Git ở mục SS102AUTO dưới đây.

## SS102PRECISION · Auto · số đơn và từ ngắn

Đo cặp bằng harness Rust release cục bộ (vi_compare/probe, ngoài Git): cùng dữ liệu BGRA, luân phiên Auto trước/sau thay đổi trong cùng tiến trình, 1 vòng làm nóng + 7 vòng đo, lấy trung vị ms mỗi ảnh. Bao gồm nạp model, detector, lọc và fallback nếu có; không gồm vẽ hoặc lưu. Không so chéo với thời gian phiên SS102AUTO bên dưới.

| Ảnh | Auto cũ ms | Auto mới ms | Điểm trúng cũ → mới | Điểm icon bị chạm cũ → mới |
|---|---:|---:|---:|---:|
| Firefox A | 34,6 | 33,8 | 20 → 20/20 | 0 → 0/31 |
| Firefox B | 66,0 | 69,1 | 15 → 15/15 | 0 → 0/31 |
| Firefox C | 111,4 | 109,3 | 4 → 4/4 | 0 → 0/36 |
| Hội thoại tối | 354,8 | 351,3 | 38 → 38/38 | 0 → 0/4 |
| Cài đặt | 333,3 | 327,8 | 27 → 28/28 | 0 → 0/22 |
| Tổng 5 ảnh | 900,1 | 891,3 | 104 → 105/105 | 0 → 0/124 |
| Bảng trắng 1431×1275 | 615,4 | 296,1 | 0 → 1/7 | không chấm |
| Chat tối 1370×827 | 181,3 | 179,6 | 10 → 22/22 | 2 → 0/15 |

Chênh lệch tổng 5 trung vị khoảng 1%, không kết luận tăng tốc. Đo điểm trong khung gốc, không đánh giá đọc ký tự hoặc ảnh sau nối khối. Đây là mẫu đã dùng để tinh chỉnh, không phải tập độc lập. Mẫu trắng chỉ bắt #, còn / và 5 điểm chữ bị cắt sát mép trên. Không suy đoán nội dung đã làm mờ.

Chạy lại với SS_OCR_SAMPLES theo thứ tự 5 hoặc 7 ảnh, SS_BROWSER_FIXTURE là A, SS_STRICT_AUTO=1 và lệnh bên dưới. Kiểm tra thêm số 8, icon OCR khoanh đỏ và vùng con trỏ ở ảnh Cài đặt ngoài các điểm gốc. SS_ROUNDS=0 chỉ kiểm tra độ phủ. Benchmark trong Git so Auto với Tiny và VI Synth, không chứa bản sao Auto cũ.

## SS102AUTO · 20/12/2026 · Trước SS102PRECISION

Máy Intel Core Ultra 7 270K Plus. cargo test --release --locked --offline -- --ignored --nocapture --test-threads=1. SS_OCR_SAMPLES là 5 đường dẫn PNG cục bộ phân cách bằng dấu chấm phẩy, theo thứ tự bảng; SS_BROWSER_FIXTURE là ảnh A. Không đưa ảnh vào Git. Đo bằng src/text_blur/benchmark.rs: 1 vòng làm nóng, 7 vòng luân phiên thứ tự engine, trung vị mili giây. Đo từ BGRA sẵn có đến danh sách vùng chữ, gồm nạp model và lọc khung. Không tính thời gian kéo, vẽ, blur/mosaic, timer, lưu tệp hoặc Clipboard.

| Mẫu | Auto | RustO Tiny | VI Synth nén | Điểm chữ Auto / Tiny / VI |
|---|---:|---:|---:|---|
| Firefox A 1495×182 | 49,0 | 178,1 | 484,9 | 20 / 20 / 20 trên 20 |
| Firefox B 1484×268 | 58,5 | 116,1 | 315,5 | 15 / 15 / 15 trên 15 |
| Firefox C 1847×319 | 89,0 | 155,5 | 367,1 | 4 / 4 / 3 trên 4 |
| Hội thoại tối 1493×1230 | 295,7 | 391,8 | 639,7 | 38 / 38 / 38 trên 38 |
| Cài đặt 1234×1286 | 261,6 | 385,1 | 778,7 | 27 / 27 / 27 trên 28 |

Auto 104/105, Tiny 104/105, VI Synth 103/105. Cả ba không chạm 124 điểm icon. Bỏ sót điểm chữ số 4 trên thanh chọn pixel; VI Synth còn sót “to”. Đo điểm nằm trong khung, không đo độ chính xác phiên âm. Một số ảnh dùng để tinh chỉnh bộ lọc, không phải tập đánh giá độc lập. Auto không cần đọc chuỗi ở cả năm mẫu. Bản EXE mới 12.659.712 byte (12,07 MiB), đã xác nhận không còn hai ONNX của Ocrs.

## Lịch sử trước khi bỏ Ocrs


Đo bằng chương trình Rust release riêng trên máy phát triển, dùng cùng mã nhận diện và lọc pixel của SmartSnip. Đọc PNG trước khi đo. Mỗi ảnh chạy khởi động một lần rồi lấy trung vị 7 lần xen kẽ; tạo engine lại mỗi lần, bao gồm giải nén trọng số RustO. Không tính thời gian giao diện, thao tác kéo hoặc xuất ảnh. Không lưu ảnh mẫu hay văn bản OCR vào repo.

| Phép đo | Ocrs 0.14 | RustO 0.4.1 PP-OCRv6 Tiny |
|---|---:|---:|
| Firefox gốc, 1495 × 182 | 160,8 ms | 150,8 ms |
| Firefox đã che một phần, 1484 × 268 | 135,4 ms | 97,5 ms |
| Firefox còn sót từ ngắn, 1847 × 319 | 193,8 ms | 131,7 ms |
| Tâm nhãn nằm trong khung mờ, hai ảnh đầu | 35/35 | 35/35 |
| Tâm icon bị che nhầm, hai ảnh đầu | 1/62 | 0/62 |
| Vị trí RA, to, là, gì trên ảnh cuối | 2/4 | 4/4 |
| Khớp từ tiếng Việt, hai ảnh đầu | 6/31 | 12/31 |
| Trong đó từ có dấu | 0/24 | 5/24 |

Đếm khớp từ sau khi bỏ dấu câu ở hai đầu, không phân biệt hoa thường, giữ dấu tiếng Việt, mỗi từ nhận được chỉ tính một lần. Không yêu cầu đúng vị trí cho phép đo chuỗi. Hai ảnh có nội dung trùng nhau. Các điểm hình học được chọn thủ công, là mẫu đã dùng để điều chỉnh thuật toán, không đại diện cho độ chính xác tổng quát hoặc số ký tự che kín hoàn toàn. Đo nhận dạng và đo che chữ là hai phép đo khác nhau.

RustO dùng đầu ra theo dòng và giới hạn cạnh dài 1536 px. Tách lại bằng tương phản pixel gốc. Không dùng thiết lập giới hạn cạnh ngắn 960 vì gây phóng to quá mức ảnh thanh trình duyệt. Cả hai engine được đo trước khi nối khối.

Kiểm tra hồi quy trên ảnh Firefox gốc bằng cách đặt SS_BROWSER_FIXTURE tới PNG do người dùng cung cấp, chạy cargo test --locked --offline browser_icons -- --ignored. Test chỉ kiểm tra điểm ảnh, không thay thế phép đo hiệu năng.

## Dung lượng release

Cùng giao diện và cấu hình release. Hai bản đo đơn chỉ liên kết một engine, không dùng làm bản phát hành. Kiểm tra nhị phân bằng cách tìm chính xác các trọng số nhúng trong từng tệp.

- RustO Tiny: 10.377.216 byte (9,90 MiB).
- Ocrs: 18.793.472 byte (17,92 MiB).
- Bản sử dụng được cả hai: 27.316.736 byte (26,05 MiB).

## SSViSynth · Đo bổ sung 20/12/2026

Đã dùng gai, frp và cai để tìm ứng viên. Chỉ benchmark cục bộ, không thay bản phát hành. CPU Intel Core Ultra 7 270K Plus. Giữ detector Tiny, RustO 0.4.1, Lines, cùng bộ lọc icon. Chỉ đổi recognizer và từ điển. Mỗi EXE thử nghiệm nhúng cả detector và recognizer, không cần tải mạng khi chạy. Loader đọc mô hình qua tệp tạm, ảnh không ghi ra đó. Một lượt khởi động và bảy lần tính trung vị cho từng ảnh, chạy riêng từng biến thể, không tính đọc PNG hay giao diện.

| Nhận dạng | Firefox A / B / C / nền tối (ms) | Có dấu A+B | Có dấu nền tối | Nhãn A+B | Icon che nhầm A+B | C: 4 từ ngắn |
|---|---|---:|---:|---:|---:|---:|
| PP-OCRv6 Tiny | 146 / 99 / 134 / 361 | 5/24 | 19/86 | 35/35 | 0/62 | 4/4 |
| PP-OCRv5 Latin | 360 / 246 / 285 / 548 | 5/24 | 19/86 | 35/35 | 0/62 | 4/4 |
| VI Synth ONNX | 480 / 337 / 377 / 563 | 17/24 | 86/86 | 35/35 | 0/62 | 3/4 |
| VI Synth RTen | 459 / 315 / 373 / 633 | 17/24 | 86/86 | 35/35 | 0/62 | 3/4 |
| VI Synth nén | 486 / 339 / 389 / 644 | 17/24 | 86/86 | 35/35 | 0/62 | 3/4 |
| VI Synth nén, cạnh 960, tối đa 16 worker | 417 / 284 / 385 / 448 | 16/24 | 86/86 | 33/35 | 0/62 | 3/4 |

Ảnh A, B, C là ba ảnh Firefox theo thứ tự ở trên. Ảnh tối 1493 × 1230 có 97 từ tham chiếu, 86 từ có dấu. Khớp từ theo số lần xuất hiện, không xét thứ tự hay từ thừa; không phải CER, WER hoặc độ chính xác tổng quát. VI Synth bỏ sót điểm “to” trên C; nhận diện chuỗi tốt không đảm bảo che chữ tốt hơn. Cấu hình 1536 giữ được nhiều nhãn hơn 960.

- [Nguồn VI Synth](https://huggingface.co/dekthedev/PP-OCRv5-mobile-rec-vi-synth-RK3588): ppocrv5_vi_rec.onnx 8.068.048 byte, vi_dict.txt 2.976 byte. Kiểm tra từ điển trên 134 chữ tiếng Việt khác ASCII (gồm Đ/đ): Tiny 42, [Latin](https://huggingface.co/byrizki/rusto-models/tree/main/multilingual) 35, VI Synth 134.
- Bản thử nén riêng khối 64 trọng số FP32 thành 64 int8 và một hệ số FP32 rồi khôi phục FP32 trước khi chạy. Không phải suy luận INT8. Blob nhận dạng còn 2.235.528 byte. SHA256 ONNX 7B024ADC9B764447ED81704BF845C84CEB493BDF69B2F0053AF2D29C184B84A3; blob DCDDCB2BE73A2477119D49C70D952AE4A4E3CF6271C7A649FB9D9CD7B80D7E59.
- EXE đo độc lập, không gồm giao diện SmartSnip: Tiny 9.094.144 byte, Latin 12.540.416, VI Synth ONNX 12.653.056, VI Synth nén 6.821.888. Không cộng trực tiếp các số này vào dung lượng SmartSnip.
- Giữ Tiny cho che chữ nhanh. Đề xuất VI Synth nén làm tùy chọn đọc tiếng Việt. Vphuc yêu cầu quyền tải nên không tính vào kết quả.
