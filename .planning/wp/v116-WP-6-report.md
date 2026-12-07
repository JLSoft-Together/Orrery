# v116-WP-6 Report: DONE (footer chip CHƯA NHÌN)

## Đã đổi
- `apps/web/src/features/accounts/` (mới): `index.ts`, `README.md` (hợp đồng channel), `stores/accounts.ts` (218 dòng), `lib/{bridge,accountView}.ts`, `components/{PageAccounts,AccountRow,AccountMenu,FooterAccountChip}.vue`, `i18n/accounts-v116.ts`, test `lib/accountView.test.ts`, `stores/accounts.test.ts`.
- `core/lib/desktop.ts`: type `accountsList/Add/Relogin/Cancel/Pick/Remove`, `onAccountsLogin`, `onAccountsChanged` + `AccountInfo/Group/LoginEvent`.
- `core/lib/uiTypes.ts`, `settings/components/{index.ts,index.test.ts,SettingsMenu.vue}`, `settings/i18n/ui-v79-settings.ts`: trang `accounts` (icon UserRound, entry `accountsList`).
- `i18n/{en,vi}.ts` + snapshot `keys.{en,vi}.txt` (+49 key mỗi bản).
- `workspace/lib/footerChips.ts` (+ test), `workspace/components/WorkspaceFooter.vue`: chip `account`; footer thêm `@container`, gọi `accounts.startWatching()`.

## Chỉ đạo thêm của main
1. Email đầy đủ ở chip, menu chip (wrap `break-all`), dòng trang Accounts; chip `@max-[520px]:hidden` (footer thêm class `@container` để pattern chạy).
2. `FooterChipId` + `planFooterChips` có `account`: visible khi Tự chọn vừa đổi account (store `autoChanged`, xoá khi mở menu chip) hoặc account đang dùng >= 80% quota (`nearLimit`, cần `limitsByHome`); còn lại vào "more" (hàng "Accounts" mở trang Cài đặt). Chỉ khi nhóm có >= 2 account.
3. Trang có trạng thái đang tải (spinner + "Đang đọc trạng thái đăng nhập"), rỗng (không account nào đăng nhập), lỗi đọc (banner + Thử lại), hết hạn (dòng cảnh báo + "Đăng nhập lại").

## Tiêu chí 
- Vitest store + lib, index.test settings, snapshot, importRules: đạt. Không comment, file <= 400, store <= 300: đạt.

## Test
- `npm run qa -- --no-e2e --no-cargo` -> 4/4 pass (typecheck web + shared, vitest related).
- `npm test -w @ccm/web -- src/features/accounts src/features/settings src/i18n src/importRules src/features/workspace` -> 68 files / 667 tests pass.

## Nhìn
- `docs/qa/v116/WP-6/accounts-page-dark.png`, `accounts-page-light.png`, `accounts-page-narrow-light.png` (vite + bridge giả, 3 account Claude, email dài, hết hạn, limit 5h).
- CHƯA NHÌN: chip footer + menu chip + menu "..." dòng (Workspace footer cần terminals = Rust core + shell, không chạy trong headless).

## Ngoài phạm vi, cần main xử lý
- Preload shim (`apps/shell/shim/preload.ts`, `shim.js`, `gen-desk-shim.mjs`) phải map 6 channel + 2 sự kiện `ccm:accounts-*` (`accounts.login`, `accounts.changed`) thành các hàm `desktop.accounts*` / `onAccounts*`.
- WP-7: gọi `store.setPaneCounts(provider, {id: n})`, nghe `store.loginPaneRequest` (nút "Mở pane đăng nhập"). Gỡ account hiện truyền `inUse` là mảng độ dài = số pane (placeholder), WP-7 nên truyền pane key thật.
- WP-8: gọi `store.setLimits(provider, {homeKey: {usedPct, resetsAt}})`.
- Gỡ account dùng xác nhận inline (không native dialog) để không phụ thuộc main.
- Commit message đề xuất: `feat(web): accounts settings page, footer account chip and accounts store`
