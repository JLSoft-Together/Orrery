# activity

Panel "Hoạt động" (Activity): timeline gộp sự kiện của mọi session (xong lượt, chờ bạn, lỗi, sửa N file, bắt đầu chạy).

- Đường vào: `@features/activity` (`useActivityFeedStore`, `ActivityButton`). `ActivityDialog` nạp lazy trong App.vue, mở bằng `useActivityFeedStore().show()`.
- Dữ liệu: ring buffer max 500 dòng trong `stores/feed.ts`, nạp từ `app/stores/connection.ts` (đổi status terminal, `activity` tool/agent/turn/launch failed, `tool.span` edit đã đóng). Không polling, không thêm event Rust.
- Logic thuần: `lib/feed.ts` (phân loại, gộp edit trong 60 giây, lọc, gộp theo phút, pinText).
- Bấm dòng: `useRevealInWorkspace().show` rồi `ui.focusTerminal`, và cuộn chat tới lượt mới nhất (`requestChatLive`). Ghim: `checklist(cwd, cwd, { op: 'add' })` của desktop, ẩn khi không có bridge.
- Hiển thị: tối đa 80 dòng, nút "Hiện thêm" +80.
- i18n: `i18n/activity.ts`, import tĩnh trong `src/i18n/{en,vi}.ts`.
