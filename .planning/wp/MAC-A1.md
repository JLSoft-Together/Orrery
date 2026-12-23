## MAC-A1: Mở trong Orrery (session chạy ngoài app)
- Mục tiêu: app mac có đủ hành vi "Open in Orrery" như Windows; flow do Telegram / điện thoại khởi động cũng mở pane trên mac.
- Đọc: `.planning/HANDOFF-2026-12-23-1400-mac.md` mục 3a, `.planning/PLAN-external-handoff.md`, `docs/claude-code-integration.md` §11ay, mẫu `apps/win/src/vm/adopt.rs`, `apps/win/src/app/root_adopt.rs`, chuỗi trong `apps/win/i18n` (key `adopt.*`), wireframe `.planning/wireframes/external-handoff.html`.
- Phạm vi: `apps/mac/Sources/{Router,FeatureRail,FeatureInbox,FeatureWorkspace,OrreryBridge,FeatureNotify}` và test tương ứng. Pane mới đi qua đường mở pane sẵn có của gói N7 (`Router/AppModel+WorkspaceRequests.swift`, `PaneRequestDesk.swift`) hoặc đường resume có sẵn.
- Cấm đụng: `apps/win`, `apps/core` (cần đổi thì dừng, báo main), `FeatureSettings`, `FeatureGit`, `FeatureAgentTools`, `AppShell/Core`.
- Tiêu chí:
  1. Tag "Ngoài Orrery" ở hàng rail theo event `external`; nút khi hover thay tag, tên session không bị mất chỗ. Lúc mở app lấy `op:list` + `op:flows` để có trạng thái ban đầu.
  2. Nút ở: hàng rail (nút + menu), header session, Inbox, thông báo "đang chờ" của session ngoài nếu kiến trúc thông báo mac cho phép (không thì nói rõ vì sao).
  3. Start rồi hộp xác nhận theo plan idle / busy / asking / gone + câu `fresh`; rồi confirm kèm `stamp`. Đúng 1 confirm.
  4. Banner flow waiting / asking / stopping, có Huỷ (ẩn khi stopping); failed hiện lý do, đủ mọi mã lỗi trong contract.
  5. `open`: mở pane mới trong `cwd`, resume `sessionId`; `fresh:true` thì mở agent mới, không `--resume`, không focus nhầm pane trống có sẵn. Mỗi `flow` mở đúng 1 pane kể cả khi event tới 2 lần, hoặc event và reply cùng báo `open`.
  6. Không tự gửi prompt, không tự làm khi không có click.
- Test: model thuần (plan, lỗi, flow trùng, event muộn, fresh) + snapshot hàng rail, banner, hộp xác nhận.
- Nhìn thấy được: có (snapshot test thay cho chạy app).
- Báo cáo: `.planning/wp/MAC-A1-report.md`
