# Mac e2e: pane agent giả, thông báo (MAC-C2)

- `sandbox.mjs` đặt `claude` / `codex` giả (`fixtures/fake-agent.mjs`) đầu PATH, `.zprofile`, `.zshrc`; `E2EAgentSeed` từ chối khởi động nếu `claude` đầu PATH không nằm trong `ORRERY_E2E_AGENT_BIN`. Chế độ `waiting` / `idle` đọc từ `<claude>/e2e-agent-mode`.
- Fake agent giữ `startedAt` cố định (đổi là monitor coi như process mới, terminal cũ `stale` chiếm pid) và vẽ composer 2 vạch `─` + `❯` để core nhận `typed_now` trước khi gõ Enter. Sandbox có sẵn `claude/sessions` để watcher gắn ngay (thiếu thì poll 4s, lỡ trạng thái `working`).
- `seed workspace {waiting}`: ẩn app (`NSApp.hide`) trước, vì app đang ở trước thì không có thông báo. `deactivate()` không đủ.
- `toast-reply`: `UserNotificationPoster.capture` (chỉ `ORRERY_E2E`) giữ thông báo thay cho `UNUserNotificationCenter`; trả lời đi qua `route`, chính hàm `didReceive` gọi.
- `mcp` nhận `e2ePane` + `e2eCwd` trong args để gọi tool dưới tên pane agent; `terminal.text` nhận cả id tab lẫn id pane hub.
