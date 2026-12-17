# PUSH-SCAN10: báo cáo

## Đã làm
- Khe 2 (quét bị cắt): `secrets.rs` log lấy 201 commit, vượt 200 thì đánh `truncated` và dừng; report có `scanned` (số commit đã quét). `blocked()` trả `{error:"secrets", hits:[], scanError:"partial", truncated:true, scanned:N}` khi quét bị cắt mà không có hit, cùng cơ chế chặn khi quét lỗi, người dùng vẫn bấm "Vẫn push" được. Quét staged của commit cũng dùng chung nên bị cắt (16 MB) cũng bị giữ.
- Kiểu dữ liệu: `SecretBlock` (ui-api) thêm `scanned?: number`, sinh lại `packages/shared/src/gen/SecretBlock.ts`. Dạng cũ không đổi (trường tuỳ chọn). App Windows đọc `scanError` rỗng hits thành "scan failed" nên vẫn hiện cảnh báo (không sửa `apps/win`).
- Khe 1 (web gửi `head`): `PushDialog.vue` gửi `head` của preview đang hiện; khi hiện guard thì ghim hash bị chặn, "Vẫn push" gửi đúng hash đó. `useTurnCommit.ts` ghim hash lúc bị chặn tương tự. Core trả `stale` thì không push, báo "nhánh vừa có commit mới" (key `workspace.log.branches.error.stale`), PushDialog nạp lại preview, lần sau quét lại từ đầu. Core cũ không trả `head` thì gửi như cũ (không có `head`).
- `preload.ts` + `shim.js` (sinh lại) chuyển `head` qua `ccm:git-push`.
- Dialog: chữ cho `partial` (push có số commit, push không đếm được, commit), en + vi, snapshot khoá i18n cập nhật.

## Đường push tìm được
1. `PushDialog.vue` (web / Tauri): đã vá.
2. `useTurnCommit.ts` (Commit and push ở turn): đã vá.
3. App Windows (`apps/win`): ngoài phạm vi, đã dùng `head`; đọc được trạng thái mới như quét lỗi.
4. Phone (`apps/mobile/lib/ui/viewers/branches_page.dart` -> `branch.push` -> host-core `viewer_map`): HỞ. Không gửi `scan` nên core không quét, không gửi `head`. Cần sửa riêng ở host-core (ép scan) kèm Dart (hiện khối secrets, vì `outcome()` đang đổi lỗi `secrets` thành `ok:true,data`, có thể bị coi là push xong).
5. PWA, core-bridge, MCP: không có đường push.

## CHƯA
- Merge commit vẫn bị bỏ qua (`--no-merges`); quét `--cc` cần parser diff kết hợp, không rẻ.
- Đường phone (mục 4).
