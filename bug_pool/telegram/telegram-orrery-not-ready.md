---
date: 2026-12-14
project: Orrery
category: telegram
tags: [telegram, inbound, orrery-api, receiving, handler]
status: fixed
files: [apps/web/src/App.vue, apps/core/crates/core-desk/src/telegram/shape.rs::Shape, apps/core/crates/core-desk/src/telegram/settings.rs::set, apps/shell/src/host_telegram.rs::ASK_TIMEOUT]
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
