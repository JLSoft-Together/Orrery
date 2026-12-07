## v116-WP-11 - DONE (thiếu ảnh chụp)
Đã đổi: NextQuotaBar.vue (track h-0.5 luôn hiện; warn có icon + chữ `v105.quota.level.warn`, critical thêm icon; icon forecast có `title` + role img; clock theo phút `minuteNow`; popover dòng theo account; watch `byHome` -> `accounts.setLimits('claude'|'codex', ...)`), lib/accountQuota.ts mới (toLimitsByHome lấy cửa sổ xấu nhất, accountQuotaRows, showAccountRows >= 2 account có số liệu), forecast.ts `createForecastMemo` (cache theo key + phút + resetsAt + số mẫu + mẫu cuối), quotaForecast.ts dùng memo (kẹp now >= mẫu cuối vì now làm tròn xuống phút), i18n v105-u2.ts thêm noData / exhausted / short5h / short7d / accountsLabel.
Tiêu chí: vitest forecast theo phút (30 lần trong 1 phút = 1 lần tính) OK; dòng theo account OK; warn có chữ OK; không comment; NextQuotaBar.vue 185 dòng.
Audit/Review: edge case có test: không limits, 1 account (giữ cửa sổ cũ), 3 account (1 chưa có số liệu ghi "chưa có số liệu"), resetsAt đã qua (không báo hết quota), cửa sổ ẩn (clock core dừng khi ẩn, không đổi). Bug tự bắt: now làm tròn phút loại mẫu mới nhất khỏi forecast, đã sửa.
Test: `npm test -w @ccm/web -- src/features/next src/features/quota src/features/accounts` 261/261 pass; `npm run typecheck` sạch. Chưa chạy `npm run qa`.
Nhìn: CHƯA NHÌN: không dựng app / chụp dark + light (chưa chạy dev server), cần chủ nhân hoặc main chụp vào docs/qa/v116/WP-11/.
Hot file cần thêm: `apps/web/src/i18n/__snapshots__/keys.en.txt` + `keys.vi.txt` cần update snapshot (5 key `v105.quota.*` mới; có thể lẫn key của WP khác), `vitest -u` ở src/i18n/keys.snapshot.test.ts.
Ngoài phạm vi: Codex theo thread (`TerminalSession.codexLimits`) chưa gắn account, chỉ dùng `codexLimits.byHome` nếu backend gửi; extras.ts không sửa; hàng "account hiện tại" (nhấn mạnh) chưa làm.
Commit message đề xuất: feat(quota): always-on 2px track, warn label, per-minute clock and forecast memo, per-account rows in quota popover
STATUS: DONE (cần update snapshot i18n + chụp ảnh)
