# WIN-SPLITSEL (phần còn lại của WP-08.P7.6 + P7.4)

- Mục tiêu: diff 2 cột (Split) chọn chữ được như Inline: kéo chọn trong 1 cột, double-click chọn từ, triple-click chọn dòng, Shift+bấm nới, Ctrl+A trong cột đang chọn, Ctrl+C chép đúng chữ của cột đó (không số dòng, không dấu + / -), tự cuộn khi kéo ra mép.
- Đọc: `WIN-SPLIT6-report.md` (mục "Chưa làm"), `WIN-DIFFSEL.md` + report (luật chọn chữ, grapheme, khoá chọn khi nội dung đổi).
- Phạm vi: `apps/win/src/features/changes/{text_sel,render_split,model_opts}.rs`, `apps/win/src/ui/kit/{diff_select,diffview,diff_model}.rs`, hàm thuần mới trong `core-vm` (danh sách item mỗi bên) nếu cần, test `tests/diff_split.rs`, `tests/diff_select.rs`. Cấm: `features/gitlog/**`, `features/changes/{actions,flow,commit,conflict,secret}.rs`, `vm/git_*`.
- Giữ nguyên: hành vi Inline; chọn chữ không bao giờ làm đổi đích của Stage / Discard / revert.
- Tiêu chí: chọn chỉ nằm trong 1 cột, dòng đệm trống của cột kia không lọt vào chữ chép; chuyển Inline / Split, đổi file, tải lại diff thì xoá vùng chọn; hunk gập đúng; chữ tiếng Việt tổ hợp và emoji không bị cắt; diff 20.000 dòng không tạo lại toàn bộ mỗi lần di chuột (có test đếm).
- Test: `--lib features::changes`, `--lib ui::kit::diff`, `--test diff_split`, `--test diff_select`, `--test diff_inline`, `--test arch`.
- Model: sonnet. Nhìn thấy được: có (1 cảnh Split có vùng chọn).
- Report: `WIN-SPLITSEL-report.md`.

## Nhật ký
- 17/12 B1: đọc brief + code; thiết kế: item mỗi bên (`kit/split_select.rs`, Pad/Note/Gap thành `DiffItem::Gap`), `DiffBuild.split_items` dựng ở nền cùng split, `TextSel.side` (None = Inline, Some(Left|Right) = Split), tách `sel_state.rs` khỏi `text_sel.rs`.
- 17/12 B2: code xong (kit split_select, SplitPaint.text_sel, SplitScroll.reveal, text_sel/sel_state/render_split nối chuột, split_click bỏ qua khi có vùng chọn); `--lib features::changes` 29 pass. Đang viết `tests/diff_splitsel.rs` (chuột giả lập); layout test window làm hàng pane nằm ngoài viewport, đang chỉnh.
- 17/12 B3: layout cua window test dat pane ngoai viewport nen test goi thang `text_press / text_drag / finish_drag / split_click` (da `pub`) voi MouseDownEvent / MouseMoveEvent gia lap; 11 test `tests/diff_splitsel.rs` pass. Them canh `win-diff-split-select` (tools.rs + scenes.json), chup dark vi + light en, da xem.
- 17/12 B4: test + clippy: `--lib features::changes` 29, `ui::kit::diff` 25, `ui::kit::split` 16, diff_split 7, diff_select 4, diff_inline 8, diff_splitsel 11 pass. `--test arch` va `clippy -D warnings` do loi cua agent files (json_view.rs font(, json.rs filter, file_view.rs trim), khong phai file cua goi. Viet report.
- 17/12 B5 (yêu cầu main): tìm ra nguyên nhân layout test: canvas đo bounds `absolute().size_full()` không có `top_0().left_0()` nên nằm ở vị trí tĩnh dưới danh sách (origin.y = đáy), sửa cả canvas cũ của `text_stage`. Test chuột thật qua hit-test gpui: 17 test pass; bỏ dòng `on_mouse_down` thì 11/17 đỏ.
