# accounts

Nhiều account Claude / Codex (v116): trang Cài đặt > Accounts, chip footer đổi nhanh. Backend Rust: `core-desk/src/accounts/`.

- Đường vào: `@features/accounts` (`PageAccounts`, `FooterAccountChip`, `useAccountsStore`, `hasAccounts`, `chipLabel`, `autoTarget`, `nearLimit`).
- `stores/accounts.ts`: `groups`, `pending` (đăng nhập đang chờ / lỗi, mỗi provider 1), `paneCountByAccount` (WP-7 nối qua `setPaneCounts(provider, {id: n})`), `limitsByHome` (WP-8 nối qua `setLimits(provider, {homeKey: {usedPct, resetsAt}})`), `loginPaneRequest` (WP-7 nghe để mở pane đăng nhập), `loading` / `loadFailed`.
- `lib/accountView.ts`: logic thuần (chuẩn hoá list, ẩn chip, nhãn chip, `autoTarget`, `nearLimit` >= 80%). `lib/bridge.ts`: gọi `desktop.accounts*`, channel chưa có / trình duyệt dev thì trả null và trang vẫn hiện "Máy này".
- Chip footer: chỉ khi nhóm có >= 2 account; vào `visible` khi Tự chọn vừa đổi account hoặc account đang dùng >= 80% quota, còn lại ở nhóm "more". Email luôn đầy đủ; màn hẹp (`@max-[520px]`) ẩn chip.
- i18n: `i18n/accounts-v116.ts` import tĩnh trong `src/i18n/{en,vi}.ts`.

## Hợp đồng channel

- `ccm:accounts-list` -> `{ claude: Group, codex: Group }`, `Group = { pick: 'auto' | 'system' | string, list: Account[] }`, `Account = { id: string ('system' = máy này), email: string | null, plan: string | null, loggedIn: boolean, homeKey: string }`.
- `ccm:accounts-add {provider}` -> `{ id }`; `ccm:accounts-relogin {provider, id}`; `ccm:accounts-cancel {provider, id}`; `ccm:accounts-pick {provider, pick}`; `ccm:accounts-remove {provider, id, inUse: string[]}` -> lỗi `busy`.
- Sự kiện `accounts.login {provider, id, state: 'waiting' | 'done' | 'failed' | 'duplicate' | 'cancelled', reason?}` (`failed` + `reason: 'listener'` hiện nút mở pane đăng nhập; `duplicate` có thể kèm email trong `reason`) và `accounts.changed` (tải lại list).
- Web gọi qua `desktop.accountsList / accountsAdd / accountsRelogin / accountsCancel / accountsPick / accountsRemove / onAccountsLogin / onAccountsChanged` (type ở `core/lib/desktop.ts`); preload shim cần map 6 channel + 2 sự kiện này.
