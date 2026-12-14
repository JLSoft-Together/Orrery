## v118-WP-3-fix: sửa lỗi review commit c85fb9c5 (stage mode), trước release 4.1.0
- Nguồn: `.planning/wp/v118-WP-3-review.md` (13 dòng). Brief gốc `wp/v118-WP-3.md`, màn đã duyệt `wireframes/v118-B-detail-chot.md`.
- Sửa bắt buộc: dòng high (focus sai pane trong StageList pick) + 4 dòng med (phím Alt+Arrow/swap/zoom ở stage mode, StageSeg `said` không nghe ở WorkspaceTabBar, key cũ sau khi đóng pane / count=2 rơi về 1).
- Sửa low khi rẻ (≤ vài dòng): token bo góc / cỡ chữ, dấu trừ thống nhất, chip diff pane hẹp, listener kéo thả khi unmount. KHÔNG tách file / sửa import chéo feature lúc này (ghi vào báo cáo để bản sau).
- Phạm vi: `apps/web/src/features/workspace/**`, `apps/web/src/features/rail/**` nếu cần. Không đụng `apps/shell`, `apps/core`.
- Mỗi lỗi sửa có test (vitest) khi logic test được.
- Lệnh test: `cd apps/web; npx vitest run src/features/workspace src/features/rail` + `npm run typecheck -w @ccm/web` (PowerShell). Không build.
- Model: sonnet. Báo cáo `.planning/wp/v118-WP-3-fix-report.md`.
## Nhật ký
- Sửa StageList pick focus trong callback transition; keys stage (focus/swap/zoom); StageSeg said + count; stage.ts fallback + store prune pair; low: token, minus, chip diff, drag cancel. Test + typecheck xong.
