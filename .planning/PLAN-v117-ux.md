# PLAN v117: dễ dùng, chức năng mới, hiệu năng (28 mục)

Nguồn: chủ nhân duyệt trang `.planning/proposals/v116-ux/proposals.html`, file chốt `.planning/proposals/v116-ux/chot-2026-12-07.md` (bản chép từ Downloads). Nghiên cứu gốc: `RESEARCH-v116-{ux-friction,feature-ideas,native-ui}.md`.
Chạy sau / song song v116 (WP-4, 5, 9, 10). Chế độ manager, commit từng gói, chưa push, không trailer.

## Luật đợt
- UI mới: wireframe HTML (có nút duyệt / góp ý) chủ nhân duyệt trước khi code. Không mở lại mục đã duyệt.
- Mục chạm core principle (F1, N8, N11): ghi exception vào `docs/core-principle.md` trước khi code. N2, N3, N10 chỉ điền sẵn, không submit.
- Không bịa số (F7 ETA thiếu dữ liệu thì ẩn). Mục P đo trước / sau, số ghi vào báo cáo.

## Trạng thái từng mục

| Mục | Việc | Cần trước | Gói |
|---|---|---|---|
| F6 | Quota bar bỏ watch sâu | xong trong v116-WP-11 (watch nông `byHome`, `NextQuotaBar.vue:30-31`) | đóng |
| N1, N9, N10, N4 | Fork, `--name`, `codex queue`, lệch version | thử CLI (chỉ `--help`, file, không tốn token) | v117-X1 |
| F1 F3 F4 F5 F7 F8 N1 N2 N9 N10 N12 | Luồng hằng ngày | wireframe A | v117-WF-A |
| F2 F10 F11 F12 F13 N3 N4 N5 N6 N7 N8 N11 | Cài đặt, công cụ | wireframe B | v117-WF-B |
| P1 | Bỏ 3 cờ chống throttling khi Remote | đo trước / sau | v117-P1 (sau v116-WP-5, cùng `apps/shell`) |
| P2 | Sao Galaxy không animate liên tục | đo trước / sau | v117-P2 |
| P3 | WebView giảm tải khi ẩn tray (COM) | đo trước / sau | v117-P3 (opus) |
| F9 | Tách WorkspaceView / TermPane / CommandPalette / ChangesPane | đo 12 pane trước / sau | v117-F9 (sau v116-WP-9, trước các gói UI chạm file đó) |

## Thứ tự
1. Lượt 1 (song song): v116-WP-4, v116-WP-5, v117-X1, v117-WF-A + WF-B.
2. Lượt 2: v116-WP-10 review Rust, v117-P2, v117-F9 (bước 1: header chip + tab strip).
3. Lượt 3: v116-WP-9 E2E, v117-P1, v117-P3.
4. Sau khi chủ nhân duyệt wireframe: chia gói UI theo file chạm (Inbox, History, LaunchPicker, footer, Cài đặt, Git), mỗi gói 1 brief `.planning/wp/v117-WP-<n>.md`.

## Chủ nhân duyệt wireframe (07/12 21:46)
File chốt: `wireframes/v117-A-daily-chot.md`, `wireframes/v117-B-tools-chot.md`. Duyệt hết, đồng ý mọi điểm tự quyết; **N11 Bỏ** (đừng đề xuất lại).

## Luật chung cho mọi gói v117 (brief trỏ về đây)
- Làm đúng bố cục mục tương ứng trong wireframe A / B (mở HTML đọc mục đó). Chữ UI qua vue-i18n: mỗi gói tạo `apps/web/src/features/<f>/i18n/<f>-v117.ts` export `{ en, vi }` (mẫu `features/accounts/i18n/accounts-v116.ts`); KHÔNG sửa `src/i18n/en.ts` / `vi.ts` (main gắn import, ghi vào "Hot file cần thêm"). Không dùng "·", em dash trong chuỗi.
- Màu qua theme token, trạng thái = icon + chữ + màu, không cuộn ngang, không gradient / blur.
- Không comment trong code. File ≤ ~400 dòng (file đã dài thì phần mới để file riêng).
- Không tự gửi prompt: điền sẵn được, submit chỉ khi người dùng bấm (F1 gửi phím menu theo exception §6 mở rộng).
- Test: `npm test -w @ccm/web -- <file>`, `npm run typecheck -w @ccm/web`; Rust `cargo test -j 4` qua PowerShell. Không build verify.
- Nhìn: thêm / sửa scene ui-shots (`apps/web/src/dev/scenes`, README `scripts/ui-shots/README.md`), chạy `node scripts/ui-shots.mjs --scene <id> --tag v117`, mở ảnh xem.
- Không git. Báo cáo `.planning/wp/v117-WP-<n>-report.md` theo khung main.

## Gói UI
| Gói | Mục | File chính (dự kiến) | Phụ thuộc | Model |
|---|---|---|---|---|
| v117-WP-1 | F4, F5 History | `features/history/**` | không | sonnet |
| v117-WP-2 | F1 trả lời trong Inbox + exception doc | Inbox feature, đường gửi phím click-menu có sẵn | không | sonnet |
| v117-WP-3 | F3 Xem và commit | TurnReview, toast, Inbox dòng xong, CommitBox | sau WP-2 (Inbox) | sonnet |
| v117-WP-4 | F8, N9, N1 fork | LaunchPicker, presets.rs, menu Board/History | sau v116-WP-4, v117-WP-1 | sonnet |
| v117-WP-5 | F7 popover quota, F2 phím + hint, N4 chip version | footer next, shortcuts, core-procs probe | sau v116-WP-5 | sonnet |
| v117-WP-6 | N12 chip hết hạn đăng nhập | features/accounts | sau v116-WP-5 | sonnet |
| v117-WP-7 | F10, F11, F13 | Cài đặt, màn trống, InfoHint | không | sonnet |
| v117-WP-8 | F12 nút "..." + lệnh palette | RailRow, BoardCard, CommandPalette | sau F9 bước 1 | sonnet |
| v117-WP-9 | N2 log CI, N8 Codex review (+ exception doc) | PrPanel, ChangesPane | không | sonnet |
| v117-WP-10 | N3 issue, N5 dọn worktree | core-desk/github, worktree | sau WP-9 | opus (xoá dữ liệu) |
| v117-WP-11 | N10 codex queue | LimitResumeChip | thử thật trước | sonnet |
| v117-WP-12 | N6 mini board, N7 phím hệ thống | apps/shell window | sau P1/P3 | sonnet |
