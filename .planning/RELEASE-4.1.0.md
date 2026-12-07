# RELEASE 4.1.0

Release 2026-12-08 (tag v4.1.0): gói v115 (làm gọn UI), v116 (nhiều tài khoản Claude / Codex), v117 (UX hằng ngày và công cụ), v118 (Workspace mới: danh sách agent bên trái, terminal lớn bên phải).

## Tiếng Việt

### Mới
- Workspace mới: danh sách agent theo project bên trái, nhóm "Cần bạn" luôn ở đầu, 1 hoặc 2 terminal lớn bên phải. Lưới cũ vẫn chuyển lại được.
- Nút "+ Thêm project" đầu danh sách và nút + cạnh từng project để mở agent đúng chỗ bằng 1 bấm.
- Pane luôn hiện chữ trạng thái; pane đang chờ có viền vàng; bấm chip "+N -M" để xem thay đổi của lượt.
- Nhiều tài khoản Claude / Codex: mỗi pane chạy bằng tài khoản riêng, đăng nhập ẩn, chọn tài khoản trong LaunchPicker, Ctrl+Alt+A, "Tiếp tục bằng tài khoản khác" khi chạm limit.
- Quota theo từng tài khoản: thanh 2px luôn hiện, tốc độ dùng và giờ dự kiến hết, chip sắp hết hạn đăng nhập có nút "Đăng nhập lại".
- Inbox: trả lời menu và câu hỏi ngay trên dòng Inbox (Ctrl+Alt+Q).
- Lịch sử: tìm trước, thống kê gập lại, khối tiếp tục session bấm được.
- Review lượt: commit 1 lượt từ Turn review với message lấy từ tóm tắt của agent; nút "Review và commit" trên toast xong việc.
- Git: gửi log CI lỗi cho agent từ PR panel; "Review bằng Codex" cho thay đổi chưa commit; mở worktree + agent từ GitHub issue; dọn worktree đã merge hàng loạt.
- LaunchPicker: dòng "Dùng gần đây", đặt tên session, Fork session.
- Ctrl+Shift+K mở bảng lệnh ngay trong terminal; chip báo phiên bản CLI lệch.
- Board gọn hơn, xem nhanh file khi rê chuột, lệnh hay dùng; bỏ tab Quỹ đạo.
- Settings: trang bị khoá có giải thích, màn trống có nút làm tiếp.

### Sửa lỗi và hiệu năng
- Hiệu ứng sao mặc định tắt, chỉ 1 lớp nhấp nháy, dừng khi cửa sổ ẩn: CPU lúc rảnh giảm khoảng một nửa.
- Ghi cấu hình tài khoản an toàn (ghi tạm rồi đổi tên, chặn xoá hàng loạt), không bao giờ lộ biến môi trường đăng nhập.
- Báo 1 lần khi tài khoản của pane không còn; lỗi gh khi tạo / merge PR dễ đọc hơn.

## English

### New
- New Workspace: agents listed by project on the left, a "Needs you" group pinned on top, one or two large terminals on the right. The old grid is still one switch away.
- "+ Add project" at the top of the list and a + next to each project open an agent in the right place in one click.
- Panes always show a status word; waiting panes get an amber frame; click the "+N -M" chip to see the turn's changes.
- Multiple Claude / Codex accounts: each pane runs with its own account, hidden login, account pick in LaunchPicker, Ctrl+Alt+A, "Continue with another account" at the usage limit.
- Per-account quota: always-on 2px track, burn rate and ETA, a login-expiring chip with "Sign in again".
- Inbox: answer menus and questions right from Inbox rows (Ctrl+Alt+Q).
- History: search first, collapsible stats, actionable resume blocks.
- Turn review: commit one turn with a message from the agent summary; "Review and commit" on the done toast.
- Git: send a failing CI log to an agent from the PR panel; "Review with Codex" for uncommitted changes; open a worktree and agent from a GitHub issue; bulk clean merged worktrees.
- LaunchPicker: last used row, session name, Fork session.
- Ctrl+Shift+K opens the palette inside terminals; a chip when the CLI version drifts.
- Compact Board, hover file preview, frequent commands; the Orbit tab is gone.
- Settings: locked pages explain why, empty states offer the next step.

### Fixes and performance
- Star effect off by default, a single twinkle layer, paused while hidden: idle CPU roughly halved.
- Account config writes are atomic with a mass-delete guard; login env vars never leak.
- One-time notice when a pane's account no longer exists; readable gh errors in PR create and merge.

## Chưa có trong bản này
- macOS: chưa thử 4.1.0 trên Mac.
- Workspace mới: cặp 2 pane chưa nhớ sau khi mở lại app; kéo thả có thể bị Browser pane che.
- Giảm tải webview khi ẩn tray (P13): đo chưa thấy lợi, để bản sau.
