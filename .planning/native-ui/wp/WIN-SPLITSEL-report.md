# WIN-SPLITSEL: chọn chữ trong diff 2 cột (Split)

Trạng thái: DONE (còn 1 mục CHƯA, xem cuối). Đã compile, đã chạy test, đã nhìn ảnh.

## Đã đổi
- Mới `ui/kit/split_select.rs` (4 unit test): `side_items` / `split_items` đổi mỗi cột thành `Vec<DiffItem>`, chỉ số item = chỉ số hàng. Line thành Row (đã trim CR), Fold thành Fold, Pad / Note / Gap thành `Gap` (không có chữ, không vào chữ chép). Dùng lại nguyên `diff_select`.
- `features/changes/model_inline.rs`: `DiffBuild.split_items: Arc<SplitItems>` dựng ở nền cùng split.
- `features/changes/sel_state.rs` (mới, tách từ `text_sel.rs`): `TextSel` thêm `side`, `last`, `panes[2]`, `region()`.
- `features/changes/text_sel.rs`: `text_press` / `text_drag` nhận `Option<Side>` (Inline gọi với None), Ctrl+A chọn cột bấm gần nhất, tự cuộn theo bounds cột + `SplitScroll::reveal`.
- `features/changes/render_split.rs`: hàng Line gắn `on_mouse_down` / `on_mouse_move`, vẽ nền chọn, canvas đo bounds từng cột, `expand_split_fold` xoá chọn, `split_click` bỏ qua khi vừa kéo chọn.
- `ui/kit/split_diff.rs`: `SplitPaint.text_sel`, `SplitScroll::{reveal, top}`. `ui/kit/mod.rs`: export.
- Cảnh chụp `win-diff-split-select` (`tools.rs`, `scenes.json`).

## Lỗi layout thật đã tìm ra và sửa (báo main)
Canvas đo bounds đặt là `absolute().size_full()` thiếu `top_0().left_0()`. Trong khung flex cột, phần tử absolute không có toạ độ nằm ở vị trí tĩnh, tức dưới danh sách, nên `origin.y` bằng đáy vùng (đó là lý do vùng diff "nằm ngoài viewport" ở harness; cảnh chụp đúng vì không dùng bounds này). Cửa sổ test và khung bọc không sai (đã thử bọc Host giống `scene_support` và cỡ 1280x800, kết quả y hệt trước khi sửa). Lỗi có sẵn ở `text_stage` (canvas vùng diff của Inline): vùng tự cuộn khi kéo ra mép của Inline cũng lệch (mép trên/dưới tính sai). Đã sửa cả hai canvas bằng `.top_0().left_0()`.

## Test chuột thật qua hit-test gpui (`tests/diff_splitsel.rs`, 17 test pass)
Dùng `simulate_event` / `simulate_mouse_move` / `simulate_mouse_up` / `simulate_keystrokes("ctrl-c")` lên hàng Split thật, cửa sổ 1280x800 bọc Host như cảnh chụp:
- Kéo trong 1 cột, Ctrl+C đọc clipboard (`a_real_drag_then_ctrl_c...`).
- Kéo sang cột kia: vùng chọn ở lại cột gốc (`a_real_drag_into_the_other_column...`).
- Click đơn vẫn đổi block hiện tại (`a_real_single_click_still_moves_the_current_block`).
- Click nút revert của hàng: hiện xác nhận revert, không bắt đầu chọn chữ (`a_real_click_on_the_revert_button...`).
- Cuộn bánh xe trên danh sách vẫn chạy (`a_real_wheel_scroll...`): canvas đo bounds không chặn chuột, cuộn hay nút revert.
- Kéo sát mép dưới cột: tự cuộn và `head` tiến qua 40 hàng, `scroll_top` > 100 (`dragging_below_the_column_autoscrolls...`).
- Các test chọn cũ (kéo, double / triple, Shift, Ctrl+A, fold, đổi layout, reload, 20.000 dòng) giờ cũng đi qua chuột thật.

Thử đột biến: bỏ dòng `.on_mouse_down(... text_press ...)` ở `render_split.rs` thì 11/17 test ĐỎ (6 test không dùng chuột chọn vẫn xanh: revert, cuộn, click đơn, layout, reload, fold). Đã trả dòng về, 17/17 xanh lại.

## Test khác
`--lib features::changes` 29, `--test diff_split` 7, `--test diff_select` 4, `--test diff_inline` 8, `--lib ui::kit::split` 16, `ui::kit::diff` 25: pass. Clippy không `-D`: file của gói 0 cảnh báo. `--test arch` và clippy `-D warnings` vẫn bị lỗi của agent files (`json_view.rs` dùng `font(`, `json.rs` hàm `filter`, `file_view.rs` `trim`), không phải file của gói.

## Ảnh
`D:\work\web\claude-code-monitor\.jin\shots-splitsel\win-diff-split-select--orrery-dark--vi--1280.png` và `...orrery-light--en--1280.png`. Chưa chụp lại sau khi sửa canvas (không đổi bố cục vì canvas không vẽ).

## CHƯA / rủi ro
- CHƯA: kéo chuột ra hẳn ngoài cửa sổ rồi tự cuộn tiếp (test chỉ giả lập con trỏ trong dải 3 px sát đáy cột, vì harness không đưa con trỏ ra ngoài viewport).
- Kéo sang cột kia thì vùng chọn dừng ở cột gốc. Split không wrap. Hàng `\ No newline` không chọn được. Màu chọn dark không đổi theo yêu cầu.

## Ngoài phạm vi
- `.code_index/win-git.md`, `win-kit.md`, `_meta.md`: `split_select`, `sel_state.rs`, `DiffBuild.split_items`, `ChangesView::{text_press, text_drag, split_click, set_split_selection, text_selection_side, split_pane_bounds, split_scroll_top}`, sửa canvas `top_0().left_0()`.
- Sửa ngoài danh sách: `model_inline.rs`, `ui/kit/mod.rs`, `tests/scene_support/tools.rs`, `scenes.json`.

## Commit đề xuất
feat(win): per-column text selection in the split diff view and fix the bounds canvas position (WIN-SPLITSEL)
