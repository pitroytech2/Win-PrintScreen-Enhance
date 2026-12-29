# Changelog

All notable changes to **Win PrintScreen Enhance** are documented in this file.

## [v1.1.1] - 2026-12-29

### New Features

- **Blur image:** Hide any part of a screenshot with a frame or a brush. **Unblur image** brings it back.

### Improvements

- New blur toolbar with clearer names, separate tools for text and images, and an **OK** button.
- The unblur buttons appear only when there is something to restore, and each one affects only its own type of blur.
- Added tooltips to the blur toolbar and made the English and Vietnamese wording consistent.
- Slimmer Snipping Tool button, and toolbars are now centered on the selection.

### Bug Fixes

- Fixed an extra undo step after brushing over text that was already restored.

<details>
<summary><b>Tiếng Việt — Tóm tắt thay đổi bản v1.1.1</b></summary>

### Tính năng mới

- **Làm mờ ảnh:** Che bất cứ chỗ nào trên ảnh chụp bằng khung hoặc cọ tô. **Bỏ mờ ảnh** để hiện lại.

### Cải tiến

- Thanh làm mờ mới: tên nút rõ hơn, tách riêng công cụ cho chữ và cho ảnh, có thêm nút **OK**.
- Nút bỏ mờ chỉ hiện khi có chỗ cần khôi phục, và mỗi nút chỉ tác động lên đúng loại của mình.
- Thêm chú thích khi rê chuột trên thanh làm mờ, thống nhất câu chữ tiếng Việt và tiếng Anh.
- Nút Snipping Tool gọn hơn, thanh công cụ căn giữa theo vùng chọn.

### Sửa lỗi

- Sửa lỗi hoàn tác thừa một bước khi rê cọ qua chữ đã khôi phục.

</details>

## [v1.1.0] - 2026-12-29

### New Features

- **New Quick Notes tools:** Arrow, line, highlighter, text placed directly on the image, and automatic step numbers.
- **Color and size row:** Pick colors and sizes right below the editing toolbar, or scroll the mouse wheel for fine adjustments.

### Improvements

- The Copy button is now a clearer **OK** button that copies the image and finishes.
- Tidier editing toolbar, with drawing tools and text tools in separate groups.
- More colors for notes. Hold Shift to draw straight lines.
- Smoother area selection and note drawing, especially on high-resolution screens.
- The settings window now adapts its height to the screen it is on.

### Bug Fixes

- Fixed Vietnamese typing in Quick Notes.
- Fixed the settings window overflowing on Full HD screens.
- Fixed an issue where undoing while drawing could remove the wrong note.

<details>
<summary><b>Tiếng Việt — Tóm tắt thay đổi bản v1.1.0</b></summary>

### Tính năng mới

- **Thêm công cụ Ghi chú nhanh:** Mũi tên, đường thẳng, bút dạ quang, chữ đặt trực tiếp lên ảnh và đánh số bước tự động.
- **Hàng màu và kích cỡ:** Chọn màu, độ dày nét và cỡ chữ ngay bên dưới thanh chỉnh sửa, hoặc lăn chuột để chỉnh kỹ hơn.

### Cải tiến

- Nút Sao chép đổi thành nút **OK** nổi bật hơn: nhấn để chép ảnh và hoàn tất.
- Thanh chỉnh sửa gọn hơn, tách riêng nhóm công cụ vẽ và nhóm công cụ chữ.
- Thêm màu cho ghi chú. Giữ Shift để vẽ nét thẳng.
- Chọn vùng và vẽ ghi chú mượt hơn, nhất là trên màn hình độ phân giải cao.
- Cửa sổ cài đặt tự điều chỉnh chiều cao theo từng màn hình.

### Sửa lỗi

- Sửa lỗi gõ tiếng Việt trong Ghi chú nhanh.
- Sửa lỗi cửa sổ cài đặt bị tràn trên màn hình Full HD.
- Sửa lỗi hoàn tác khi đang vẽ có thể xóa nhầm ghi chú khác.

</details>

---

## [v1.0.8] - 2026-12-23

### New Features

- **Window-following screen recording:** Record a selected window even when it moves, resizes, or is covered by other windows. Dragging to select a region still records a fixed area.
- **Full off-screen window capture:** Capture entire windows even when partially outside the screen or obscured by other windows. Also supports multi-window capture using Ctrl + Click.

### Improvements

- Automatically pause recording when the selected window is minimized and resume when restored.
- Automatically stop recording when the selected window is closed.
- Improved OCR and Quick Notes compatibility with screenshots larger than the screen.
- Refactored parts of the application core for improved maintainability and future development.

<details>
<summary><b>Tiếng Việt — Tóm tắt thay đổi bản v1.0.8</b></summary>

### Tính năng mới

- **Quay phim bám theo cửa sổ:** Khi chọn một cửa sổ để quay, phần mềm sẽ tự động ghi hình theo cửa sổ đó ngay cả khi di chuyển, thay đổi kích thước hoặc bị cửa sổ khác che khuất. Kéo chọn vùng vẫn giữ chế độ quay cố định như trước.
- **Chụp toàn bộ cửa sổ ngoài màn hình:** Cho phép chụp đầy đủ nội dung cửa sổ ngay cả khi một phần nằm ngoài màn hình hoặc bị che khuất. Hỗ trợ cả chế độ chụp nhiều cửa sổ bằng Ctrl + Click.

### Cải tiến

- Tự động tạm dừng ghi hình khi cửa sổ được thu nhỏ và tiếp tục khi khôi phục.
- Tự động kết thúc ghi hình khi đóng cửa sổ đang quay.
- Cải thiện khả năng tương thích của OCR và Ghi chú nhanh với ảnh chụp có kích thước lớn hơn màn hình.
- Tái cấu trúc một phần lõi ứng dụng để dễ bảo trì và mở rộng tính năng trong tương lai.

</details>

---

## [v1.0.7] - 2026-12-22

### Improvements

- Choose what happens after selecting an area: capture immediately, blur text, or open Quick notes.
- Improved OCR detection of text inside buttons and other shapes, isolated digits, and punctuation.
- Improved brush handling of ellipses and reduced unintended blurring of icons and button edges.

<details>
<summary><b>Tiếng Việt — Tóm tắt thay đổi bản v1.0.7</b></summary>

### Cải tiến

- Chọn thao tác sau khi chọn vùng chụp: Chụp ngay, Quét làm mờ chữ hoặc Mở Ghi chú nhanh.
- Cải thiện khả năng nhận diện chữ trên nút và trong các hình khối khác nhau, chữ số đứng riêng và dấu câu.
- Cải thiện khả năng làm mờ dấu ba chấm bằng cọ, hạn chế làm mờ nhầm biểu tượng và viền nút.

</details>

---

## [v1.0.6] - 2026-12-21

### New

- Use the **Unblur** brush to restore parts of the original screenshot while editing.

### Improvements

- Improved OCR detection of Vietnamese diacritics, digits and text on colored backgrounds.
- Made single-word selection more precise to reduce accidental blurring of images and icons.
- The manual brush now connects adjacent text regions and matches their blur strength.
- Improved preservation of button backgrounds and borders.

<details>
<summary><b>Tiếng Việt — Tóm tắt thay đổi bản v1.0.6</b></summary>

### Tính năng mới

- Thêm cọ **Bỏ mờ (Unblur)**, cho phép khôi phục từng phần ảnh đã làm mờ ngay trong quá trình chỉnh sửa.

### Cải tiến

- Nâng cấp OCR, cải thiện khả năng nhận diện tiếng Việt có dấu, chữ số và văn bản trên nền màu.
- Tăng độ chính xác khi quét chọn từng từ, hạn chế làm mờ nhầm hình ảnh và biểu tượng.
- Cải tiến cọ làm mờ thủ công, tự động nối các vùng chữ liền kề và đồng bộ độ mờ.
- Cải thiện khả năng giữ nguyên nền và đường viền của các nút giao diện.

</details>

---

## [v1.0.5] - 2026-12-21

- Made small layout improvements to the Quick notes and OCR text blur toolbars.
- You can now blur the same text up to five times for a stronger effect.

<details>
<summary><b>Tiếng Việt — Tóm tắt thay đổi bản v1.0.5</b></summary>

<br />

- Tinh chỉnh giao diện thanh Ghi chú nhanh và thanh làm mờ chữ OCR.
- Cho phép quét lại cùng một vùng chữ tối đa 5 lần để tăng độ mờ.

</details>

---

## [v1.0.4] - 2026-12-21

- Fixed a bug that could cause the app to close unexpectedly after taking a screenshot.

<details>
<summary><b>Tiếng Việt — Tóm tắt thay đổi bản v1.0.4</b></summary>

<br />

- Sửa lỗi có thể khiến ứng dụng tự thoát sau khi chụp ảnh.

</details>

---

## [v1.0.3] - 2026-12-20

- Improved the layout of the toolbars before and after capture.
- Fixed a few other minor issues.

<details>
<summary><b>Tiếng Việt — Tóm tắt thay đổi bản v1.0.3</b></summary>

<br />

- Tối ưu hiển thị các thanh chọn trước và sau khi chụp.
- Sửa một số lỗi nhỏ khác.

</details>

---

## [v1.0.2] - 2026-12-20

### New features
- **OCR Blur:** Drag over a screenshot to blur text and numbers while leaving images and icons intact where possible. Hold the right mouse button and brush over any missed text.
- Built-in offline OCR for Vietnamese and English.
- Choose smooth blur or a 4, 8, 12 or 16 px mosaic.
- Go over the same text twice for stronger blur.
- Press Ctrl+Z to undo one stroke at a time.

### Interface
- The capture toolbar now has a subtle glow matching the Smart Select border, making it easier to distinguish from Windows Snipping Tool.

### Fixes and reliability
- If a finished recording cannot be saved to the selected folder, the app keeps the MP4 and shows its temporary location.
- Fixed a misleading “Video copied” message when automatic copying was off or copying to the clipboard failed.
- The updater verifies the downloaded file and restores the previous version if the new one fails to launch.

<details>
<summary><b>Tiếng Việt — Tóm tắt thay đổi bản v1.0.2</b></summary>

<br />

### Tính năng mới
- **OCR Blur:** Sau khi chụp, chỉ cần quét chọn vùng cần che. Phần mềm tự nhận diện và làm mờ chữ, số, hạn chế ảnh hưởng đến hình ảnh và biểu tượng. Giữ chuột phải và rê cọ để làm mờ phần chữ còn sót.
- Tích hợp OCR nhận diện tiếng Việt và tiếng Anh ngay trên máy, không cần Internet.
- Chọn hiệu ứng Mịn hoặc Pixel với kích thước ô 4, 8, 12 hoặc 16 px.
- Quét lại cùng phần chữ để tăng độ mờ.
- Nhấn Ctrl+Z để hoàn tác từng nét.

### Cải tiến giao diện
- Thanh công cụ chụp có viền tỏa sáng nhẹ cùng màu với Smart Select, giúp bạn dễ phân biệt với Snipping Tool của Windows.

### Sửa lỗi và cải thiện độ ổn định
- **Lưu video:** Nếu không lưu được bản ghi đã hoàn tất vào thư mục đã chọn, phần mềm giữ lại tệp MP4 và hiển thị đường dẫn để bạn mở hoặc sao chép sang nơi khác.
- **Sao chép video:** Sửa lỗi báo “Đã sao chép video” khi bạn đã tắt tính năng tự sao chép hoặc khi thao tác sao chép vào Clipboard thất bại.
- **Cập nhật:** Kiểm tra tệp tải về trước khi cài đặt và khôi phục phiên bản cũ nếu không khởi chạy được bản mới.

</details>

---

## [v1.0.1] - 2026-12-14

### Fixed
- Fixed slow or stuck Snipping Tool image opening.

<details>
<summary><b>Tiếng Việt — Tóm tắt thay đổi bản v1.0.1</b></summary>

<br />

### Sửa lỗi
- Sửa lỗi mở Snipping Tool chậm.

</details>

---

## [v1.0.0] - 2026-12-13

### Added
- **Capture Inside Administrator Apps:** The app now runs with Administrator permissions by default (with silent Windows login startup when **Start with Windows** is enabled), so `PrintScreen`, `Win + Shift + S`, and custom shortcuts work directly inside elevated windows such as **CrystalDiskInfo**, **Task Manager**, **Registry Editor**, and Admin terminals without clicking the Taskbar first.
- **Quick Language & Theme Buttons:** Added a `[VI / EN]` language switch button next to **Update** and the **Light / Dark / System** button at the bottom of the sidebar, synced two-way with **General** settings.

### Changed
- **Reorganized 5-Tab Settings by Usage Flow:** Separated feature settings and visual styling into 5 clear tabs (**Shortcuts**, **Screenshot**, **Recording**, **Appearance**, **General**) with a 20% taller window so every tab fits cleanly in view:
  - **Single-Choice Post-Capture Actions:** Replaced overlapping switches with one clear choice after screenshots (**Click notification to open Snipping Tool** · **Open Snipping Tool immediately** · **Copy to Clipboard only** · **Create and save image immediately**) and after recordings (**Open Video Trim immediately** · **Create and save video immediately**).
  - **Separate Storage, Settings & About Groups:** Split file naming & folders into dedicated **Storage** sections, unified **Toolbar** naming across tabs, and enabled both **System Audio** and **Microphone** by default for screen recordings.

<details>
<summary><b>Tiếng Việt — Tóm tắt thay đổi bản v1.0.0</b></summary>

<br />

### Thêm mới
- **Chụp trực tiếp bên trong các phần mềm quyền Admin:** Mặc định chạy với quyền Administrator khi mở ứng dụng (và tự khởi động ngầm không hỏi lại UAC khi bật *Khởi động cùng Windows*), giúp nhấn `PrintScreen`, `Win + Shift + S` và các phím tắt chụp/quay trực tiếp ngay khi đang ở trong **CrystalDiskInfo**, **Task Manager**, **Registry Editor** hay Terminal Admin mà không cần nhấp ra Taskbar.
- **Nút đổi nhanh Ngôn ngữ `[VI / EN]` & Sáng/Tối:** Đặt cụm 3 nút gọn **`[Cập nhật]` · `[VI / EN]` · `[Sáng/Tối]`** ở góc dưới trái thanh bên, đồng bộ 2 chiều với mục **Chung**.

### Thay đổi
- **Sắp xếp lại toàn bộ Cài đặt 5 Tab theo đúng luồng sử dụng:** Tách bạch rõ phần tính năng và giao diện thành 5 mục (**Phím tắt** · **Chụp ảnh** · **Quay phim** · **Giao diện** · **Chung**) kèm tăng 20% chiều cao cửa sổ để hiển thị trọn vẹn không bị khuất:
  - **Chế độ chọn 1 trực quan sau khi chụp / quay:** Thay thế các công tắc rời dễ gây nhầm lẫn bằng danh sách chọn 1 rõ ràng cho **Sau khi chụp ảnh xong** (*Nhấn thông báo để mở Snipping Tool* · *Mở ngay Snipping Tool* · *Chỉ lưu vào Clipboard* · *Tạo và lưu ảnh ngay*) và **Sau khi quay xong** (*Mở trình cắt Video Trim ngay* · *Tạo và lưu video ngay*).
  - **Tách nhóm Lưu trữ, đồng nhất tên `Thanh công cụ` & bật sẵn thu âm:** Tách riêng nhóm **Lưu trữ ảnh/video**, nhóm **Lưu cài đặt** và **Giới thiệu** cho thoáng mắt; mặc định bật sẵn cả thu âm Loa máy lẫn Microphone khi quay màn hình.

</details>

---

## [v0.11.0] - 2026-12-13

### Added
- **Quick Annotations after Capture:** When the post-capture toolbar is enabled, you can highlight areas immediately without extra clicks:
  - **Highlight (`Box / Ellipse / Freehand`):** Draw a rounded rectangle or circle right away, or click the Highlight button once more (`R`) to switch to smooth freehand drawing.
  - **Thinking Box (`Note`):** Press at the target point and drag up or down to create a callout cloud with its pointer fixed on that spot. Supports full Unicode / Vietnamese input, `Ctrl + A` select-all, corner/edge resizing, `[×]` quick delete, `Delete` / `Backspace` on the border, and a right-click delete/edit menu.
  - **Undo & Redo:** Press `Ctrl + Z` and `Ctrl + Shift + Z` (or use the toolbar buttons) to step backward and forward through edits.
- **Capture Mouse Cursor in Screenshots:** Added an option in **Capture / Record** to include the mouse cursor in screenshots.

### Changed
- **Fixed Selection Area after Capture:** Moving the mouse inside a captured area no longer shifts the selection frame by accident. Use the corner or edge handles when you want to resize it.
- **Cleaner 5-Tab Settings & Quick Theme Switch:** Moved selection border settings into **Capture / Record** and toolbar theme settings into **After capture / rec**, added smooth mouse-wheel scrolling, and placed a compact **Light / Dark / System** switch button next to **Check for updates**.

### Fixed
- **Native `PrintScreen` Always Works after Exit:** Closing or force-ending the app in Task Manager now returns the `PrintScreen` key to Windows 11 immediately, with a single lightweight background process.

<details>
<summary><b>Tiếng Việt — Tóm tắt thay đổi bản v0.11.0</b></summary>

<br />

### Thêm mới
- **Ghi chú nhanh ngay sau khi chụp** (khi bật chế độ *Hiện thanh chỉnh sửa*):
  - **Khoanh vùng (`Khung vuông / Khung tròn / Khoanh tự do`):** Chụp xong có thể kéo khoanh ngay lập tức; bấm nút **Khoanh** thêm 1 lần nữa (phím `R`) để chuyển sang vẽ tay tự do mượt.
  - **Ghi chú đám mây (`Thinking Box`):** Nhấn chuột ngay tại điểm cần chỉ (đầu nhọn) rồi kéo lên hoặc kéo xuống để tạo hộp chữ; hỗ trợ gõ tiếng Việt có dấu, `Ctrl + A` chọn toàn bộ chữ, kéo góc/cạnh đổi kích thước, bấm nút `[×]`, bấm viền nhấn `Delete` / `Backspace` hoặc chuột phải để sửa/xóa nhanh.
  - **Tiến / Lùi thao tác:** Nhấn `Ctrl + Z` và `Ctrl + Shift + Z` (hoặc nút trên thanh công cụ) để hoàn tác và làm lại khi khoanh nhầm.
- **Chụp kèm con trỏ chuột:** Thêm tùy chọn giữ con trỏ chuột trong ảnh chụp tại mục **Khi chụp / quay**.

### Thay đổi
- **Cố định vùng chọn sau khi chụp:** Rê kéo bên trong vùng đã chụp không còn làm lệch khung chọn; khi cần đổi kích thước chỉ việc kéo ở 4 góc hoặc cạnh biên.
- **Gộp gọn cài đặt thành 5 mục & Nút đổi Sáng/Tối nhanh:** Đưa tùy chỉnh khung viền về đúng mục **Khi chụp / quay** và **Sau khi chụp / quay** (hỗ trợ cuộn chuột mượt), đồng thời đặt nút đổi giao diện **Sáng / Tối / Theo Windows** ngay cạnh nút **Kiểm tra cập nhật**.

### Sửa lỗi
- **Trả lại phím `PrintScreen` gốc tức thì trong mọi tình huống:** Dù thoát phần mềm bình thường hay tắt cưỡng bức bằng *End Task* trong Task Manager, phím `PrintScreen` gốc của Windows 11 luôn hoạt động lại ngay lập tức (ứng dụng nay chỉ chạy gọn 1 tiến trình duy nhất).

</details>

---

## [v0.10.1] - 2026-12-06

### System Tray Overflow Fix
- **Respect Hidden Tray Overflow (`^`):** Removed post-capture / post-recording tray re-promotion and updated `promote_tray_icon_visibility()` to set `IsPromoted = 1` **only once on a brand-new install** (when `IsPromoted` has never been created in `HKCU\Control Panel\NotifyIconSettings`). Once you drag the tray icon into the hidden overflow flyout (`^`, `IsPromoted = 0`), it stays hidden permanently across screenshots, recordings, and system restarts.

<details>
<summary><b>Tiếng Việt — Tóm tắt thay đổi bản v0.10.1</b></summary>

<br />

- **Sửa lỗi icon System Tray tự nhảy ra ngoài sau khi chụp / quay:** Bỏ lệnh ép hiện lại icon sau mỗi lần chụp/quay và chỉ đặt `IsPromoted = 1` duy nhất ở lần chạy đầu tiên trong đời của tệp `.exe`. Khi bạn đã kéo icon vào ngăn ẩn `^` trên Taskbar, phần mềm giữ nguyên vị trí đó vĩnh viễn qua mọi lần chụp, quay và khởi động lại máy.

</details>

---

## [v0.10.0] - 2026-12-06

### Multi-Window Smart Select (`Ctrl + Click`) & Portable Autostart Self-Healing
- **Multi-Window Capture (`Ctrl + Click`):** In **Smart Select** and **Window** screenshot modes, hold **`Ctrl` + Left-click** to select multiple windows (`#1`, `#2`...; `Ctrl + Click` again on any selected window to deselect it).
  - Releasing `Ctrl` keeps all selected windows highlighted at 100% brightness for review while dimming non-selected background clutter; press **`Enter`** (or use the post-capture toolbar) to finalize.
  - Preserves the exact on-screen overlap between selected windows while turning **all areas outside the selected windows 100% transparent** (`4×4 MSAA SDF` rounded-corner matting + optional unified DWM drop shadow).
  - Added a dedicated toggle **Hold Ctrl + Click to select multiple windows** right inside the **Shortcuts** (`Phím tắt`) tab so the feature is easy to discover and toggle on/off.
- **Portable `.exe` Relocation Self-Healing (`Start with Windows`):**
  - Moving `WinPrintScreenEnhance.exe` from folder A to folder B and launching it (even while an older tray instance from folder A is still running) now automatically hands over to the new instance and updates `HKCU\...\Run\WinPrintScreenEnhance` + the `smartsnip:` toast protocol to path B.
  - If the `.exe` registered in `Run` is deleted/moved without launching the new copy — or disabled in Windows Task Manager (`StartupApproved\Run`) — **Start with Windows** automatically cleans up / reflects the disabled state accurately.

<details>
<summary><b>Tiếng Việt — Tóm tắt thay đổi bản v0.10.0</b></summary>

<br />

- **Chụp nhiều cửa sổ bằng `Ctrl + Click` (Nền ngoài tự động trong suốt 100%):** Ở chế độ **Chụp thông minh** và **Chụp cửa sổ**, giữ **`Ctrl` + Nhấp chuột trái** để chọn lần lượt nhiều cửa sổ (`#1`, `#2`...; `Ctrl + Click` lại vào cửa sổ đã chọn để bỏ chọn). Buông `Ctrl` vẫn giữ sáng các cửa sổ đã chọn để xem lại rồi nhấn **`Enter`** (hoặc bấm thanh hậu kỳ) để chốt ảnh PNG tách sạch toàn bộ phần nền thừa bên ngoài thành **trong suốt 100%** (kèm công tắc bật/tắt ngay trong Tab **Phím tắt**).
- **Tự chữa lành / tự hủy `Khởi động cùng Windows` khi dời tệp `.exe` Portable:** Khi di chuyển tệp `.exe` từ thư mục A sang thư mục B rồi mở lại (kể cả lúc bản ở A còn chạy ngầm dưới khay hệ thống), phần mềm tự động chuyển giao sang bản ở B và cập nhật khóa `Run` + giao thức Toast sang đường dẫn B mới; nếu xóa tệp ở A mà không mở lại hoặc tắt từ Task Manager (`StartupApproved\Run`), công tắc khởi động cùng Windows tự động hủy / phản ánh đúng trạng thái tắt.

</details>

---

## [v0.9.9] - 2026-12-06

### Built-in Screen Recording with Smart Select
- **Smart Select for Video Recording:** Screen recording is now built directly into **Win PrintScreen Enhance** with full **Smart Select** support. Switch to `[🎥]` on the top bar (or use the dedicated Screen Recording shortcut) and select your recording area the same way you take screenshots:
  - **Left-click once** to snap cleanly to any window under the cursor (scroll the mouse wheel to step into inner content panels).
  - **Press and drag** anywhere to select a custom rectangular region, or click **`[⛶]`** to select the full screen.
  - Switch freely between **`[📷 Screenshot]`** and **`[🎥 Screen Recording]`** in `0 ms` without losing your selected frame, and fine-tune edges with the 8 resize handles before pressing **Start** (`Enter`).
- **Hardware-Accelerated MP4 (`H.264 + AAC`) & Live Controls:**
  - Records `30 FPS` H.264 video and `48 kHz` stereo AAC audio via Windows Media Foundation & WASAPI without external dependencies (`~1.4 MB` single `.exe` preserved).
  - Live toggles for **System Audio (loopback)** and **Microphone** both before and during recording (microphone only opens when unmuted so Bluetooth headsets stay in high-quality stereo mode), **Pause / Resume** with zero audio/video drift, and a toggle to **Show or hide the mouse cursor** when recording.
  - Floating recording toolbar (`[● MM:SS] · [🔊] [🎙️] · [⏸] [⏹ Stop] · [🗑]`) and outer region frame use `WDA_EXCLUDEFROMCAPTURE`, staying completely invisible in the recorded video even if dragged across the capture area.
- **Native Windows 11 Post-Recording Flow (`Video Trim` + Clipboard):**
  - Stopping a recording copies the `.mp4` file directly to the Clipboard (`Ctrl + V` into chat apps or Explorer), saves to Windows 11's native **`Videos\Screen Recordings`** folder, sends a native Windows 11 Hero notification, and opens straight into Windows 11's built-in **Video Trim** editor.

### Settings, Appearance & System Integration
- **Independent Photo & Video Workflows:** Renamed and reorganized **Capture / Record** (`Khi chụp / quay`) and **After capture / rec** (`Sau khi chụp / quay`) with separate default folders (**`Pictures\Screenshots`** for `.png` and **`Videos\Screen Recordings`** for `.mp4`). Video Trim opens automatically after recording by default without affecting your fast Clipboard-only screenshot setup.
- **Separate Screenshot & Recording Borders:** Added independent border color pickers for Screenshot (`#0078D4`) and Screen Recording (`#F43F5E`), sharing solid/dashed border styles and adjustable border glow (default updated to **`40%`**).
- **Tray Pause & Guaranteed Shortcut Restoration:** Added **Pause Win PrintScreen Enhance** and **Start with Windows** toggles to the system tray menu, a **Quit app** button in Settings, and immediate restoration of native Windows 11 `PrintScreen` / `Win + Shift + S` shortcuts whenever paused or exited.

<details>
<summary><b>Tiếng Việt — Tóm tắt thay đổi bản v0.9.9</b></summary>

<br />

- **Tích hợp Quay màn hình MP4 trực tiếp kèm Smart Select:** Chế độ quay video `[🎥]` nay được xử lý trực tiếp ngay trong phần mềm với đầy đủ sức mạnh của **Smart Select** — nhấp chuột trái 1 lần để bắt khít cửa sổ (lăn chuột thu hẹp vào khung con), kéo thả để chọn vùng tùy ý, bấm `[⛶]` chọn toàn màn hình, gạt qua lại `0 ms` giữa `[📷 Chụp ảnh]` và `[🎥 Quay phim]` mà vẫn giữ nguyên khung đã chọn, kèm 8 điểm kéo tinh chỉnh biên trước khi bấm **Bắt đầu**.
- **Nén phần cứng H.264/AAC & Thanh điều khiển tàng hình:** Ghi hình `.mp4` `30 FPS` + âm thanh `48 kHz` Stereo AAC (bật/tắt nóng **Âm thanh hệ thống** và **Microphone**, **Tạm dừng / Tiếp tục** không lệch tiếng, tùy chọn **Hiển thị con trỏ chuột khi quay**). Khung viền vùng quay và thanh điều khiển nổi tự động tàng hình khỏi video kết xuất.
- **Kết nối liền mạch hậu kỳ gốc Windows 11:** Bấm **Dừng** tự động chép tệp `.mp4` vào Clipboard, lưu vào thư mục gốc **`Videos\Screen Recordings`**, hiện thông báo Windows 11 kèm ảnh xem trước và mở thẳng trình cắt **Video Trim** gốc của Windows.
- **Tách riêng cài đặt & thư mục lưu Ảnh / Video:** Tách độc lập thư mục lưu ảnh (`Pictures\Screenshots`) và video (`Videos\Screen Recordings`), tách màu viền chụp ảnh (`#0078D4`) và quay phim (`#F43F5E`) với mức Glow mặc định **`40%`**, đồng thời bổ sung nút **Tạm dừng** ở khay hệ thống & **Thoát ứng dụng** trả lại ngay 100% phím chụp gốc cho Windows.

</details>

---

## [v0.9.3] - 2026-12-03
- **Glow Thickness Slider (`0% – 100%`):** Added a Fluent slider under **Appearance -> During capture -> Glow thickness**, automatically disabled when **Border glow effect** is turned off.
- **Clean Hyperlinks in About Tab:** Replaced boxed buttons and raw URLs on the **About** page with clickable hyperlinks (**GitHub** · **Releases** · **Issues**).

## [v0.9.2] - 2026-12-03
- **Capture-Flow Appearance Layout (`Before -> During -> After`):** Organized **Appearance** and **Capture** settings chronologically into App Theme, During Capture, and After Capture cards.
- **One-Click Sidebar Update Button:** Moved **Check for updates** to the bottom-left sidebar with live `%` progress.

## [v0.9.1] - 2026-12-02
- **Initial Public Release:** Standalone Rust screen capture utility for Windows 11 with **Smart Select**, 4×4 MSAA rounded-corner matting, per-mode hotkeys, customizable Smart Select border & glow, 4 post-capture toolbar styles, SHA-256 self-updater, and English / Vietnamese UI.
