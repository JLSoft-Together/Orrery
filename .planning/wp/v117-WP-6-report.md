## v117-WP-6 — PARTIAL
- Đã đổi: lib/loginExpiry.ts (+test), composables/useMinuteClock.ts (useActiveInterval 60s, dừng khi ẩn tab), components/ExpiryChip.vue, AccountRow (chip + nút Sign in again -> store.relogin), PageAccounts, FooterAccountChip (chip + dòng "Sign in again" trong popover), accountView.ts (normalizeGroup nhận loginExpiresAt, rowTags.expiry), core/lib/desktop.ts (AccountInfo.loginExpiresAt? optional), i18n/accounts-v117.ts, scene accounts-expiring.
- Tiêu chí 5/6: logic + test + chip trang + chip footer + nút relogin + scene OK; PARTIAL vì backend chưa gửi dữ liệu.
- Audit: status.rs đã parse loginExpiresAt (expires_at: String ms) nhưng accounts-list (channels.rs) KHÔNG trả `loginExpiresAt` cho web; thiếu thì chip không bao giờ hiện (ẩn đúng luật). Chưa có đồng hồ phút dùng chung, nên thêm useMinuteClock nhỏ (không I/O).
- Review: null / đã qua / chưa đăng nhập / >=24h đều ẩn chip; <1h tính phút (làm tròn lên), còn lại giờ (làm tròn xuống); chấp nhận number, chuỗi số, ISO.
- Test: `JIN_RAW=1 npm test -w @ccm/web -- features/accounts` -> 5 file, 56/56 pass; `npm run typecheck -w @ccm/web` -> sạch.
- Nhìn: `node scripts/ui-shots.mjs --scene accounts-expiring --tag v117` -> docs/qa/v117/shots/accounts-expiring--{dark,light}--{1280,375}.png, đã xem dark 375 + light 1280, sửa chip tràn ở 375, không overflow.
- Hot file cần thêm: src/i18n/en.ts và vi.ts: `import accountsV117 from '../features/accounts/i18n/accounts-v117'` rồi spread `accountsV117.en` / `.vi` (key gốc `accountsExpiry`). Scene tự merge để chụp.
- Ngoài phạm vi (cần Rust, v116-WP-13): channels.rs thêm `loginExpiresAt` (số ms) vào mỗi Account trong `ccm:accounts-list` từ Status.expires_at; shim preload không đổi.
- Commit message đề xuất: feat(accounts): show login-expires chip and Sign in again for accounts expiring within 24h
