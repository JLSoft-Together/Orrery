---
date: 2026-12-14
project: Orrery
category: telegram
tags: [telegram, inbound, orrery-api, receiving, handler]
status: fixed
files: [apps/web/src/App.vue, apps/core/crates/core-desk/src/telegram/shape.rs::Shape, apps/core/crates/core-desk/src/telegram/settings.rs::set, apps/shell/src/host_telegram.rs::ASK_TIMEOUT, apps/core/crates/core-desk/src/telegram/fast.rs::Tg::answer_here, apps/shell/src/web_gate.rs::WebGate, apps/shell/src/wake.rs]
---

# Nhắn bot báo "Orrery chưa sẵn sàng (cửa sổ đang đóng?)" dù token, nhận lệnh, session đều bật

## Triệu chứng
Bot đã connect, session mở trong Orrery, nhắn Telegram vẫn trả "Orrery chưa sẵn sàng".

## Nguyên nhân
1. Handler inbound chỉ cài trong `useWorkspaceView.ts` (WorkspaceView mount lazy) nên ask `ccm:orrery` không có ai trả, `parse_inbound_result` map lỗi lạ thành "unavailable".
2. `receiving` chỉ sống trong RAM, mở lại app là tắt.
3. Ask timeout 5s quá ngắn lúc web đang khởi động.

## Solution
`App.vue` gọi `installTelegramInbound()` ngay khi có terminal; `Shape.receive` lưu xuống file, mặc định `true`, `register` bật poll 1 lần; `ASK_TIMEOUT` 15s.

## Biến thể 2026-12-14

### Triệu chứng
Sau lần sửa trước vẫn gặp "Orrery chưa sẵn sàng (cửa sổ đang đóng?)", nhất là khi cửa sổ thu xuống tray lâu, app mở `--hidden` lúc đăng nhập, hoặc vừa mở app.

### Nguyên nhân (theo từng đường)
1. Mọi lệnh (`status`, gửi tin, nút `telegram_send`, `/new`, compact, close...) đều đi `telegram.ask` -> `Shell::ask` emit sang webview `main` rồi chờ. macOS: WKWebView của cửa sổ ẩn bị suspend (RunningBoard, `inactiveSchedulingPolicy` mặc định suspend) + App Nap, JS không chạy nên quá 15s không có trả lời -> `None` -> "unavailable". Windows trước cờ WebView2 cũng bị throttle tương tự.
2. App vừa mở: event `ccm:orrery` tới trước khi trang load (mất event) hoặc trước khi `onOrrery` gán handler (shim trả `unavailable` ngay).
3. Mọi lỗi lạ (handler thiếu, openSession lỗi, timeout) đều gộp thành một chữ "unavailable" với câu "cửa sổ đang đóng?", không nói lý do thật.
4. Nút `telegram_send` (`callback.rs::on_reply_tap`) gọi host thẳng, cũng chung số phận.

### Cách sửa
- Lệnh không cần UI chạy thẳng ở Rust: `core-desk/src/telegram/fast.rs::Tg::answer_here` xử lý `status`, `send` (không ảnh), `answer` từ link pane (`St.links`, web đẩy kèm `preset` + `busy`) + status từ StoreTap (`telegram.terminals`) + gõ PTY (`telegram.type` -> `PtyHost::input` -> control `input` của core-pty, bracketed paste, `\r` sau 200 ms). Pane `busy` / đang `waiting` / có ảnh / không thấy pane thì vẫn hỏi trang để giữ đúng hành vi.
- Lệnh cần UI: `web_gate.rs` giữ request khi trang chậm (không gửi lại, chỉ gửi lại nếu trang reload), bot đăng "⏳ Đang mở Orrery" rồi chờ thêm 60s (`telegram.askWait`). Lỗi cụ thể: `offline` (chưa có cửa sổ), `loading` (trang chưa load sau 60s), `noReply` (không trả lời 60s).
- Trang báo sẵn sàng bằng `ccm:orrery-ready` (shim `onOrrery`), request chờ tới khi sẵn sàng thay vì mất. `PageLoadEvent::Started` reset.
- macOS: `wake.rs` đặt `inactiveSchedulingPolicy = none` cho webview chính (macOS 14+), `NSProcessInfo.beginActivity` trong lúc hỏi trang.

### Còn lại
- Nút callback (`compact`, `close`, `focus`, `keys`) vẫn qua trang; nếu trang chậm hơn ~15s thì toast `answerCallbackQuery` có thể hết hạn, kết quả chỉ còn ở tin "Đang mở Orrery".
- Rust gõ thẳng không thấy prefill do trang đặt mà chưa kịp đẩy link mới (cửa sổ rất ngắn, link đẩy ngay khi `busy` đổi).
