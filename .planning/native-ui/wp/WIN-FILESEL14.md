# WIN-FILESEL14: chọn chép chữ trong tab Files + cây tự cập nhật (FPN-032, MDV-005)

1. Chọn chữ trong khung code (`ui/kit/code_view.rs`, `code.rs`): kéo, double-click từ, triple-click dòng, Shift+bấm, Ctrl+A chỉ nội dung file, Ctrl+C không kèm số dòng, tự cuộn khi kéo ra mép. Dùng lại `ui/kit/diff_select.rs` (`DiffSel`, `boundaries`, `selection_text`, `step_head`), không viết bản thứ hai; xem `kit/split_select.rs` để biết cách chuyển dữ liệu.
2. Markdown preview: chọn và chép chữ trong một khối và qua nhiều khối, chép ra chữ thường (không kèm ký hiệu định dạng); bấm link vẫn chạy, kéo chọn qua link thì không mở link.
3. Cây thư mục tự thêm / bớt file khi đĩa đổi (`features/files/{watch,tree,browse}.rs`, `ccm:preview-changed`): chỉ nạp lại thư mục đang mở có đổi, giữ chọn, giữ cuộn, gom sự kiện; không nạp cả cây; thư mục chưa mở thì bỏ qua.
4. Một dòng dài hàng MB (`ui/kit/code.rs`) không dựng cả dòng: cắt phần hiển thị, chép vẫn đủ chữ.
- Tái dùng code dùng chung thì màn Changes, Git Log, Chat không đổi hành vi. `canvas` đo bounds phải có `top_0().left_0()`.
- Phạm vi: `apps/win/src/features/files/**`, `apps/win/src/ui/kit/{code,code_view,diff_select,markdown}*`, i18n p11, test mới. Cấm `host-core/**`, `core-desk/**`, `features/{changes,gitlog,settings}`.
- Tiêu chí: test bằng chuột / phím thật, bỏ dòng nối thì đỏ; tiếng Việt tổ hợp, emoji không bị cắt; file 20.000 dòng kéo chọn không dựng lại dữ liệu; `arch` + clippy xanh.
- Model: sonnet. Report: `WIN-FILESEL14-report.md`.

## Nhật ký
- 2026-12-18 mục 1 xong: `kit/code_select.rs` + `features/files/select.rs`; đỏ trước: `ctrl_a_takes_only_the_file_text_and_ctrl_c_puts_it_on_the_clipboard` (chưa nối phím), xanh sau; 7 test chuột / phím thật `tests/files_select14.rs`.
- 2026-12-18 mục 2 xong: `md_inline.rs` + `md_select.rs`, chọn theo hàng, chép chữ thường, kéo qua link không mở link; 6 test `tests/files_select14_md.rs`; bỏ kiểm `has_text` ở `click_link` thì test link đỏ.
- 2026-12-18 mục 3 xong: `tree_sync.rs`, watch gốc cây, chỉ nạp lại thư mục đang mở có đổi; 5 test `tests/files_select14_tree.rs`; sửa `files_view8_watch.rs` (giờ có thêm 1 watch của cây).
- 2026-12-18 mục 4 xong: `shown_end` cắt 2000 byte + dấu "…", chép vẫn đủ 3 MB; test `a_line_of_megabytes_shows_a_cut_but_copies_every_character` đỏ khi bỏ cắt.
