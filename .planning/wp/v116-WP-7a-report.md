## v116-WP-7a: PARTIAL (code + test xong, CHƯA NHÌN)

**Đã đổi**
- `workspace.ts`: `Pane.account`, `AgentOpen.account`; `addPane` mặc định theo pick (auto -> `autoTarget`, system -> không set; shell không có); `pendingAccount` (như `pendingLaunch`, `launch()` dùng 1 lần, bỏ qua với resume / agent khác); lưu vào layout (`persistNow`, `loadSaved` sanitize), `LastWorkspace`, `ClosedPane` (reopen giữ account); restore truyền account tường minh nên không bị mặc định đè.
- Mới: `lib/paneAccount.ts` (+test), `lib/useLaunchTemplates.ts`, `components/LaunchTemplateForm.vue`, `components/LaunchAccountRow.vue`.
- `LaunchPicker.vue` 496 -> 396 dòng: lưới `repeat(auto-fit,minmax(88px,1fr))`, form template tách, hàng account (radiogroup, mũi tên đổi, "Tự chọn" chỉ khi >= 2 account đăng nhập, ẩn khi < 2 account hoặc agent không phải claude / codex). Chọn trong picker chỉ áp cho lần mở này, không đổi pick ở Cài đặt.
- i18n: `launcherV116.account` thêm vào `features/workspace/i18n/launcher-v93.ts` (en + vi). Dùng lại `accounts.auto`, `accounts.thisMachine`.

**Tiêu chí** (đã bỏ tab / Board theo CHỐT): pane mới đúng pick: đạt (test); restore giữ account, layout cũ không field vẫn chạy: đạt (test); tách form, lưới co: đạt (chưa nhìn 320px); không comment, file mới <= 400: đạt.

**Audit / Review**: account bị gỡ khỏi list -> picker và `launchAccountId` rơi về pick, nhưng `Pane.account` đã lưu có thể trỏ id không còn (người dùng pane, vd TermPane / spawn, phải tự xử lý: coi như system). 1 account -> không hiện hàng. Cố ý dùng deep import `@features/accounts/stores/accounts` và `/lib/*` trong `workspace.ts` + `paneAccount.ts` (import qua index kéo cả PageAccounts nên test `workspaceLinksTurn` timeout 5s do `vi.resetModules`); importRules chỉ cảnh báo. Đề xuất main: export `selectedId` + tách entry nhẹ (không component) ở `accounts/index.ts` (con không sửa index.ts vì ngoài phạm vi; `pickedAccountId` trong paneAccount.ts là bản trùng 3 dòng).

**Test**
- `npm test -w @ccm/web -- src/features/workspace src/features/accounts src/i18n src/importRules` -> 593 pass, 2 fail: `keys.snapshot` en / vi (key mới của gói này và các gói khác, main cập nhật snapshot).
- `npm run typecheck -w @ccm/web` -> sạch.

**Nhìn**: CHƯA NHÌN: chạy `npm run dev` trên trình duyệt thì bridge accounts trả null (không có channel) nên hàng account không hiện, cần shell Tauri thật hoặc fixture 2 account. Chủ nhân / main nên xem LaunchPicker dark + light, 320px khi có >= 2 account.

**Hot file cần thêm**: snapshot `keys.en.txt` / `keys.vi.txt` thêm `launcherV116.account`.

**Ngoài phạm vi**: dùng `Pane.account` khi spawn PTY (WP khác); không đụng WorkspaceView, BoardCard, index.ts của accounts.

**Commit message đề xuất**: feat(workspace): per-pane account, account row and template form split in LaunchPicker

STATUS: PARTIAL
