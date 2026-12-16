# WP-08.P7.4 Widget DiffView inline (Win)

- Mục tiêu: widget DiffView inline cho GPUI dùng lại ở mọi nơi hiện diff (Changes, Log, Run...), đủ parity với mac `apps/mac/Sources/OrreryUI/Kit/DiffView.swift` (commit 733c8a12 + ab380a89: fold, gap, block revert, word marks theo cặp dòng, F7/Shift+F7 bước block, chọn text, copy, cuộn ảo hoá 20 000 dòng).
- Spec: SPEC-08a dòng WP-08.P7.4 trong bảng mục P7.6 (~dòng 1715-1742), ma trận P7.1 (GIT-*), E2E mục P7.4 (dòng 1631). Report mac tham khảo: `wp/MAC-P7.5*` / PROGRESS mac.
- Khởi điểm: audit code có sẵn trước (`apps/win/src/features/changes/{render.rs,render_diff.rs,model.rs}`, `apps/win/src/ui/kit/`), chỉ viết phần thiếu. Logic thuần (fold, gap, word mark, block step) lấy từ core-vm / host-core nếu đã có (ffi `git_diff`, `git_diff_split` mac dùng), không viết lại bản thứ 2.
- Phạm vi: `apps/win/src/ui/kit/diff*` (widget mới, file ≤ 400 dòng), `apps/win/src/features/changes/*`, test `apps/win/tests/diff*`. i18n win `apps/win/i18n` chỉ thêm key `diff.*` (ghi danh sách key vào report).
- Cấm: `apps/win/src/features/rail/*` (gói WIN-P4.7 chạy song song), core-vm ngoài phần diff, `wp-status.json`, `PROGRESS.md`, `.code_index/_meta.md`.
- Lệnh tự kiểm (PowerShell, không Git Bash): `cd apps/win; cargo test --locked -j 8 diff`, rồi `cargo test --locked -j 8` + `cargo clippy --locked -j 8 -- -D warnings`. Build chung `apps/win/target` với 1 agent khác: build vỡ ở file không phải của mình thì chờ 1-2 phút chạy lại.
- Nhìn thấy được: có. Nếu chạy được app debug / snapshot win (`WIN-09.7-report.md`) thì chụp diff inline dark + light vào `docs/qa/native/win/P7.4/`; không thì ghi CHƯA NHÌN.
- Report: `.planning/native-ui/wp/WIN-P7.4-report.md`.

## Nhật ký
- 02:31 core-vm diff/inline.rs (model inline: fold, gap, block, word marks utf16) + re-export; chua test
- core-vm/src/diff/inline.rs, ui/kit/{diff_model,diffview}.rs viet xong; code.rs them LineExt (lead cot action + mark_color); kit/mod.rs dang ky
- tests/diff_inline.rs viet (7 test); build lib OK
- 02:46 xong: test xanh (tru 2 loi co san), clippy chua cai, chua nhin; report WIN-P7.4-report.md
