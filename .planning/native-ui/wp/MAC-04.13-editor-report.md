# MAC-04.13 editor (nửa mac, phần còn lại)

Ngày 2026-12-16. Chưa commit.

## Làm được
- `Kit/CodeEditorLogic.swift` (thuần, có unit test): `EditorIndent` (Enter giữ thụt lề tới caret, Tab = 4 space, smart Home), `UndoGrouper` (chuỗi gõ liền nhau = 1 nhóm, chuỗi xoá liền nhau cả backspace lẫn forward = 1 nhóm, paste / replace / Enter = nhóm riêng, caret di chuyển hoặc có selection tách nhóm, IME cả lần soạn = 1 nhóm, `maxGroups` 500), `HighlightWindow` (cửa sổ nhìn thấy +- 3000 UTF-16 căn theo dòng, `covers`, `shifted`), `LineIndex` (bảng đầu dòng, `apply(old:replacement:)` cập nhật tăng dần khỏi quét lại cả file).
- `Kit/CodeEditorTextView.swift`: `EditorTextView: NSTextView` (TextKit 1). `NSUndoManager` riêng `groupsByEvent = false`, `levelsOfUndo = 500`, mở / đóng nhóm trong `shouldChangeText`; `undo` / `redo` đóng nhóm trước khi replay; `insertNewline`, `insertTab`, `moveToBeginningOfLine` / `moveToLeftEndOfLine` (smart Home); `setMarkedText` gộp cả lần soạn IME vào 1 nhóm. Selection, copy / paste, IME dùng của NSTextView.
- `Kit/CodeEditorCore.swift`: `EditorCore` giữ stack TextKit 1 (`allowsNonContiguousLayout`), `NSTextStorageDelegate.didProcessEditing` -> `IncrementalHighlighter.edit` (offset UTF-16 = NSString) + `LineIndex.apply`; edit bị từ chối thì `setText` lại. Tô màu bằng temporary attributes `.foregroundColor` chỉ vùng thấy + đệm, chạy lại khi cuộn, sửa, đổi palette. Quá `syntax_within_limit` thì plain. Màu / font / caret / selection từ `Palette` + `TypeStyle.mono`, không rẽ nhánh id theme.
- `Kit/CodeEditor.swift`: `CodeEditorModel` (`setText(_:path:)`, `text`, `caret`, `setCaret`, `seek(line:)`, `visible`, `lineCount`, `caretLine`, `isLimited`, `onChange`) + view `CodeEditor` (dòng `files.plain` khi limited + minimap cạnh editor, click / kéo seek, range thấy lấy từ clip view). Minimap ẩn khi `visible.count >= lineCount`; file <= 2000 dòng tính dải ngay, lớn hơn tính nền.
- Minimap ẩn khi file ngắn cho `CodeView`: `MinimapModel.fits`, `CodeView.hideWhenShort` (mặc định true; test ảnh cũ đặt false để giữ nguyên ảnh cũ). `CodePlainNotice` tách dùng chung.
- i18n `code.editor` (en, vi). Không comment, không timer mới (lint-feedback 0).

## File
`apps/mac/Sources/OrreryUI/Kit/{CodeEditor,CodeEditorCore,CodeEditorTextView,CodeEditorLogic,CodeView,Minimap}.swift`, `Sources/OrreryUI/Resources/Localizable.xcstrings`;
tests `Tests/OrreryUITests/{CodeEditorLogicTests,CodeEditorTests}.swift`, `Tests/OrreryUISnapshotTests/CodeViewSnapshotTests.swift` (thêm `CodeEditorSnapshotTests`, `hideWhenShort = false` ở helper cũ);
`.code_index/{mac-syntax,_meta}.md`.

## Test
- `node scripts/mac-core.mjs`: up to date. `swift test` (apps/mac): toàn bộ xanh (thêm 15 test logic + 14 test editor AppKit: gõ rồi undo = 1 bước, redo, caret tách nhóm, backspace liền = 1 bước, Enter giữ thụt lề, Tab, smart Home, setText xoá history, highlight tăng dần khớp parse mới, quá ngưỡng plain, model API, sự kiện Changed, seek, chuỗi en + vi, S7; 2 test snapshot mới).
- `node scripts/lint-feedback.mjs`: 227 file, 0 vi phạm. `node scripts/index-check.mjs`: xem cuối báo cáo.

## Số đo S7 (XCTest, debug Swift + core Rust debug, máy dev, không cửa sổ thật)
File 20k dòng `let a = N;` (289 KB, trong ngưỡng 400k):
- mở (setText + parse + tô cửa sổ + layout): 121 ms. Ngưỡng 300 ms: đạt (debug).
- gõ 1 ký tự giữa file + `edit` + tô lại cửa sổ + layout: avg 38.7 - 40.2 ms, worst 53.7 - 57.6 ms (2 lần chạy). Ngưỡng 16 ms: **chưa đạt trong debug**.
- Phân rã (lần đo riêng): `SyntaxHighlighter.edit` qua FFI ~32 ms (core Rust build debug, 1.2 GB `libffi_swift.a`), `highlight` cửa sổ 6000 UTF-16 ~3 ms, `LineIndex.apply` + refresh + publish ~0.003 ms, quét lại cả `LineIndex` trước khi sửa tăng dần ~17 ms. Phần Swift còn lại ~6 - 8 ms.
- Chưa đo: core release (cần `mac-core.mjs --release`, chủ nhân build), cửa sổ + GPU thật, IME thật của OS (test gọi trực tiếp NSTextView API), cuộn nhanh. Assert trong test chỉ chặn hồi quy (mở < 300 ms, gõ < 100 ms), không phải xác nhận S7.

## Lệch spec / chưa làm
- TextKit 1 thay vì TextKit 2: temporary attributes + non-contiguous layout ổn định và dễ đo; R3 C9 ghi "chỉ đo TextKit 2" nên số S7 ở trên là TextKit 1, chủ nhân quyết có thử TextKit 2 không.
- Undo: Enter có indent được tính là nhóm riêng (như paste); khác win chưa rõ vì win gom theo từng ký tự. undo của NSTextView chọn lại vùng bị đổi, không khôi phục selection chính xác như win.
- Editor chưa gắn màn nào (Files viewer vẫn read-only, chưa có spec lưu); chưa gutter số dòng, find / replace, wrap, bracket auto-close, Tab nhiều dòng, smart Home khi giữ Shift.
- Minimap `CodeView`: hộp vùng thấy vẫn ước lượng `viewport / Size.codeRow`; ẩn khi file ngắn dùng cùng ước lượng.
- Ngoài phạm vi, không phải con sửa: `apps/mac/Sources/OrreryUI/Theme/PaneChrome.swift` và 4 ảnh `PaneChromeSnapshotTests/*.png` đang ở trạng thái modified trong working tree (phiên khác).

## Ảnh chờ duyệt (mới, không ghi đè ảnh cũ)
`apps/mac/Tests/OrreryUISnapshotTests/__Snapshots__/CodeViewSnapshotTests/`
- `testEditorSyntax.orrery-dark.png`, `testEditorSyntax.orrery-light.png`
- `testEditorLongShowsMinimap.orrery-dark.png`, `testEditorLongShowsMinimap.orrery-light.png`

Ảnh con tự xem lúc test chỉ là reference của test (không có ảnh tạm).
