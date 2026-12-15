# Nghiên cứu Orca (stablyai/orca), 2026-12-15

Nguồn: https://orca.dev/, https://github.com/stablyai/orca. Main đã kiểm lại bằng `gh` các số sau: MIT, TypeScript, 183k sao, v1.4.310 (2026-12-14), Android pre-release v0.0.78. Mục ghi "chưa kiểm" là chưa đối chiếu với code.

## 1. Tổng quan
- Orca tự gọi là "agent development environment". Chạy nhiều agent song song (Claude Code, Codex, Grok, CLI tuỳ ý), mỗi agent 1 git worktree. Có Bots (Slack, Linear, GitHub, Sentry, webhook), Automations, CLI, plugin, app điện thoại.
- License MIT, nên dùng lại được ý tưởng, token và code (phải giữ copyright notice). Phần relay cloud cần đăng nhập.
- Desktop dựng bằng Electron + React + TypeScript + Tailwind v4 + Radix / shadcn + Zustand + lucide + Monaco + xterm (WebGL) + node-pty + ssh2. Helper native nằm ở `native/` (Rust / Swift): terminal host, sidecar, menu bar.
- Mobile dựng bằng Expo React Native, terminal chạy xterm trong WebView, mã hoá bằng libsodium / tweetnacl.
- Ra bản gần như mỗi ngày.

## 2. Cách tổ chức thông tin
- Sidebar là 1 cây: host > project > worktree > session. Mỗi dòng session có status dot, tên model và tuổi (`components/sidebar/`).
- Trang cấp app gồm Tasks, Automations, Bots, Activity, Settings. Jump palette Cmd+J để nhảy giữa session (`cmd-j`, `session-search`).
- Tạo workspace thì chọn host (local, SSH, Remote Server, cloud VM).
- Cùng 1 session xem được dạng Chat UI hoặc raw CLI, chuyển qua lại không mất context (`components/native-chat`).
- Mọi pane (terminal, chat, browser, editor, diff) là 1 card viền mảnh nằm trên khung shell chung.
- Review diff: ghi chú vào đúng dòng đổi rồi gửi lại cho agent.
- Status bar hiện quota từng provider (% + giờ reset), RAM, số terminal, số port, số host, account, update (`components/status-bar/`).

## 3. Hệ thị giác (`docs/STYLEGUIDE.md`, `src/renderer/src/assets/main.css`)
- Chủ đạo đơn sắc và yên: chrome dùng xám trung tính, màu chỉ dùng cho trạng thái (selection, destructive, git).
- Font Geist. Cỡ chữ: body 14, sidebar / dòng dày 13, phụ 12, caption 11, badge 10. Chat có thang riêng và có lint ép.
- Token kiểu shadcn: `--background`, `--sidebar`, `--border` là hairline (dark `rgb(255 255 255/.07)`), `--radius` 0.625rem. Tint chỉ tạo bằng `color-mix` từ token, cấm thêm hex.
- Chỉ có 3 mức elevation: hairline, shadow-xs, shadow-floating.
- Tab dạng pill, không gạch chân. Các nhóm ngăn bằng seam 1px, vùng kéo rộng hơn phần nhìn thấy.
- Icon chỉ dùng lucide, size-4. Chip phím tắt hiển thị đúng theo platform.
- Quy tắc phản hồi theo thời gian (`docs/styleguide/ux-rules.md`):
  - 0 đến 100ms: không hiện gì;
  - đến 1s: chỉ disable;
  - 1 đến 3s: spinner;
  - trên 3s: nhãn theo từng bước.
  - Hoãn loading 200ms; giữ nguyên bề rộng khi đổi nhãn.
  - Test với độ trễ SSH 50 đến 200ms.

## 4. Remote, nhiều host, điện thoại
- 3 cách chạy: SSH host (cài managed server), Remote Orca Server (`orca-ide serve`, ghép bằng access link, client chỉ là UI), cloud VM cho mỗi worktree (`orca.yaml`).
- Điện thoại ghép bằng QR, mã sống 10 phút, có device token, thu hồi được. Kết nối ưu tiên relay WSS (cần đăng nhập), LAN qua WS port 6768. Có E2EE (chi tiết thiết kế chưa kiểm). Máy đã ghép có toàn quyền, không có chế độ chỉ đọc.
- Tính năng trên điện thoại:
  - xem trạng thái agent trên mọi host;
  - chat hoặc terminal, có hàng phím phụ;
  - quick reply, gửi ảnh và file, nhập giọng nói;
  - Quick Commands đồng bộ với desktop;
  - duyệt và sửa file, git (stage, commit, conflict);
  - tạo workspace, hand over;
  - màn "Needs you" gom mọi yêu cầu duyệt;
  - push khi agent xong;
  - mất mạng thì tin chat được xếp hàng chờ gửi, bản nháp giữ qua restart.
- So với Orrery:
  - Orrery hơn ở: role cho từng điện thoại, link chỉ xem, push có che secret.
  - Orca hơn ở: nhiều host trong 1 danh sách, xếp hàng tin khi mất mạng, bản nháp bền, giọng nói, Quick Commands, màn "Needs you", trạng thái kết nối êm (calm-connection-state).

## 5. Hiệu năng
- PTY chạy trong process Rust riêng (`native/orca-terminal-host`). xterm dùng WebGL. Terminal không hiển thị thì "cold park".
- Có bộ script đo: bench idle-cpu, main-thread-jank, renderer-quadratic-scans, session-write-hot-path, cold-park, daemon-coldstart.

## 6. Ý tưởng nên lấy (15)
1. Cây host > project > worktree > session, mỗi dòng có model + tuổi + status dot.
2. Chat và terminal của cùng 1 session, chuyển qua lại không mất context.
3. Status bar: quota theo provider (% + giờ reset), RAM, terminal, port, host.
4. Pane là card viền mảnh trên khung shell chung, seam 1px.
5. Tab dạng pill, nhóm không có focus thì pill nhạt.
6. 3 mức elevation, tint bằng color-mix, cấm hex mới.
7. Quy tắc phản hồi theo thời gian (0 / 100ms / 1s / 3s, hoãn 200ms).
8. Màn "Needs you" gom yêu cầu duyệt từ mọi host.
9. Jump palette nhảy giữa session.
10. Ghi chú diff theo dòng, gửi lại cho agent.
11. Remote Server: máy khác ghép bằng access link, session sống ở server.
12. Điện thoại xếp hàng tin khi mất mạng, bản nháp giữ qua restart.
13. Quick Commands đồng bộ, hàng phím phụ cho terminal, giọng nói.
14. Thông báo gom nhóm ngay từ đầu (Orca đang có issue bị quá nhiều thông báo: #20982).
15. Style guide có lint ép buộc (ast-grep), chip phím tắt đúng platform.

Issue UX Orca chưa giải: #63201 (sidebar, khái niệm session / handoff), #43642 (footer chat thiếu tên project), #42328 (composer).
