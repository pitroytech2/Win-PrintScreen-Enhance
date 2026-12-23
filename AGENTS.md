# SmartSnip · Win PrintScreen Enhance

## SS Workspace

**SSWORK107** — Repo phát triển: `%USERPROFILE%/Dropbox/ALL MY SOFTWARE/Win-PrintScreen-Enhance`. Bản GitHub đã phát hành: `dist/`; bản chưa phát hành: `dist/test/<build>/`. Cargo và dữ liệu kiểm thử ở ngoài Dropbox.

Đọc `../DROPBOX_SYNC_WARNING.md` trước khi build, cài gói hoặc tạo thư mục. Quy trình xuất bản thử và kiểm tra Git: [SS Workspace](ARCHITECTURE.md#ss-workspace).

Trả lời bằng tiếng Việt. Giữ nguyên tên API và mã lỗi. Tôn trọng hướng dẫn cấp trên về OpenPets và Dropbox.

## Mở phiên
1. Chạy `git rev-parse --show-toplevel`, `git status --short --branch`, `git log -1 --oneline`. Giữ nguyên thay đổi của người dùng.
2. Đọc HANDOFF.md, ARCHITECTURE.md rồi mục liên quan của README.md, docs/FEATURE_MAP.md và docs/UI_FLOW_STATE_GRAPH.md. Xác minh lại với mã nguồn. Ưu tiên yêu cầu hiện tại, không tự triển khai đề xuất cũ.
3. Dùng Context Mode nếu có: ctx_resume khi nối phiên, ctx_search theo mã bàn giao hoặc tên hàm, ctx_execute để lọc log dài. Không lập chỉ mục ảnh/video, clipboard, cấu hình cá nhân, log thô hay toàn bộ Dropbox.

## Sửa và kiểm tra
- Viết test hành vi tái hiện lỗi trước khi sửa. Giữ Smart Select nhấp/kéo, UI đa ngôn ngữ và chế độ không hiện console. Không tự chạy app trên dữ liệu thật, đổi Registry, phím hệ thống, tác vụ khởi động hay cài cập nhật.
- PowerShell tại gốc repo, kiểm tra mã thoát từng lệnh:

  ```powershell
  $env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'SmartSnip-build\target'
  cargo test --locked --offline --quiet
  git diff --check
  ```

  Khi cần bản release: `cargo build --release --locked --bin WinPrintScreenEnhance`. Không ghi đè dist, tăng phiên bản, commit hay push nếu chưa được yêu cầu.

## Bàn giao
Cập nhật HANDOFF.md bằng mốc Git, phạm vi, kết quả kiểm tra, phần chưa xác minh và bước tiếp. Đổi ARCHITECTURE.md khi luồng thay đổi. Dùng ctx_index cho từng tài liệu vừa sửa rồi ctx_search kiểm tra mã mới. Chỉ mục không thay thế file trong Git.
