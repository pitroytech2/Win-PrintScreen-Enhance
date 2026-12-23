# SSC5PHOTO · Ảnh cửa sổ ngoài màn hình

**SS108PUBLIC · 23/12/2026** — [v1.0.8](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/tag/v1.0.8) · tag `c1b95fb`. Chụp ngoài màn hình và quay bám cửa sổ đã phát hành. Các số đo bản thử bên dưới là dữ liệu trước phát hành.

**SSC5OK · 23/12/2026** — Pitroy xác nhận bản thử ổn. Bản v1.0.7 thử từ e167007 với thay đổi sau đó commit tại d363923, không phải bản GitHub. Đường dẫn: `dist/test/SS-WINDOW-PHOTO-20261223-032720/`. Đã đối chiếu SHA-256 của EXE với tệp kiểm tra. Danh sách dưới đây là hướng dẫn kiểm tra lại, không phải xác nhận từng ca.

## Thử trên Windows

1. Kéo một phần cửa sổ Wakeup and Ping ra ngoài cạnh phải. Dùng Smart Select, nhấp **khung cửa sổ**. So cạnh phải, góc, tiêu đề và kích thước PNG với khi cửa sổ nằm trọn trên màn hình. Tắt bóng khi so kích thước.
2. Giữ Ctrl và nhấp thêm cửa sổ. Thả Ctrl để xem ảnh ghép, thử chọn bỏ một cửa sổ rồi thêm lại. Kiểm tra khoảng trống trong suốt, thứ tự chồng và vị trí tương đối. Chỉ các cửa sổ được chọn mới được ghép, không tự dàn hàng.
3. Thử OCR, bỏ mờ và thêm khung ở sát mép ảnh thu nhỏ. Kiểm tra ảnh xuất ở 100%. Kéo chọn vùng bình thường phải chỉ chụp vùng đã kéo. Thử hai màn hình DPI khác nhau.

## Hợp đồng

- Cửa sổ khớp một màn hình, không bị khung nào phía trên trong danh sách che: dùng ảnh desktop đóng băng. Nếu vượt màn hình, qua nhiều màn hình hoặc bị che: chụp HWND bằng WGC tại lúc chọn. Ảnh động có thể lệch thời điểm giữa các cửa sổ. Lớp con và vùng kéo vẫn dùng desktop.
- Giữ kích thước gốc, tọa độ âm, thứ tự Z; tái sử dụng các lớp đã chụp khi nhóm Ctrl thay đổi. Xem trước vừa màn hình đang thao tác. Khi đang dùng ảnh riêng, muốn đổi khung hãy chọn lại thay vì kéo viền. OCR làm việc trên bản xem trước; xuất vùng mờ và ghi chú theo tỷ lệ, vùng không sửa giữ độ phân giải gốc. Chữ nhỏ có thể khó nhận diện khi thu nhỏ nhiều.
- Giới hạn mỗi cạnh 16.384 px, canvas 40 triệu pixel, tổng lớp 64 triệu pixel. UI chờ tối đa 950 ms mỗi yêu cầu WGC. Nếu sai PID/TID, kích thước thay đổi, mất cửa sổ hoặc không lấy được frame thì dừng, không chụp desktop thay. Không bảo đảm nội dung bị Windows bảo vệ, cửa sổ thu nhỏ hay phần phải cuộn bên trong app.
- Kiểm tra lại bằng `cargo test --release --locked --offline window_follow_fixture -- --ignored --nocapture` với SS_VIDEO_TEST_DIR ngoài Dropbox. Fixture chỉ mở cửa sổ sinh riêng, không chụp dữ liệu người dùng. Kiểm tra điểm ảnh ngoài màn hình, cửa sổ bị che, ghép với DIB tổng hợp, ánh xạ mặt nạ giả lập và ghi chú; không phải kiểm thử chuột toàn trình.

## Kiểm tra trên e167007 và bản thử

- Debug và Release: 93 đạt mỗi lượt, 25 bỏ qua mặc định. Stress 500 vòng overlay đạt. WGC release: 320×180 với 160 px ngoài màn hình (319 ms một lần đo, không phải trung vị), khung 302×171, nguồn bị che 400×200. Ảnh ghép 800×180 xem trước 640×144, kiểm tra alpha khoảng trống và vùng sửa. Worker chỉ chạy cửa sổ mẫu, không chạy ứng dụng trên dữ liệu thật.
- Vision Lab v55: 88 ảnh × Auto, VI Synth, Tiny; khớp cả 264 kết quả khi loại micros. Đây là so sánh đầu ra engine trên cùng ảnh, không đo độ chính xác OCR sau khi ảnh thu nhỏ.
- core_bench: 5 cặp không ghim có dao động tới +15,2% ở 4K; đo lại 10 cặp xen kẽ ghim cùng CPU logic. 8/8 hash ảnh trùng. Trung vị p50 vẽ 1080p thay đổi 0–0,3%; 4K −3,3% đến +7,7% (20 đối tượng, 100%: 1,273 → 1,370 ms). Không dùng thời gian render để suy ra tốc độ chụp WGC.
- SHA256 EXE: `2ab7c646828fcc654c4f70fb9b8b5605a236d4bdf1da50840df6b416aeb343c0`.
