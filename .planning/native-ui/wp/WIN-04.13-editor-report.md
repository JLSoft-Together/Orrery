# WIN-04.13 editor + minimap (nửa win, phần còn lại)

## Làm được
- `kit/editor_buf.rs`: `Buffer` (Vec dòng LF, CRLF chuẩn hoá khi nạp), `Pos {line, col byte}`, `replace`, đổi byte / UTF-16 / vị trí, prev / next, indent, word.
- `kit/editor_state.rs` (+ `editor_state/ime.rs`, `editor_state/tests.rs`): `EditorState` thuần: selection (anchor / head), gõ, Enter giữ thụt lề tới caret, Tab = 4 space, backspace / delete (nối dòng), cut / copy text, undo / redo (gom nhóm: chuỗi gõ liền nhau, chuỗi xoá liền nhau; di chuyển caret tách nhóm; max 500 nhóm, undo khôi phục selection), di chuyển (goal column, smart Home, page, doc start / end, shift mở rộng), select all / word / line, IME marked text (`mark` / `commit` / `unmark`, cả quá trình soạn = 1 bước undo). Log `Change {start, old, new}` để đồng bộ `CodeSyntax::edit`.
- `kit/editor_keys.rs`: bảng phím -> thao tác thuần, test riêng.
- `kit/code_editor.rs`: `CodeEditor` (Render + `EntityInputHandler` + `ElementInputHandler`): `uniform_list` chỉ dựng dòng nhìn thấy, gutter, caret đo bằng `shape_line` (đúng cả chữ rộng / dấu), selection tô nền qua `merge_highlights`, marked text nền riêng, chuột (click, shift-click, kéo, double = từ, triple = dòng), cuộn giữ caret trong khung, copy / cut / paste qua clipboard GPUI, highlight tăng dần qua `CodeSyntax::edit` (engine không phải tree thì dựng lại). Sự kiện `EditorEvent::Changed`. API: `new`, `set_text`, `text`, `caret`, `visible`, `seek`.
- Minimap gắn Files viewer: `CodeScroll::visible(wrap)` (`visible_rows` thuần) cấp range hàng đang thấy; `FilesView` giữ `mini_base` (tính nền cùng lúc đọc file) + `mini` (dòng match tìm kiếm tô `Match`); click dải gọi `FilesView::seek`.
- Màu qua token theme, không thêm chuỗi UI mới (không cần i18n), không comment, không timer mới.

## File
`apps/win/src/ui/kit/{code_editor,editor_buf,editor_state,editor_keys,code_view,mod}.rs`, `apps/win/src/ui/kit/editor_state/{ime,tests}.rs`, `apps/win/src/features/files/{view,render}.rs`, `apps/win/tests/{code_editor,ui_round3}.rs`, `.code_index/win-kit.md`.

## Test
- `cargo test --locked -j 3` (apps/win): 662 lib + toàn bộ tests/ xanh (mới: 6 test `tests/code_editor.rs` chạy trong cửa sổ GPUI test: gõ / Enter indent / undo / redo / select all, shift+mũi tên thay chọn, IME, file 20k dòng chỉ dựng hàng thấy; unit buffer / state / keys / `visible_rows`; `ui_round3` kiểm minimap rows + dòng match + seek).
- `cargo clippy --locked -j 3 --all-targets -- -D warnings`: sạch. `node scripts/lint-feedback.mjs`: 227 file, 0 vi phạm. `node scripts/index-check.mjs`: ok 119 file.

## Số đo S7 (debug, máy dev, cửa sổ headless, không release)
- File 20k dòng ngắn (~220 KB, trong ngưỡng 400k ký tự highlight):
  - mở (tạo state + CodeSyntax + highlight 60 dòng đầu): 22.9 ms; mở gồm frame đầu trong cửa sổ: 23.4 ms. Ngưỡng 300 ms: đạt (debug).
  - gõ 1 ký tự giữa file + reparse tăng dần + highlight lại 50 dòng: avg 3.1 ms, worst 4.1 ms (thuần); gõ + frame cả cửa sổ: avg 3.7 ms, worst 5.0 ms. Ngưỡng 16 ms: đạt (debug).
- File 20k dòng dài (~700 KB): vượt ngưỡng highlight (`MAX_HIGHLIGHT_CHARS` 400k) nên plain: mở + frame đầu 8.1 ms, gõ + frame avg 0.5 ms, worst 0.8 ms.
- Chưa đo: release, GPU thật / frame present thật, IME thật của OS (chỉ test gọi trực tiếp handler), cuộn nhanh trên file lớn.

## Lệch spec / chưa làm
- Editor chưa gắn màn nào: Files viewer vẫn read-only (chưa có spec lưu file / nút sửa); `CodeEditor` là widget Kit để SPEC-08a ghép.
- Phím tắt editor xử lý trong `on_key_down` như `TextInput` / `TextArea` hiện có (project chưa có registry keymap cho editor); chưa có find / replace trong editor, multi-cursor, cuộn ngang theo caret, wrap, bracket auto-close, Tab nhiều dòng.
- CRLF chuẩn hoá sang LF khi nạp vào editor (ghi file ngược cần đặt lại EOL ở lớp lưu).
- Minimap khi wrap bật: range thấy ước lượng theo dòng logic (hàng wrap cao hơn nên range hơi dư). Minimap chưa kéo (drag) thumb, chỉ click dải.
- Chưa snapshot ảnh (cổng chủ nhân). Diff (`changes`) vẫn lexer cũ.
