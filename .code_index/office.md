# Office (Habblaud pixel-art)

Đọc file này chỉ khi đụng Office. Office đang tạm dừng phát triển (không thêm tính năng). Plan: `.planning/PLAN-v110-modules.md` P2, `.planning/AUDIT-v110-web-features.md` mục 7.

## Trạng thái
- Feature Office (view, toolbar, store, timelapse, i18n) nằm trong Vue web UI, đã bỏ cùng Vue web UI (DROP-TAURI-WEB, 2026-12-18); git giữ lịch sử. Native (`apps/win`, `apps/mac`) chưa có Office.
- Server Office đã bỏ cùng collector (v110 P1).
- Office tắt (mặc định, `ccm.office` = `0`): không nạp, không vẽ, không ghi gì.

## packages/habblaud
Vendored MIT (`@ccm/habblaud`): thư viện world / client / server / shared / types, nguồn gốc ghi ở `packages/habblaud/UPSTREAM.md`, giấy phép `packages/habblaud/LICENSE`. Không còn consumer UI trong repo, giữ lại để dựng lại Office native sau này.
