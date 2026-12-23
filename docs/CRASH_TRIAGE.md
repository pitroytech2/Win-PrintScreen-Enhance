# SS104TRIAGE · Win PrintScreen Enhance tự thoát sau chụp

**SSWORK107** — Repo phát triển: `%USERPROFILE%/Dropbox/ALL MY SOFTWARE/Win-PrintScreen-Enhance`. Bản GitHub đã phát hành: `dist/`; bản chưa phát hành: `dist/test/<build>/`. Cargo và dữ liệu kiểm thử ở ngoài Dropbox.

**SS104PUBLIC · 21/12/2026** — v1.0.4 public Latest, main = origin/main = d0821ef. Đã bỏ diagnostics.rs, lifecycle.log và observer khỏi bản phát hành. Những mục SS104P0/SS104GATE/SS104TRACE/SS104FLOW bên dưới là lịch sử Preview, không phải hướng dẫn cho bản public.

**P0 đang mở.** Bản public v1.0.3 tại 2d33874. Bản 1.0.4 Preview mới sửa một lỗi vòng đời có thật; chưa chứng minh đó là nguyên nhân duy nhất. Không public khi chưa được duyệt.

## Bằng chứng trước hotfix

Ngày 20/12/2026, UTC+7. Đối chiếu thời điểm ghi PNG trong Cache với Windows PCA (PcaGeneralDb0.txt, thời gian UTC). Chỉ dùng metadata, không mở ảnh.

| PNG | PCA báo thoát bất thường v1.0.3 | Chênh lệch | Mã |
|---|---|---:|---|
| 15:53:57.341 | 15:53:59.459 | 2,118 s | 0xC0000409 |
| 16:21:51.887 | 16:21:54.018 | 2,131 s | 0xC0000409 |
| 16:59:06.258 | 16:59:08.381 | 2,123 s | 0xC000041D |
| 17:30:38.041 | 17:30:40.170 | 2,129 s | 0xC0000409 |
| 17:40:05.554 | 17:40:07.669 | 2,115 s | 0xC000041D |

Có thêm sự kiện 15:48:23.671 chưa ghép được PNG. Các khoảng cách gần nhau là tương quan, không chứng minh có timer 2 giây. PCA có thể ghi muộn và không phân biệt vai trò cùng EXE. Không suy ra nguyên nhân cụ thể từ mã thoát. Chưa có dump xác nhận.

## Khi người dùng báo lại

1. Ghi giờ máy, phiên bản, PID và thời điểm bắt đầu tiến trình hiện tại. Không khởi động lại, dừng app, thay Registry, đổi quyền hoặc xóa log. Hỏi thao tác cuối nếu chưa rõ: vùng/cửa sổ, OCR, ghi chú, sao chép/lưu, mở Snipping Tool hay bấm thông báo.
2. Đọc cục bộ %LOCALAPPDATA%/PitroyTech/WinPrintScreenEnhance/lifecycle.log và lifecycle.previous.log nếu có. Dùng ctx_execute lọc, chỉ trả tóm tắt. Không lập chỉ mục log thô, ảnh, clipboard hoặc cấu hình. Tìm main.ready gần nhất **trước sự cố**, observer.pid và waiting target cùng PID. Kiểm tra phiên trước nếu người dùng đã mở lại.
3. Ghép exit target với PID **đích**, không phải PID của observer. So phiên bản, giờ, TID, panic/exception và các mốc trong [SS104FLOW](UI_FLOW_STATE_GRAPH.md). Kiểm tra thêm panic.log, startup_error.log theo thời gian. Không coi return của toast/shell là app chính thoát. Nếu observer.error, wait_failed hoặc thiếu exit, chưa đủ dữ kiện kết luận. Nếu app còn sống nhưng mất tray/hotkey, điều tra riêng Explorer và hook.
4. Mã 0 cùng chuỗi quit: tìm hub.quit_requested, replace target, phiên cập nhật hoặc đóng Windows. Mã khác 0: đối chiếu PCA trong %WINDIR%/appcompat/pca/PcaGeneralDb*.txt và Application Error / Windows Error Reporting nếu có. Phân biệt giờ log local với UTC. Ghi tóm tắt vào HANDOFF, không đính kèm ảnh. Nếu cần dump/stack do fail-fast bỏ qua SEH, xin phép trước khi bật thu thập; dump có thể chứa ảnh.
5. Nếu tái diễn: viết test đỏ cho đường đi vừa xác định, sửa hẹp và thử lại. Không coi thiếu panic.log là bằng chứng không crash. Không tự cài watchdog khởi động lại.

## Kiểm chứng

- Test đỏ cũ: overlay_outlives_child_edit thất bại ngay vòng 0. Sau sửa: 69 test thường, 7 OCR release và stress_overlay_close_500 đạt. 500 vòng dùng Win32 ẩn + DIB giả lập, không thử desktop, clipboard thật, toast WinRT hoặc chờ 2 giây mỗi vòng.
- Chỉ khi người dùng thử trên desktop: chụp thường rồi thử OCR và ghi chú, kiểm tra có/không lưu hoặc mở Snipping Tool theo thiết lập người dùng. Chờ ít nhất 5 giây mỗi lần, đối chiếu PID chính, khả năng chụp lần tiếp theo và log. Theo dõi thêm trong sử dụng bình thường. Không tự chạy ứng dụng trên dữ liệu thật.
- Từ gốc repo, PowerShell; kiểm tra từng mã thoát. Không ghi đè EXE đang chạy. Nếu cần build lại bản chẩn đoán, biến SMARTSNIP_PREVIEW_WATCH phải có **lúc biên dịch**. Không đặt toàn hệ thống.

```powershell
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'SmartSnip-build/target'
cargo test --locked --offline --quiet
if ($LASTEXITCODE) { throw 'unit tests' }
cargo test --release --locked --offline --quiet stress_overlay_close_500 -- --ignored --nocapture --test-threads=1
if ($LASTEXITCODE) { throw 'overlay stress' }
git diff --check
if ($LASTEXITCODE) { throw 'diff' }
```

Xem [bàn giao](../HANDOFF.md) để lấy đường dẫn, hash và mốc phiên. Xem [kiến trúc](../ARCHITECTURE.md) để kiểm tra thứ tự hủy. Không sửa changelog hay tag trong lúc điều tra.
