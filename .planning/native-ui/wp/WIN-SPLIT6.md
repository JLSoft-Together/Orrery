# WIN-SPLIT6: diff 2 cột + menu tuỳ chọn diff trong Changes (WP-08.P7.6 phần SplitDiff, CHG-002 đến 007, CHG-012)

- Mục tiêu: Changes trên Windows có 2 kiểu xem Inline / Split và menu Options, nhớ qua lần mở.
- Spec: `SPEC-08a-feature-port-p4-p7.md` dòng SPL-001 đến 007, CHG-002 đến 007, CHG-012 (tìm bằng `rtk proxy rg -N "^\| (SPL|CHG)-"`). Mẫu mac: `apps/mac/Sources/FeatureGit/Views/*Split*`, `OrreryBridge/Git/DiffCore.swift`. Nguồn web: `features/git/components/SplitDiff.vue`, `ChangesPane.vue`, `lib/{splitDiff,diffOpts,diffImports}.ts`.
- Có sẵn, dùng lại: `core_vm::diff::split::{split_model, map_row, mid_row, scroll_top_for, connector_path, visible_fragments}`, `core_vm::diff::opts::{DiffOpts, read_diff_opts}`, `core_vm::git_view::{hide_import_changes, uniform_range}`, `core_vm::diff::{block_patch, word_diff}`; kit `diff_model`, `diffview`, `diff_select` (chọn chữ, vừa viết, chưa compile), `features/changes/*`.
- Hành vi: Segmented Inline / Split; Split là 2 danh sách ảo hoá (HEAD trái, cây làm việc phải) + gutter giữa vẽ connector bằng `canvas()`; cuộn đồng bộ theo hàng giữa, chống vòng lặp; Align chèn filler; nút revert từng fragment đi qua đúng hộp xác nhận `Confirm::RevertBlock` đang có. Options (Ctrl+Shift+D): Collapse + Context 3 / 5 / 10, Whitespace none / eol / all / all-blank / imports (báo "N imports hidden"), Highlight lines / words / split / chars / none, Align, Sync, cùng nhóm lệnh prev / next change / file, Open source. Whitespace khác none thì revert / stage hunk bị khoá kèm lý do.
- F7 / Shift+F7 và chấm "block hiện tại" chạy ở cả 2 kiểu. Qua block cuối: lần 1 báo, lần 2 sang file kế.
- Chọn chữ: inline giữ nguyên. Split: chọn trong 1 bên bằng `diff_select`; nếu quá lớn thì để lại và ghi rõ trong report, không làm nửa vời.
- Lưu tuỳ chọn: dùng kho prefs của app win (`vm/prefs*.rs`), giá trị lạ thì về mặc định như `read_diff_opts`. Cờ whitespace đưa vào `git diff` qua `vm/git.rs::GitSource` (thêm method có thân mặc định để các source khác không vỡ, hoặc tham số, sửa hết chỗ gọi).
- Hiệu năng: model split dựng ở `background_spawn` cùng `build_diff`; cuộn không dựng lại model; diff 20 000 dòng chỉ vẽ hàng đang thấy.
- Phạm vi: `apps/win/src/features/changes/*`, `apps/win/src/ui/kit/{diff*,split_diff*,mod}.rs`, `vm/{git,git_process,git_sample,prefs*}.rs`, `app/keymap.rs` chỉ để đăng ký action của Changes (gói WIN-LOG11 cũng sửa file này: Edit nhỏ, đọc lại ngay trước khi sửa), i18n, `apps/win/tests/`.
- CẤM: `features/{workspace,launch,gitlog}`, `app/` còn lại, `vm/git_log.rs`, `apps/core` (thiếu hàm thuần thì ghi đề xuất), hunk popup (cần editor, gói khác).
- Test: đồng bộ cuộn không vòng lặp, đổi kiểu giữ file + block, khoá revert khi whitespace, ẩn import, lưu / đọc tuỳ chọn, qua block cuối 2 lần, diff rỗng / binary / file mới / file xoá.

## Nhật ký
- 2026-12-17: dung xong split diff + menu Options + luu prefs + whitespace git flag + edge F7 + 2 sua text_sel/view; CHUA COMPILE (cam build), rustfmt parse sach, arch-check sach.
