# WP-08.P4.7 Win: rail danh sách, hàng, menu, chọn, kéo

- Mục tiêu: rail Windows đủ parity dòng RAIL-* / MON-* của WP-08.P4.7 (danh sách session theo project, hàng, menu chuột phải, chọn nhiều / phím, kéo đổi thứ tự project / kéo hàng sang workspace), khớp mac (`apps/mac/Sources/FeatureRail/`, commit 38945f5f, report `wp/MAC-P4.10-11*`).
- Spec: SPEC-08a bảng mục P4.6 dòng WP-08.P4.7 (~dòng 403-437), ma trận P4.1 (RAIL-*), E2E P4.4 (dòng 290).
- Khởi điểm: code rail đã có nhiều từ WIN-SKELETON (`apps/win/src/features/rail/{keys,menu,peek,render,rows,select,view}.rs`). Audit trước: lập bảng RAIL-* đã có / thiếu ở đầu report, chỉ viết phần thiếu. Logic thuần lấy từ core-vm (ffi `rail_shell` mac dùng), không viết lại.
- Phạm vi: `apps/win/src/features/rail/*`, test `apps/win/tests/rail*`. i18n `apps/win/i18n` chỉ thêm key `rail.*` (ghi danh sách vào report). Cần sửa `apps/win/src/app/*` (root, keymap) thì tối thiểu, ghi rõ trong report.
- Cấm: `apps/win/src/features/changes/*`, `apps/win/src/ui/kit/diff*` (gói WIN-P7.4 song song), `wp-status.json`, `PROGRESS.md`, `.code_index/_meta.md`.
- Lệnh tự kiểm (PowerShell): `cd apps/win; cargo test --locked -j 8 rail`, rồi `cargo test --locked -j 8` + `cargo clippy --locked -j 8 -- -D warnings`. Build chung target với agent khác: build vỡ ở file không phải của mình thì chờ rồi chạy lại.
- Nhìn thấy được: có. Chạy được snapshot / app debug thì chụp rail dark + light vào `docs/qa/native/win/P4.7/`; không thì CHƯA NHÌN.
- Report: `.planning/native-ui/wp/WIN-P4.7-report.md`.

## Nhật ký
- 2026-12-17 AUDIT xong: rail Win là cây O1 (P4.18) có sẵn peek, chọn nhiều, phím mũi tên, Alt+mũi tên project, kéo ghim. Thiếu: ô lọc chữ (RAIL-004/005), Home/End/F2/Menu/Ctrl+F (RAIL-016/014), menu project + nút ... (RAIL-017), kéo project (RAIL-019), copy cwd / Explorer ở menu hàng, no-match. Gộp/Tách/split/thả tab = P5.
- 2026-12-17 CODE: thêm rail/{filter,project}.rs (lọc chữ, menu + kéo project), keys Home/End/F2/Menu/Ctrl+F, menu hàng CopyCwd/Reveal, i18n rail.filter.*/rail.project.*, root.rs +1 dòng RailEvent::OpenProject. Chờ cargo check.
- 2026-12-17 TEST: thêm tests/rail_p47.rs (6 gpui test), cargo check xanh; chạy cargo test rail.
- 2026-12-17 XONG: report WIN-P4.7-report.md; PARTIAL (chưa nhìn, clippy chưa cài, Gộp/Tách chờ P5).
