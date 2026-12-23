# Bổ sung cho máy Windows (2026-12-23)

Đọc sau `.planning/HANDOFF-2026-12-22-1745-win.md`. Đây là các việc máy mac phát hiện khi chạy app thật, có liên quan tới core dùng chung hoặc tới `apps/win`. Máy mac không sửa `apps/win`.

## Core dùng chung đã đổi

- `host-core/src/native_start.rs` (commit `fdbb0925`): khi app native khởi động, core giờ chạy disk map, episode (Telegram, điện thoại, giữ máy thức), power watch và trạng thái Run. Trước đó chỉ vỏ Tauri đã gỡ mới chạy các phần này, nên trang Disk báo "chưa có ở bản native". Cần thử lại trên Windows: trang Disk, giữ máy thức, thông báo Telegram / điện thoại.
- Facade mới `use_layout_kit`, `ws_take_requests`; `TermOpen::Ticket`.
- Chạy test với core release: đặt `CCM_SHELL_LOG=0`, nếu không stderr bị chuyển sang file log và mất phần sau của kết quả.

## Lỗi còn trên Windows

1. Pane do agent (MCP `open_session`), điện thoại, Telegram hoặc link mở / đóng không hiện trên app: `WinEffects::workspace_changed` (`apps/win/src/host/bridge.rs`) đang rỗng. Core trả `ok: true` dù không có pane nào. Core và mac đã xong ở gói N7 (commit `e8a5bcb0`). Windows nối theo mục "Windows phải nối" trong `.planning/native-ui/wp/MAC-N7-report.md`: gọi `ws_take_requests`, mở pty bằng `TermOpen::Ticket`, ghi layout bằng `ws_save_panes`.
2. Trang Devices còn dòng `devices.gaps` "Logcat chưa có ở bản native." (`apps/win/src/features/devices/render.rs:182`, `apps/win/i18n/p9`). Logcat đã có, nên bỏ dòng này.
3. Trả lời agent đang rảnh ngay trong thông báo (ngoại lệ 10) chưa chạy ở bản native: `toast.show` / `toast.hide` của core bị bỏ qua, vì phần thông báo riêng của mỗi app đã hiện. Nối thẳng sẽ ra 2 thông báo giống nhau.
4. Backup trên Windows bỏ sót `ccm.secretGuard`.
5. Công tắc trong Settings không có tác dụng, cần nối hoặc ẩn: keyHints, minimap, shellDone, agentShim, fileIcons, dust, foldMerged, devPreviewAutoOpen, contextWarn, costWarn, budget, cột "app" theo loại, âm thanh.
6. `apps/e2e-native/lib/shots.test.mjs`: 2 test đang fail, đã fail từ trước đợt mac.
7. Core cần đường huỷ cho tìm trong file.

## Cần chủ nhân quyết trước 5.0.0

- `migrate_bridges` chưa được gọi ở bản native, vì nó ghi vào `settings.json` thật của Claude.
