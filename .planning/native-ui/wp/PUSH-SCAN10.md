# PUSH-SCAN10: vá 2 khe quét secret khi push (app Tauri / web / điện thoại / core)

- Bối cảnh: WIN-REFS13 đã làm core chốt 1 hash cho quét + push, preview trả `head`, `ccm:git-push` nhận `head` tuỳ chọn và trả `stale` khi lệch. App Windows đã dùng. Còn 2 khe có từ trước.
- Khe 1: web không gửi `head`. "Vẫn push" (`PushDialog.vue:177`, `useTurnCommit.ts:41`) gửi `scan:false` trên hash mới nhất, commit thêm sau cảnh báo lên remote mà chưa quét.
  - Sửa: gửi `head` của preview đang hiện ở Push và "Vẫn push"; `stale` thì nạp lại preview, báo branch vừa có commit mới, quét lại từ đầu, không tự push. Nơi không có preview (`useTurnCommit`): lấy hash lúc bị chặn. Kiểm cả `apps/pwa`, `apps/mobile`, `core-bridge`, `host-core/src/remote` có đường push nào khác; core bản cũ không trả `head` thì chạy như cũ.
- Khe 2: quét chỉ xem 200 commit, 16 MB, bỏ merge commit (`secrets.rs:315`); bị cắt mà không có hit thì `blocked()` (`secrets.rs:336`) cho qua im lặng.
  - Sửa: bị cắt thì trả về như "chưa quét hết" theo đúng cơ chế chặn đang dùng khi quét lỗi, nêu đã quét bao nhiêu, người dùng vẫn bấm "Vẫn push" được. Xem xét quét merge commit (nội dung resolve conflict có thể chứa secret) nếu rẻ; không thì ghi CHƯA.
  - Mọi bên hiển thị (web, pwa, app Windows `features/changes/secret.rs` và gitlog) phải đọc được trạng thái mới: kiểm kiểu dữ liệu, không đổi dạng cũ; bên nào chưa có chữ riêng thì vẫn phải hiện cảnh báo, không được coi là push xong.
- Phạm vi: `apps/core/crates/core-desk/src/preview/{secrets,ipc_git}.rs`, `ui-api/src/git`, `apps/web/src/features/{git,workspace}` phần push, i18n en + vi + snapshot, test. Cấm: `apps/win/src/features/gitlog/**`, `branches*`, `apps/win/src/features/files/**`.
- Tiêu chí: test đỏ trước khi sửa cho cả 2 khe; golden / contract xanh; không đổi hành vi push thường; chữ en + vi.
- Test: `cargo test --locked -j 4 -p core-desk -p ui-api`, vitest các file liên quan, `npm run typecheck`.
- Model: sonnet. Report: `PUSH-SCAN10-report.md`.

## Nhật ký
- Khe 2 (core): test đỏ trước khi sửa: `a_push_of_more_than_the_commit_limit_is_held_as_not_fully_scanned`, `a_cut_diff_without_hits_is_held_not_waved_through` (secrets_tests.rs). Sửa `secrets.rs`: log lấy 201 commit, đếm commit, vượt 200 thì `truncated`, report thêm `scanned`; `blocked()` trả `scanError: "partial"` khi bị cắt mà không có hit (dùng chung cho commit). `ui-api` `SecretBlock` thêm `scanned`, sinh lại `packages/shared/src/gen` và `apps/shell/src/shim.js`.
- Khe 1 (web): test đỏ: `pushes the hash the preview named`, `push anyway keeps the hash that was held...` (useTurnCommit.test.ts), `a push cut at the commit limit...` (secretGuard.test.ts). Sửa `useTurnCommit.ts` (ghim hash lúc bị chặn cho "Vẫn push"), `PushDialog.vue` (gửi `head`, ghim `guardHead`, `stale` thì báo và nạp lại preview), `preload.ts` + `shim.js` (chuyển `head`), `SecretGuardDialog.vue` (chữ partial), i18n en + vi + snapshot.
- Hở còn lại: phone (`apps/mobile` `branches_page.dart` gọi `branch.push` không gửi `scan` và không `head`, nên core không quét), merge commit vẫn bị bỏ qua (CHƯA).
