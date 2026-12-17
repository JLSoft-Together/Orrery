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
