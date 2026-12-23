# MAC-C2: e2e phủ trả lời thông báo, Telegram, open_session

Luật: `.planning/native-ui/mac-kit/rules.md`; gói này ĐƯỢC build app QA và chạy e2e (lệnh ở `HANDOFF-2026-12-23-1730-mac.md` mục 7), chỉ trong sandbox e2e. Báo cáo `MAC-C2-report.md`. Model: sonnet.

Đang bỏ qua trên mac: `toast-reply`, `toast-reply-closed`, `toast-reply-nolog`, `telegram-paired-submit`, `telegram-send-button`, `remote-host-real`. Lý do: `.planning/wp/MAC-B1-report.md`.

1. `seed workspace {waiting, panes, menu}` trên mac: dựng pane agent GIẢ bằng một chương trình nhỏ trong fixture (đọc stdin, in lại), và đưa trạng thái qua đường thật (hook / file session trong sandbox), không sửa thẳng model. Không gọi Claude thật, không tốn token. Chỗ bắt đầu: `ffi-swift/src/e2e_ops.rs`, `AppShell/E2E/E2ESeed.swift`, `e2e-native/fixtures/bridge.mjs`.
2. Cầu mac có lệnh trả lời thông báo đi qua đúng handler của `UNNotificationResponse` (`FeatureNotify`), không gửi thông báo thật ra hệ thống.
3. Bật các kịch bản trên cho mac. Kịch bản sai với app thì sửa kịch bản và ghi lý do; app sai thì sửa app kèm test. Không nới điều kiện để qua.
4. `mcp-open-pane`: thêm `submit: true` (chữ được gửi đúng một lần), mặc định không gửi, dedupe session đang sống.
5. `remote-host-real`: cần client Noise. Có sẵn `core-remote-proto` / `scripts/qa-remote.mjs`; làm được trong khoảng 300 dòng thì làm, không thì ghi rõ thiếu gì.

Mọi đường mới nằm sau cờ `ORRERY_E2E`, bản phát hành không có. Sửa file dùng chung với Windows thì hành vi Windows giữ nguyên. Chạy e2e đủ bộ 2 lượt liền, 0 lỗi.
