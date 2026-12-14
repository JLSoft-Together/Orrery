## v118-E2E-fix: cập nhật E2E sau Workspace stage mode, trước release 4.1.0
- Nguồn: `.planning/wp/v118-QA-report.md`. HEAD hiện tại: feat/new_feat_2611 (có 7c31ff9e). Stage mode là mặc định đã chốt (chủ nhân 08/12), lưới là chế độ phụ (`localStorage ccm.ws.layoutMode` = `grid` | `stage`, xem `apps/web/src/features/workspace/lib/stage.ts`).
- Bước 1: build lại: `npm run build -w @ccm/web`, `node scripts/gen-desk-shim.mjs`, PowerShell `cd apps/shell; cargo build -j 4`.
- Bước 2: với mỗi script fail (tier2, project-panes, v50-groups, v51-compact, v52-polish, v78, tabs-cwd, agent-map, pane-drag, shell-agent): xác định LỖI APP THẬT hay TEST CŨ. Đặc biệt soát agent-map ("session card hit-testable": có phần tử nào của stage che card không?) và tabs-cwd ("no app page"). Lỗi app thật: ghi rõ file:line + cách tái hiện vào báo cáo, sửa nếu nhỏ (≤ ~20 dòng, trong apps/web/src/features/workspace/**), lớn thì dừng báo.
- Test cũ: script kiểm tính năng lưới thì đặt `ccm.ws.layoutMode=grid` trong seed / trước khi load (giống cách script đang seed localStorage); script kiểm rail chung thì cập nhật selector. shell-agent: cập nhật kỳ vọng header mới (tên branch + dòng trạng thái).
- Thêm 1 script E2E mới `apps/shell/e2e/v118-stage.cjs` (đăng ký trong run.cjs): mặc định stage, danh sách agent theo project có "+ Thêm project", bấm 1 agent thì terminal đó active và nhận focus (document.activeElement nằm trong pane đó), chuyển 2 pane, chuyển lưới rồi về stage, xterm không bị unmount (cùng phần tử).
- v79-shots (luật text<11px): `git log -S "text-[9px]"` xác định có từ trước 4.0.11 (tag v4.0.11) hay mới. Mới thì sửa sang token; cũ thì ghi "có từ trước", không sửa.
- v73: thiếu sql.js là môi trường, chỉ ghi lại.
- Bước 3: chạy lại từng script đã sửa + v118-stage + 5 script ngẫu nhiên đang pass, rồi `npm run e2e -w @ccm/shell` toàn bộ nếu máy đủ tải (CPU ≤ 90%).
- Luật: không git; không comment trong code; tìm bằng rg; cargo `-j 4`; mỗi lúc chỉ chạy 1 app E2E; tắt hết app sau khi xong.
- Model: sonnet. Báo cáo `.planning/wp/v118-E2E-fix-report.md` (≤ 20 dòng: từng script -> lỗi app / test cũ -> đã sửa gì; số PASS/FAIL toàn bộ cuối; commit message đề xuất).
## Nhật ký
- build web+shim+cargo xong. 3 script d?u fail do rail cu (stage m?c d?nh). Th�m default ws mode grid trong cdp.cjs launch (opts.wsMode / CCM_E2E_WS_MODE).
- 10 script sửa xong bằng default grid; agent-map: thêm openSessionTab trước bước 6 (Esc đóng tab, hành vi v115, test cũ). Còn v79-shots, v73, v118-stage, toàn bộ.
- v118-stage.cjs viết xong, 19 PASS, đăng ký run.cjs. v79-shots 9px có từ trước (4573ebcd, trước v4.0.11). Chạy toàn bộ npm run e2e.
- p3/rail: Ctrl+Tab = MRU overview (v115), cập nhật selector + thả Ctrl; v25: mở shell trước guide; explorer-menu: chờ focus menu (flaky). Chạy full lần 2.
- Báo cáo ghi xong.
