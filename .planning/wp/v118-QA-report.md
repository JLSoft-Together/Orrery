# v118 QA report (08/12/2026, nhánh feat/new_feat_2611, HEAD 7c31ff9e; build chạy khi HEAD còn c85fb9c5 / 7c31ff9e landed lúc 01:27, có thể sau lúc build web)

| Bước | Kết quả |
|---|---|
| typecheck (mọi workspace) | PASS |
| vitest apps/web | 437 file, 3735 test, 0 fail (không timeout) |
| cargo test --locked apps/core | 81 suite, 1254 passed, 0 failed |
| cargo test apps/shell | 773 passed, 0 failed, 4 ignored (cảnh báo unused import, không lỗi) |
| build web + gen-desk-shim + cargo build shell | PASS (20 warning shell, không lỗi) |
| E2E npm run e2e -w @ccm/shell (run.cjs, 57 script) | 553 PASS, 49 FAIL, 12 script có FAIL, exit 1 |
| ui-shots --tag v118-final | 144 ảnh: OK 44, CHANGED 24, NEW 76, OVERFLOW 0, CONSOLE 0, ERROR 0 (docs/qa/v118-final/index.html) |
| index-check | 1 lỗi: CLAUDE.md 7.8 KB vượt 7.5 KB |

## E2E FAIL theo script
- tier2, project-panes, v50-groups, v51-compact, v52-polish, v78 (crashed): `TypeError: Cannot read properties of null (querySelectorAll / getBoundingClientRect)`. Script tìm `[data-side-row]` / `[data-rail-row]` trong rail cũ; stage mode (c85fb9c5, 7c31ff9e) thay rail bằng danh sách agent nên selector null. Nguyên nhân: E2E cũ chưa cập nhật, không phải lỗi app.
- tabs-cwd (2: nút + "New terminal or tab", "no app page"), agent-map (session card hit-testable), pane-drag (5/6 fail: grip, preview, ghost), v78 (auto-collapse): cùng gốc, giao diện workspace đổi ở d27fcf7f / c85fb9c5, selector pane/header cũ.
- shell-agent (3): header text nay có thêm tên branch ("Shell\nfeat/new_feat_2611") và dòng trạng thái; assert so chuỗi cũ. Do kỳ vọng, không phải lỗi hành vi.
- v79-shots (30): luật "text<11px" bắt `text-[9px] uppercase` (CPU=9...) trong monitor; có sẵn từ trước, không liên quan commit này (cần xác nhận bằng git stash trên bản cũ).
- v73 (1): thiếu module `node_modules/sql.js` (fixtures), môi trường, không phải code.
- Không FAIL nào nằm ở file P13 (guest.rs, main.rs, window.rs, awake.rs).

## Đề xuất (không làm trong lượt này)
1. Cập nhật 10 script E2E trên sang stage mode (đặt `ccm.workspace.mode` về grid trong seed, hoặc dùng selector stage list) rồi chạy lại; sửa shell-agent theo header mới.
2. `npm i sql.js` hoặc bỏ phụ thuộc cho v73; xem lại luật 11px của v79-shots.
3. Rút CLAUDE.md dưới 7.5 KB (index-check).
4. Thiếu E2E mới: v116-WP-9 (account giả có .credentials.json giả, mở pane kiểm env CLAUDE_CONFIG_DIR, gỡ account giữ dữ liệu chung) và stage mode mở 2 pane / chuyển grid; run.cjs cũng không liệt kê các script v109-v114 mới.
5. Build lại web + shell rồi chạy lại 12 script FAIL để chắc HEAD 7c31ff9e.
6. 24 ảnh CHANGED (launch-picker, launch-picker-single...) cần chủ nhân duyệt rồi cập nhật baseline.
