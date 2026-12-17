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
