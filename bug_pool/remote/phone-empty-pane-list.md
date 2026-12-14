---
date: 2026-12-14
project: Orrery
category: remote
tags: [remote, phone, summary, board, publish, pairing, guard]
status: fixed
files: [apps/shell/src/remote/phone_ws.rs, apps/shell/src/remote/dashboard.rs::workspace, apps/web/src/features/remote/composables/useRemoteSummary.ts, apps/shell/src/remote/pair.rs, apps/shell/src/remote/guard_hooks.rs]
---

# Điện thoại ghép xong nhưng danh sách pane trống; ghép khó

## Triệu chứng
Quét QR phải duyệt, hay bị chặn IP; ghép xong tab pane trên điện thoại trống.

## Nguyên nhân
1. Web publish summary lỗi thì bỏ luôn, gateway giữ Board rỗng; `ws.get` trả bản cũ.
2. Hộp duyệt native + TTL mã 2 phút + strike IP LAN nhà làm ghép hỏng.

## Solution
`ws.get` luôn hỏi `remote.summary.get`; Board trống thì gateway tự lấy; web publish thử lại 5 x 1s và gửi lại khi có điện thoại mới. Bỏ hộp duyệt, TTL 600s, IP LAN nhà không strike.
