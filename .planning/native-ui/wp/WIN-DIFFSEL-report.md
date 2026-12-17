# WIN-DIFFSEL: chọn chữ mức ký tự trong DiffView (Win)

Trạng thái: PARTIAL. CHƯA COMPILE, CHƯA CHẠY TEST (cấm build, ổ cứng gần đầy). Chỉ kiểm cú pháp bằng `rustfmt --check` (parse sạch cả 12 file) và `node scripts/native-arch-check.mjs` (không vi phạm mới; còn `generated.rs` 4122 dòng có sẵn).

## Đã đổi
- Mới `apps/win/src/ui/kit/diff_select.rs` (241 dòng) + `diff_select/tests.rs`: logic thuần. `TextPos {item, col(byte)}`, `DiffSel {anchor, head}`, `boundaries / snap_floor / snap_nearest` (grapheme tự viết: dấu kết hợp NFD tiếng Việt, VS16, ZWJ emoji, cờ cặp RI, da emoji, `\r\n`, tag chars), `word_range`, `select_word / select_line / rows_sel / select_all`, `span`, `selection_text` (chỉ duyệt đoạn chọn, bỏ Gap / Fold), `step_head`, `edge_rows` (tốc độ tự cuộn), `selection_valid`. 16 unit test, gồm 20 000 hàng.
- `ui/kit/diffview.rs`: `RowPaint.text_sel`, `select_color`, `text_left`, `col_at_x` (dùng `shape_line` + `closest_index_for_x` giống `code_editor`, rồi snap grapheme), 2 test.
- `ui/kit/code.rs`: `LineExt.select` (nền chọn đè mark, đi qua `merge_highlights`).
- `ui/kit/code_view.rs`: `CodeScroll::offset_x`, `CodeScroll::reveal` (Nearest).
- `ui/kit/mod.rs` (ngoài glob phạm vi, bắt buộc để đăng ký): `mod diff_select` + re-export.
- Mới `features/changes/text_sel.rs` (249 dòng): `TextSel` state, nhấn / kéo / bấm đúp / bấm ba / Shift+bấm, Ctrl+C, Ctrl+A, Esc, tự cuộn bằng 1 Task chỉ sống khi đang kéo (60 ms), `text_stage` (canvas lấy bounds + bấm chỗ trống bỏ chọn).
- `features/changes/{render.rs, render_inline.rs, render_diff.rs, view.rs, mod.rs}`: nối handler hàng (mouse down / move), root (move / up / up_out), `on_key` nhận `window`, `click_item` bỏ qua khi đang có đoạn chọn, menu Copy "Phần chọn" ưu tiên đoạn chữ, reset khi `select` xong / `expand_fold`.
- Mới `apps/win/tests/diff_select.rs`: 4 test (select all = copy_all, cột một phần + chọn ngược, caret / stale = không copy, reload / clear bỏ chọn).

## Tiêu chí (brief)
| Tiêu chí | Kết quả |
|---|---|
| Kéo chọn theo ký tự qua nhiều dòng | Có (chế độ không wrap). CHƯA CHẠY |
| Bấm đúp = từ, bấm ba = dòng | Có |
| Shift+bấm nới | Có khi đã có đoạn chọn chữ; chưa có thì giữ hành vi cũ (Shift+bấm nới dải hàng ghi chú) |
| Esc / bấm chỗ trống bỏ chọn | Có (Esc chỉ khi diff đang focus và không có menu / confirm / ctx mở) |
| Ctrl+A / Ctrl+C chỉ khi focus ở diff | Có (`focus.is_focused(window)`); Ctrl+C copy chữ thuần, không số dòng / +/- / gutter |
| Tự cuộn khi kéo quá mép | Có, Task chỉ khi đang kéo; đi theo hàng, không cần hit-test theo y |
| Gap / header hunk không vào copy | Có (chỉ `DiffItem::Row`) |
| Chọn qua add + del, copy theo thứ tự hiện | Có |
| Menu Copy copy đoạn chọn | Có |
| Grapheme (Việt, CJK, emoji, tab) | Có, qua `boundaries` + test; không dùng crate mới |
| Không phá ghi chú / revert / F7 / fold | Giữ: click thường (không kéo) vẫn chạy `click_item`; nút revert / F7 / fold không đổi |
| Reload / đổi file bỏ chọn | Có (`tsel.reset()` trong `select`, `expand_fold`) |
| Hiệu năng | list ảo hoá giữ; move chỉ vẽ lại khi (hàng, x) đổi và đoạn chọn đổi; chuỗi copy dựng lúc copy (menu chuột phải dựng sẵn khi mở, như copy block / all có sẵn); hit chỉ shape 1 dòng |
| Có ảnh / nhìn | CHƯA NHÌN |

Tiêu chí chưa đạt hẳn: (1) chế độ wrap: chỉ chọn theo cả hàng (không hit-test ký tự vì chỉ có `ShapedLine` một dòng); (2) không vẽ vạch xuống dòng cho hàng trống được chọn; (3) mở fold xoá đoạn chọn (chỉ số item dịch).

## Điểm nghi ngờ khi compile
- `text_sel.rs`: `ev.dragging()`, `ev.click_count`, `ev.modifiers.shift / alt` (dạng đã có ở `term/input.rs`, `code_editor.rs`); `cx.spawn(async move |this, cx| { loop { cx.background_executor().timer(..).await; this.update(cx, ..) } })` (dạng như `view.rs` / `root_launch.rs`); `canvas(|b,_,_| b, move |b,_,_,_| slot.set(b))` (dạng `code_editor.rs`).
- `render.rs`: `on_mouse_up_out(MouseButton::Left, cx.listener(|this, _: &MouseUpEvent, _, cx| ..))` giống `code_editor.rs`; `on_key` nhận `&Window` từ closure `&mut Window` (reborrow).
- `diffview.rs`: `window.text_system().shape_line(.., Type::SM, &[run], None).closest_index_for_x(x)` y như `code_editor.rs::pos_at`.
- Giả định gpui (không có nguồn gpui-pre ở máy): `on_mouse_move` / `on_mouse_down` của hàng chỉ nổ khi con trỏ nằm trên hàng đó (hover); nếu không đúng thì hàng bất kỳ sẽ đặt `head` sai. Chỗ này cần thử tay đầu tiên.
- Giả định bố cục: lề trái chữ = 2 x `GUTTER` + (`CODE_ROW` nếu có cột nút revert) + `LG`, trục x cuộn ngang lấy từ `base_handle.offset().x` như `code_editor`. Nếu lệch vài px khi thử tay thì chỉnh `diff_text_left`.
- `tests/diff_select.rs`: `view.read_with(cx, ..)` với `&VisualTestContext` trong `ascii_row` (đổi sang `&mut` nếu compiler đòi).

## Chạy sau khi được phép build
`cargo test --locked -j 6 diff_select` và `cargo test --locked -j 6 --test diff_select --test diff_inline --test ui_round4 --test ui_round5` trong `apps/win`.
Thử tay: mở Changes có diff, kéo chọn qua dòng add / del, Ctrl+C dán thử; bấm đúp / ba; Shift+bấm; kéo xuống dưới mép (cuộn); Esc; bấm dòng (không kéo) vẫn mở ô ghi chú; gõ Ctrl+C trong ô ghi chú KHÔNG copy diff; đổi file / reload bỏ chọn; bật wrap (Alt+Z) chọn theo hàng.

## Ngoài phạm vi
- `features/changes/comments.rs` có 1 dòng sửa của gói khác, không đụng. `ui/kit/mod.rs` sửa 2 dòng đăng ký (không thuộc glob `diff*|code*`).

## Đề xuất
- `.code_index/win-kit.md`: `diff_select` (TextPos / DiffSel, boundaries, selection_text, step_head, edge_rows), `diffview::{col_at_x, text_left, select_color}`, `CodeScroll::{reveal, offset_x}`, `LineExt.select`. `.code_index/win-git.md`: `changes/text_sel` (TextSel, drag + autoscroll Task, diff_key).
- Commit: `feat(win): character-level text selection and Ctrl+C copy in inline diff (WIN-DIFFSEL)`

## Vòng 1 (review: 3 MED + LOW), vẫn CHƯA COMPILE, CHƯA CHẠY TEST
- MED 1 (kéo ra ngoài cửa sổ): repo KHÔNG có mẫu `window.on_mouse_event` (rg không thấy), nên làm mức tối thiểu: `note_mouse` lưu vị trí + `hold` (-1 / +1 khi con trỏ nằm trong 1 hàng sát mép trên / dưới vùng diff). Tick tự cuộn dùng `edge_rows`, nếu 0 thì dùng `hold`, nên rời cửa sổ vẫn cuộn tiếp theo hướng cuối. Dừng khi nhả chuột (`on_mouse_up` / `up_out` -> `finish_drag`) hoặc move báo hết giữ nút. CHƯA có dừng khi mất focus cửa sổ (không có window ở Task). Phụ tác dụng: kéo chọn ngay ở hàng sát mép cũng cuộn 1 hàng / 60 ms.
- MED 2 (bấm đúp): `text_down` với `click_count >= 2` và đoạn chọn không rỗng: nếu ô ghi chú rỗng thì `clear_selection` (đóng ô + bỏ dải dòng do lần bấm 1 mở); có chữ gõ dở thì giữ nguyên. Không timer.
- MED 3 (Shift+bấm): `plan_press(has_text, shift, clicks, wrap) -> Press {Grow, Line, Word, Caret}` thuần; `Grow` đặt cờ `handled`, `click_item` gọi `take_handled()` nên không nới dải ghi chú kể cả khi bấm đúng điểm neo (đoạn thành rỗng). Không có đoạn chữ: `Caret`, `handled=false`, đi tiếp nhánh nới dải dòng cũ. Test `press_plan_covers_shift_...`, `handled_flag_is_consumed_once...` (nhánh gpui thật cần thử tay).
- LOW 4: `step_head` kéo quá dòng cuối / đầu thì chọn tới hết / đầu dòng hiện tại (test cập nhật).
- LOW 5: Esc bỏ cả đoạn chữ và dải dòng ghi chú (`clear_selection`).
- LOW 6: menu chuột phải chỉ giữ `CopyWhat` (Line / Selection / Block / All), chuỗi dựng lúc bấm; hiện mục "Phần chọn" bằng kiểm tra rẻ `has_text_selection()` / `sel_range()`.
- LOW 7: `snap_floor` chuyển vào `diff_select/tests.rs`.
- LOW 8: hàng `\ No newline at end of file` (`DiffKind::Note`) bỏ khỏi `selection_text`, `DiffModel::copy_text` (copy block / tất cả), và chọn theo hàng ghi chú; thêm test `note_rows_never_enter_the_copied_text`.
- Bỏ qua có chủ ý: Hangul jamo ghép, dấu Ấn Độ (Indic ZWJ / virama) chưa gộp grapheme.
- Chuẩn hoá lại CRLF cho `render_inline.rs` (file gốc CRLF). `native-arch-check` không thêm vi phạm; rustfmt parse sạch.
