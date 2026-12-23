# PLAN: "Mở trong Orrery" cho session mở ngoài (23/12)

Chủ nhân chọn: nút "Mở trong Orrery" (không làm hook permission đồng bộ, không shim, không channel). Mục tiêu: session Claude Code / Codex chạy ở terminal ngoài (Windows Terminal, VS Code, cmd) chuyển được vào pane Orrery để Telegram, điện thoại, toast, click menu dùng được như pane thường.

## Hành vi

1. Session ngoài = session live mà không pane Orrery nào giữ (đã có: `open_session` với `resume` trả `live`).
2. Nút "Mở trong Orrery" ở: hàng session trong rail (menu + nút nhỏ), header chi tiết session, toast "đang chờ" của session ngoài, Inbox. Telegram: lệnh / nút "Mở trong Orrery" trên tin báo của session ngoài. Điện thoại: nút trên thẻ session (role `chat` trở lên).
3. Bấm:
   - Session ngoài đang rảnh (chờ prompt, không có turn chạy, không có hộp hỏi): hỏi 1 lần "Đóng session ở terminal ngoài và mở lại trong Orrery?" (desktop: hộp xác nhận; Telegram / điện thoại: nút xác nhận). Đồng ý: Orrery dừng tiến trình `claude` / `codex` ngoài (chỉ đúng pid của session, không đụng shell / cửa sổ terminal), chờ thoát (max 10 s), mở pane `--resume <id>` cùng `cwd`, focus pane.
   - Đang chạy turn hoặc đang có hộp hỏi: không dừng. Pane hiện trạng thái "Chờ session ngoài rảnh" + nút Huỷ; khi rảnh thì làm như trên (vẫn cần xác nhận đã bấm lúc đầu). Có hộp hỏi đang chờ thì nói rõ "trả lời ở terminal ngoài trước".
   - Chủ nhân tự `/exit` ở terminal ngoài trong lúc chờ: mở pane ngay.
4. Không tự làm khi không có click của chủ nhân. Không gửi prompt nào. Dòng lệnh resume chỉ chạy lại session đã có.
5. Lỗi: không tìm thấy pid, dừng không được, transcript đổi trong lúc chờ (turn mới bắt đầu) thì huỷ và báo lý do.

## Core principle

Ghi ngoại lệ mới trong `docs/core-principle.md` + CLAUDE.md: "Owner click 'Open in Orrery' on an external idle session stops that agent process and resumes it in a new pane; never automatic, never during a turn or a pending question."

## Phạm vi gói

- core: phát hiện session ngoài + rảnh (monitor đã có trạng thái), kênh mới `ccm:session-adopt` (add-only) làm dừng + chờ + mở pane, sự kiện tiến độ; lệnh Telegram + nút; remote proto cho điện thoại (role chat+).
- win: nút ở rail / chi tiết / toast / Inbox, pane trạng thái chờ, i18n en + vi.
- mac: báo máy mac làm phần SwiftUI sau.
- Test: core unit (rảnh / bận / hộp hỏi / tự thoát / timeout / pid lạ), win e2e với fake session ngoài (`scripts/demo-fixture.mjs`).

## Cần chủ nhân xem

Wireframe: `.planning/wireframes/external-handoff.html`.
