# v115 đề xuất UI (ảnh Codex)

Nguồn: screenshot thật Mist sáng (`docs/qa/v114/WP-114a/01-peek-shell.png`, `docs/qa/v113/WP-113e2/01-hero-ready.png`), Board cũ (`docs/screenshots/monitor.png`), số đo RAM/CPU 02/12. Bối cảnh: chủ nhân chốt bỏ tab Quỹ đạo, giữ Agent Map, chọn "Ngủ khi ẩn".

| Id | Tên | Vấn đề | Hướng sửa | Ảnh |
|---|---|---|---|---|
| U1 | Board gọn kiểu Mist | Thẻ Board lặp nút "Mở trong Workspace" ở mọi thẻ, 2 dòng trạng thái, cột "Cần chủ nhân" tô nền vàng cả cột | Thẻ 1 chip trạng thái (icon + chữ + màu), bấm thẻ = mở Workspace, pill "3 subagent" mở cây agent; chỉ viền cột chờ màu amber | `ux_u1` |
| U2 | Cây agent mở từ Board | Bỏ Quỹ đạo thì cây main → sub-agent cần đường vào mới | Breadcrumb "← Bảng / tên session", panel Session trái, Agent Map phải | `ux_u2` |
| U3 | Tổng quan pane `Ctrl+Tab` | Nhiều pane phải bấm từng tab | Lưới thumbnail chữ terminal + chip trạng thái, gõ để lọc, thả Ctrl để nhảy | `ux_u3` |
| U4 | Icon tray theo trạng thái | Tray không cho biết đang chạy / chờ / lỗi / ngủ | 5 biến thể icon, đọc rõ ở 16 px trên taskbar sáng và tối; khớp "Ngủ khi ẩn" | `ux_u4` |
| U5 | Minh hoạ empty state | Màn trống chỉ có 1 dòng chữ xám ("Chưa có session nào.") | 3 minh hoạ line-art teal + 1 nút hành động: Board trống, Workspace trống, chưa ghép điện thoại | `ux_u5` |

Số `[tự chốt]`: thumbnail U3 tối đa 12 ô; U4 icon 16/20/24/32 px; U5 minh hoạ ≤ 120 px cao, SVG.
