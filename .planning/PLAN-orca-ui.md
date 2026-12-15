# PLAN: UI native theo hướng Orca (2026-12-15)

Nguồn: `.planning/research/orca/orca-research.md` (Orca, MIT) và `.planning/research/orca/orrery-current.md` (UI hiện tại). Quyết định: `.planning/native-ui/DECISIONS.md` mục 2026-12-15.

## Chủ nhân đã chốt
- Chỉ áp vào bản native (Windows GPUI, macOS SwiftUI). UI Vue giữ nguyên.
- Desktop ghép desktop: cây máy > project > worktree > session.
- Giữ các theme hiện có.
- Session mặc định là terminal, 1 phím chuyển sang chat view của cùng session.

## Thay đổi vào spec native

| # | Thay đổi | Lấy từ Orca | Sửa spec | Phase |
|---|---|---|---|---|
| O1 | Sidebar 1 cây: máy > project > worktree / branch > session. Mỗi dòng có status dot, tên agent, model, tuổi. Gộp rail 3 mode + 3 cách gom thành 1 cây có fold | sidebar workspace-card / worktree-list | SPEC-08a P4 rail, SPEC-04 size | P4 |
| O2 | Status bar dưới cùng: quota từng provider (% + giờ reset), RAM app, số terminal, số port, số máy, update. Gộp NextQuotaBar, HeaderStatusPopover, Resources | status-bar | SPEC-08a P4 header / footer | P4 |
| O3 | Bớt chrome. Chân rail chỉ còn Settings + Help. Usage, History, Devices, Disk, Extensions, Telegram vào Ctrl+K và các trang cấp app ở đầu sidebar (Search, Inbox / Needs you, Tasks) | app-rail, rail-page | SPEC-08a P4, SPEC-08b P8 palette | P4, P8 |
| O4 | Pane là card viền mảnh trên khung shell chung, seam 1px giữa các nhóm, tab dạng pill | STYLEGUIDE pane cards | SPEC-04 §1.4 token, SPEC-05 / 06 | P5 |
| O5 | Elevation chỉ 3 mức (hairline, shadow nhỏ, floating). Tint tạo từ token, không thêm hex. Áp cho mọi theme đang giữ | STYLEGUIDE tokens | SPEC-04 §1 | P3 / P4 |
| O6 | Quy tắc phản hồi theo thời gian: dưới 100ms không hiện gì, dưới 1s chỉ disable, 1 đến 3s spinner, trên 3s nhãn theo bước, hoãn 200ms, giữ nguyên bề rộng. Đưa vào lint / checklist QA | ux-rules.md | SPEC-04, SPEC-09 | mọi phase |
| O7 | Chat view của cùng session (1 phím chuyển), composer dưới: @ file, / lệnh, model, chế độ quyền. Gõ là chủ nhân gõ vào pane, không thêm ngoại lệ | native-chat | SPEC-08b P8 chat | P8 |
| O8 | Inbox "Cần bạn": gom yêu cầu duyệt / câu hỏi từ mọi máy, mỗi mục 1 card, ghim tiêu đề | Needs you | SPEC-08a P4 Inbox | P4 |
| O9 | Jump palette (Ctrl+J) nhảy giữa session / worktree, tách khỏi Ctrl+K lệnh | cmd-j | SPEC-08b P8 | P8 |
| O10 | Ghi chú theo dòng trên diff, gửi cho agent (điền sẵn vào composer, chủ nhân bấm gửi) | annotate-ai-diff | SPEC-08a P7 | P7 |
| O11 | Ghép desktop-desktop: dùng lại giao thức remote (Noise, LAN / relay, role). Máy kia hiện trong cây, mở pane / xem / gõ theo role | Remote Orca Server | SPEC mới + ngoại lệ core principle | P10 |
| O12 | Điện thoại: xếp hàng tin khi mất mạng, bản nháp giữ qua restart, hàng phím phụ cho terminal, Quick Commands đồng bộ, màn Cần bạn gom mọi máy | mobile | `apps/mobile` (Flutter, làm được trước native) | riêng |
| O13 | Thông báo gom nhóm theo session / project từ đầu, có giới hạn tần suất | issue #20982 | SPEC-08a P4 toast | P4 |
| O14 | Bench hiệu năng như Orca: idle CPU, main-thread jank, cold park terminal ẩn | bench:* | SPEC-09 perf | mọi phase |

## Việc làm ngay (không chờ native)
1. Ghi ngoại lệ core principle cho O11 vào `docs/core-principle.md` + `CLAUDE.md` (chủ nhân đã chọn = duyệt).
2. Sửa spec: SPEC-04 (O4 O5 O6), SPEC-08a (O1 O2 O3 O8 O10 O13), SPEC-08b (O7 O9), SPEC-09 (O6 O14), thêm SPEC-11 ghép desktop (O11). Sinh lại `wp.json` bằng `scripts/wp-index.mjs`.
3. Wireframe HTML 3 màn native cho chủ nhân duyệt: shell + sidebar cây + status bar, pane terminal / chat, Inbox Cần bạn.
4. O12 trên app Flutter: làm như gói riêng sau release 4.1.2.

## Fork từ Orca (chủ nhân 15/12/2026: "cần thiết cứ fork cách làm của Orca")
- Được port thẳng logic, cấu trúc, token, copy UI, test case của Orca (MIT) khi cần: giữ copyright notice MIT trong `THIRD_PARTY_NOTICES` và ghi nguồn file Orca ở `.code_index` / spec. Ưu tiên fork: transport/connection (calm-connection-state, held-retry), drafts + queue offline của mobile, quy tắc feedback, token shell / pane card, bench perf.
- Orrery viết lại sang Rust / GPUI / SwiftUI / Flutter vì khác stack, không nhúng Electron / React.

## Không lấy
- Phone toàn quyền không phân role: Orrery giữ role view / chat / full.
- Relay cần đăng nhập tài khoản: Orrery giữ relay tự dựng, không tài khoản.
