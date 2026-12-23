# SS-VIDEO-FOLLOW · kiểm thử quay bám cửa sổ

**SS108PUBLIC · 23/12/2026** — [v1.0.8](https://github.com/pitroytech2/Win-PrintScreen-Enhance/releases/tag/v1.0.8) · tag `c1b95fb`. Chụp ngoài màn hình và quay bám cửa sổ đã phát hành. Các số đo bản thử bên dưới là dữ liệu trước phát hành.

Mốc so sánh: C3 `63563f7`. Các lệnh dưới đây dành cho Windows, dùng PowerShell ở gốc repo. Không chạy app chính hoặc ghi màn hình làm benchmark tự động.

## Hành vi

- Nhấp Smart Select vào **khung cửa sổ** giữ HWND + PID/TID. Recorder kiểm tra lại rồi tạo GraphicsCaptureItem bằng [CreateForWindow](https://learn.microsoft.com/en-us/windows/win32/api/windows.graphics.capture.interop/nf-windows-graphics-capture-interop-igraphicscaptureiteminterop-createforwindow). Không tra lại cửa sổ theo vị trí chuột. Nếu không hỗ trợ, báo lỗi thay vì chuyển sang desktop.
- Kéo vùng, chỉnh thay đổi khung, chọn monitor/client/child: BitBlt theo tọa độ màn hình cố định. Hai đường lấy frame, kể cả lúc dừng nhanh, đều kiểm tra loại nguồn.
- Kích thước MP4 cố định theo vùng đã xác nhận, chẵn, tối thiểu 64 px. Nguồn đổi tỷ lệ được đặt giữa khung, đệm đen. Khi ẩn hoặc thu nhỏ, dừng đồng hồ ghi và bỏ audio trong thời gian chờ; khi khôi phục chỉ nhận hình của cùng capture item. Đóng đích sẽ kết thúc ghi. Không có frame thì không xuất ảnh desktop.
- Chế độ này chỉ giới hạn nguồn **hình**. Âm thanh hệ thống và mic vẫn theo cấu hình chung. HUD đi theo cho tới khi người dùng kéo thanh.

## Chạy lại

```powershell
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'SmartSnip-build/target'
$env:SS_VIDEO_TEST_DIR = Join-Path $env:LOCALAPPDATA ("SmartSnip-build/video-" + (Get-Date -Format yyyyMMdd-HHmmss))
New-Item -Type Directory $env:SS_VIDEO_TEST_DIR -ErrorAction Stop
cargo test --locked --offline --release --quiet
if ($LASTEXITCODE) { throw 'suite' }
foreach ($case in 'window_follow_fixture','synthetic_mp4_bench','core_bench','stress_overlay_close_500') {
    cargo test --locked --offline --release $case -- --ignored --nocapture
    if ($LASTEXITCODE) { throw $case }
}
```

`window_follow_fixture` cần desktop tương tác: hiện popup trắng nhân tạo, di chuyển và che bằng popup đen, kiểm tra frame nhận từ WGC, đổi kích thước, ẩn/hiện. Sau đó chạy worker thật với nguồn hình popup và audio giả, kiểm tra thời gian tạm dừng, đóng cửa sổ và kiểm tra tệp đã chốt. MP4 nằm trong SS_VIDEO_TEST_DIR. Không dùng ảnh thật. Các test không điều khiển app đang chạy.

## Số đo ban đầu

- Encoder: 12 lượt mỗi bản xen kẽ, 90 frame 1280×720 có chuyển động tổng hợp và PCM im lặng. Trung vị từ lúc cấp frame tới Finalize: C3 95 ms, bản thử 95 ms. Bản gốc gắn thêm riêng hàm test. Đây không phải FPS thu desktop, không tính khởi tạo và lấy hình GPU.
- Core: 12 lượt mỗi bản ghim CPU 4, 100 mẫu sau 5 warmup cho mỗi ca. Chữ ký cuối trùng trên 8 cấu hình. Trung vị P95 khung 1080p/4K thay đổi −0,9% tới +6,4%; 4K 100% 20 đối tượng 2,400 → 2,554 ms. History P95 9,48 → 13,16 µs, P50 5,68 → 5,70 µs; cần đo thêm nếu có giật thực tế.
- Worker Release: H.264 320×180, 33 frame, 1,10 s, AAC giả. Giải mã kiểm tra điểm giữa trắng 33/33, mép trên có đệm đen 11 frame và trắng 22 frame. Không suy ra chất lượng toàn ảnh từ hai điểm này.

## Kiểm tra thủ công trước phát hành

1. Nhấp cửa sổ, di chuyển qua màn hình khác DPI, che bằng app khác, phóng to/khôi phục. Kiểm tra HUD, con trỏ bật/tắt, ảnh và độ trễ. Kiểm tra riêng cửa sổ GPU, quyền cao hoặc nội dung được bảo vệ.
2. Kéo chọn đúng diện tích như bước 1: khi di chuyển app, vùng phải đứng yên. Thử đổi khung sau nhấp và dừng ngay.
3. Mic/system audio thật, pause/thả pause, thu nhỏ và khôi phục, đóng đích, lưu/bỏ, copy và mở Trim. Xem lại cả video và đồng bộ tiếng. Không tự mở hoặc cài bản thử trên máy người dùng.
