# WIN-REFS13 (WP-08.P7.13, nửa Win)

- Mục tiêu: Git Log của app Windows có cây refs, thanh công cụ (Fetch, Update, Push, New branch, Delete, Favorite), dialog Push có xem trước, dialog New branch, menu Stash.
- Spec: `SPEC-08a-feature-port-p4-p7.md` dòng REF-001..006 (1523), PSH-001..007 (1533), BRN-001..002, STS-002..003. Nguồn hành vi: `apps/web/src/features/git/components/log/{LogRefsTree,LogRefsToolbar,PushDialog,NewBranchDialog,StashMenu,LogPane}.vue`.
- Có sẵn, phải dùng: `core-vm/src/git_refs/*`, `core-vm/src/git_view/*`; kênh `ccm:git-{fetch,branch-create,branch-delete,branch-update,push-preview,push,stash}`, `ccm:gh-{accounts,repo-account,repo-account-set}` (tìm handler bằng `rg -ln "ccm:git-push-preview" apps/core/crates`); `apps/win/src/vm/channels.rs::request`; kit dialog / menu / banner / tree trong `apps/win/src/ui/kit`.
- Phạm vi: `apps/win/src/features/gitlog/**`, file mới `apps/win/src/vm/git_remote.rs`, nối dây tối thiểu ở `apps/win/src/app/{tools,root_tools,root_ops}.rs`, i18n p11, test mới `tests/gitlog_refs.rs`. Cấm: `features/changes/**`, `ui/kit/diff*`, `ui/kit/diff_select.rs`, `vm/git_write.rs`.
- An toàn (bắt buộc có test):
  1. Push chỉ chạy sau khi người dùng bấm nút Push trong dialog, với đúng ref / remote / branch của lần xem trước đang hiện; đổi tên branch mà preview chưa về thì nút Push bị khoá. Trả lời preview cũ về muộn thì bỏ.
  2. Không có đường force push. Non-fast-forward hiện lỗi, không tự thử lại.
  3. Gửi cờ quét secret theo đúng setting đang có; bị chặn thì hiện số chỗ, không hiện secret.
  4. Delete branch: không cho branch hiện tại, đi qua xác nhận của core. Drop stash phải xác nhận.
  5. Đang có lệnh chạy thì các nút ghi khác bị khoá; đóng pane giữa chừng không panic.
- Tiêu chí: REF-001..006, PSH-001..007 (nút Manage được để lại nếu chưa có trang), BRN-001..002, STS-002..003 có test hoặc ghi rõ CHƯA; 2 ngôn ngữ; bàn phím đủ; không IO trên thread UI; ảnh 4 cảnh (refs, push, new branch, stash menu) đã tự xem.
- Test: `--lib features::gitlog`, `--lib vm::git_remote`, `--test gitlog_refs`, `--test arch`.
- Model: opus (ghi lên remote).
- Nhìn thấy được: có. Report: `WIN-REFS13-report.md`.

## Nhật ký

- 17/12 tối: nền `vm/git_remote.rs` (đăng ký repo với core, thử lại đúng 1 lần khi `denied`) + 3 trường prefs, test lib pass.
- 17/12 tối: cây refs (`refs_model.rs`, `refs.rs`, `render_refs.rs`), test model pass. Lệch quy trình: code hiển thị của cả 5 phần viết liền rồi mới chạy test giao diện chung, không tách từng phần như brief yêu cầu.
- 17/12 tối: thanh công cụ dọc + menu More + Compare (`ops.rs`, `render_ops.rs`).
- 17/12 tối: dialog Push (`push_model.rs`, `push.rs`, `render_push.rs`), 9 test model pass.
- 17/12 tối: dialog New branch (`branch.rs`) và menu Stash (`stash.rs`, `render_stash.rs`).
- 17/12 tối: nối dây thật (`core_source.rs` 1 dòng, main đồng ý), test core thật, 4 cảnh đã xem, report xong.
- 17/12 khuya: sửa theo review 1: push chốt theo hash ở core (`preview/branches/push.rs`), `stale`, khoá Push khi đang lưu tài khoản, L1 đến L3, test `push_safety.rs` + `wiring.rs` + `push_tests.rs`. Chi tiết ở report.
