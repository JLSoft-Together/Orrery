# RESEARCH v118: UI Workspace dễ dùng, trực quan hơn

Đầu ra chính: `.planning/wireframes/v118-workspace-options.html` (4 hướng A / B / C / D, ảnh Codex, nút chọn, khối Chốt). Nguồn trang: `.planning/wireframes/v118-workspace/options.src.html`, build bằng `build_page.py` của skill app-update-proposal.

## Hiện trạng (file:line, đường dẫn dưới `apps/web/src/features/`)

- Tab bar 36px next (`next/tokens.css:193`), AppHeader 52px, footer 26px (`style.css:256`): khoảng 140px chrome cố định, cộng 28px header mỗi pane.
- Header pane terminal `workspace/components/TermPane.vue:1561-1904`: 16 loại chip (remote, clash, subagent, context gauge, tokens, worktree, compact x2, status, process, peer, dev server, overlap, workflow, limit resume, hidden count) + 4 nút pin (`lib/paneHeadActions.ts:15` theo độ rộng 320 / 260 / 200px) + ..., zoom, split, close. Next ẩn phần lớn tới khi hover (`TermPane.vue:448` REVEAL).
- Chữ trạng thái chỉ hiện khi asked / failed / ended (`lib/paneHead.ts:42`); tab next chỉ là chấm màu; flash attention chỉ màu (`TermPane.vue:1967`).
- Chip diff "+N -M" chỉ để nhìn, ẩn dưới 480px (`TermPane.vue:1596`); mở Turn changes qua nút pin hoặc menu ....
- Zoom / split / close viết 2 lần: `TermPane.vue:1854-1902` và `ViewPaneControls.vue:60-116`.
- 4 đường mở agent: + tab (`WorkspaceView.vue:2009`), LaunchPicker màn trống, + sidebar, SplitMenu "Other project" (`SplitMenu.vue:16`). Chưa có mở 1 click vào project của tab.
- 4 đường tới pane chờ: InboxChip (`WorkspaceView.vue:2050`), chip footer (`lib/footerChips.ts:41`), chip header, Ctrl+Shift+A (`stores/workspace.ts:1397`).
- LayoutMenu chỉ có ở next và chỉ hiện khi hover (`WorkspaceView.vue:2046`); preset khoá khi có group, lý do nằm trong tooltip.
- Layout là cây split nhị phân (`lib/splitLayout.ts:3`), 6 preset (`lib/layoutPresets.ts:3`), undo (`lib/layoutUndo.ts`), reopen stack 10 pane (Ctrl+Shift+Z).
- PaneOverview Ctrl+Tab có lọc gõ chữ (`composables/usePaneOverview.ts:103`): nền cho hướng D.
- Khoảng 40 phím workspace (`lib/workspaceKeys.ts`), nhiều tổ hợp 3 phím, Mac khác Windows.
- Khoảng 40 nhánh `isNext` trong TermPane: 2 thế hệ UI song song.

## Vấn đề theo mức đau (tần suất x mức khó)

| # | Vấn đề | Tần suất | Khó | Ghi chú |
|---|---|---|---|---|
| 1 | Header pane quá nhiều chip, nút ẩn hiện theo độ rộng | mỗi lần nhìn pane | cao | không đoán được nút ở đâu |
| 2 | Trạng thái pane chủ yếu là màu / chấm | liên tục | cao | trái luật icon + chữ + màu |
| 3 | Mở agent đúng project mất 3 thao tác | nhiều lần / ngày | vừa | luôn qua picker |
| 4 | Nhiều đường trùng tới pane chờ, không đường nào "luôn thấy" | nhiều lần / giờ | vừa | |
| 5 | Diff turn: chip không bấm được, nút bị ẩn khi pane hẹp | sau mỗi turn | vừa | v117 F3 làm luồng commit, chưa sửa lối vào trên header |
| 6 | Layout / saved layout chỉ qua hover hoặc menu chuột phải | vài lần / ngày | thấp | |
| 7 | Menu pane / tab / sidebar khác thứ tự, khác tên | thỉnh thoảng | thấp | |

## Số thao tác (đường chuột dễ thấy; D đếm phím)

| Việc | Nay | A | B | C | D |
|---|---|---|---|---|---|
| Mở agent đúng project | 3 | 1 | 1 | 2 | 3 |
| Tới pane đang chờ | 2 | 1 | 1 | 1 | 1 |
| Chia pane | 2 | 1 | 1 | 2 | 1 |
| Chuyển pane ở tab khác | 2 | 2 | 1 | 1 | 2 |
| Xem diff turn | 2 | 1 | 1 | 1 | 1 |
| Tổng | 11 | 6 | 5 | 7 | 8 |

## 4 hướng

- **A Lưới gọn** (Zed / VS Code panel): giữ lưới, header 1 dòng 24px chỉ trạng thái + tên, nút hiện khi hover / focus; tab project có số chờ, + mở agent ngay; câu hỏi agent ghim đáy pane. Công M 4-6 ngày, rủi ro thấp, dựa trên F9.
- **B Danh sách + sân khấu** (Conductor, Cursor agent panel, Claude Code desktop): sidebar list agent theo project, "Cần bạn" ghim đầu; vùng chính 1-2 pane lớn. Công L 8-12 ngày, rủi ro vừa; lưới giữ làm chế độ phụ.
- **C Bảng trạng thái** (Linear board): 4 cột Cần bạn / Đang chạy / Xem lại / Rảnh, terminal là drawer. Công L 10-14 ngày, rủi ro cao, dễ trùng vai Monitor / Board.
- **D Bàn phím trước** (WezTerm, tmux, Warp command palette): gần như không chrome, PaneOverview Ctrl+Tab thành switcher có ô lệnh. Công M 5-7 ngày, rủi ro vừa (trùng phím terminal).

Gợi ý của con: A làm nền (ít rủi ro, ship dần) + lấy nhóm "Cần bạn" của B làm mục đầu sidebar hiện có. C để sau vì trùng Board.

## Điểm nhỏ (độc lập hướng, không trùng v117)

P1 chữ trạng thái luôn hiện; P2 chip diff bấm được; P3 + trên tab mở agent ngay; P4 nút layout luôn thấy, ghi lý do khoá; P5 pane chờ giữ viền + câu hỏi; P6 gom chip footer chờ vào Inbox chip; P7 giữ Alt hiện số pane (cần thử trùng readline); P8 menu pane / tab / sidebar cùng thứ tự.

## Rủi ro

- Mọi hướng phải giữ ngoại lệ core principle như cũ: trả lời 1 / 2 trong pane là click menu §6 (đã có), không tự gửi prompt.
- Ctrl+Alt+D (diff, hướng D) và Alt+số (P7) cần kiểm trùng với phím terminal / readline trước khi chốt.
- B và C đổi mô hình tư duy: cần giữ lưới làm chế độ phụ, có cờ chuyển.
