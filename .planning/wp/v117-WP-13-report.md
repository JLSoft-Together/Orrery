# v117-WP-13 report
- Đổi: core-pty `control.rs` (Resolved.account_missing parse từ `accountMissing`), `hub/mod.rs` + `hub/spawn.rs` (Session.account_missing, frame `ready` kèm `accountMissing:true`), `hub/tests.rs` (field mới). `packages/shared/src/pty.ts` ready thêm `accountMissing?`.
- Web: `workspace/lib/ptyClient.ts` gọi `notifyAccountMissing` khi `ready` có cờ (không đụng components/*, không cần sửa TermPane); `workspace/lib/accountMissingToast.ts` toast warning 1 lần mỗi session (dedupe theo id, kể cả reattach); i18n `workspace/i18n/workspace-v117b.ts` tự mergeLocaleMessage lúc dùng lần đầu.
- `PrCreateDialog.vue`, `PrMergeDialog.vue`: dùng `useGhErrorText` thay `t(errorKey(...))`.
- Test: `cargo test -j 4 -p core-pty` 61 passed (thêm test parse cờ); vitest git/components + ptyClient + accountMissingToast.test.ts (mới) pass (7 file 38 test, 2 file 9 test).
- Hot file cần thêm: không bắt buộc (i18n tự merge). Nếu muốn vào bảng chính: spread `workspaceV117b.en/.vi` trong `src/i18n/en.ts` / `vi.ts` rồi cập nhật snapshot keys. `packages/shared/src/pty.ts` đã sửa 1 dòng.
- Ngoài phạm vi: `errorKey` trong `prView.ts` nay không còn dùng ở dialog (chưa xoá). Toast hiện id account, không phải tên.
- Commit message: feat(pty): surface accountMissing from host ready frame as a one-time toast; use useGhErrorText in PR create and merge dialogs
