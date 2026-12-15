# shell-hosts: host callback, preview, episodes, lifecycle

Đường vào: `apps/shell/src/hosts.rs::call` gọi `apps/core/crates/host-core/src/hosts/mod.rs::call` trước (WP-01.6), `None` thì vỏ xử lý phần còn lại (`preview.*`, `remote.*`, `gate.*`, `layout.urlFor`, `backup.restoreLocal`, `buildClean.trash`, `mcpDesk.disk`).

## File chính

| File | Vai trò |
|---|---|
| `apps/shell/src/hosts.rs` | phần host còn ở vỏ, `ShellBridge` (cài `HostBridge`), `Keychain` cho `Vault`, `read_local` cho `TauriUi::read_page_storage` |
| `apps/core/crates/host-core/src/text/desk.rs`, `apps/core/crates/host-core/src/strings.rs` | chuỗi en / vi cho dialog native |
| `apps/core/crates/host-core/src/hosts/devices.rs`, `apps/core/crates/host-core/src/text/devices.rs` | `devices.confirm`, `devices.owner`, `devices.use`, `devfs.*`, `capture.*` |
| `apps/core/crates/host-core/src/hosts/run.rs` | `run.owner`, `run.confirm`, `run.adbUse`, `layout.confirm` |
| `apps/core/crates/host-core/src/hosts/extra.rs`, `hosts/telegram.rs`, `update.rs`, `collector.rs`, `notice.rs`, `apps/core/crates/host-core/src/text/host_extra.rs` | confirm lẻ (extensions, hooks, github, resources, deepseek), Telegram, restore, phone idle |
| `apps/core/crates/host-core/src/preview/host.rs` | callback `preview.*` (gate đường dẫn) |
| `apps/core/crates/host-core/src/preview/ipc.rs`, `preview_access.rs`, `preview_grants.rs` | grant thư mục, full access, hộp thoại xin quyền |
| `apps/core/crates/host-core/src/preview/files.rs`, `preview_watch.rs`, `preview_serve.rs`, `files_ipc.rs` | list file, watcher, server ảnh, mở / reveal file |
| `apps/core/crates/host-core/src/episodes.rs` | episode Telegram / phone từ sink của core-serve |
| `apps/core/crates/host-core/src/lifecycle.rs` (WP-01.10) | `HostCore::{boot_run, clean_desk, migrate_bridges, editor_dirty, confirm_quit, previous_unclean}`; vỏ `main.rs` before_stop dừng disk rồi `clean_desk` |
| `apps/core/crates/host-core/src/power.rs`, `attention.rs`; `apps/shell/src/badge.rs` | keep awake (`watch` đọc pin mỗi 30 s, giữ `Weak`), Dock bounce, badge |
| `apps/core/crates/host-core/src/bug_report.rs`, `capture.rs`, `shot.rs` | bug report, chụp màn |
| `apps/core/crates/host-core/src/worktree.rs`, `apps/core/crates/host-core/src/wtcopy.rs` | worktree + sao chép |
| `apps/shell/src/folder_pick.rs`, `drop_paths.rs` | chọn thư mục, kéo thả |

## Bất biến

- Mọi dialog xác nhận đi qua `HostCore::confirm` / `ask_ok` (vỏ: `hosts::confirm`) để `CCM_E2E_CONFIRM` điều khiển được; kind lạ trả `false`.
- Thiếu arm `preview.` thì Explorer / Git / search mất quyền (xem `core-desk-preview.md`).
- Path hợp lệ khi tuyệt đối, canonicalize, nằm trong 1 root đã grant (so cả component, Windows không phân biệt hoa thường).
- Không bắn đôi episode khi có main + compact: nguồn là sink của core-serve.

## Liên kết

- Core-desk: `core-desk.md`. Plan: `.planning/PLAN-v87-step6-*.md`.

## Thoát app (WP-01.10)

- `HostCore::confirm_quit(done)`: thread `quit-confirm`, cờ `life.confirming` chặn hỏi 2 lần, `quitting` thì bỏ qua; vỏ `tray::quit` truyền `done` = `exit_now`. Không chạy trên UI thread nên gọi từ menu mac / tray không treo (test `a_quit_asked_from_the_ui_thread_runs_off_it_and_does_not_block`).
- Thứ tự: file chưa lưu (`desk:editor-state`, page nhãn đã đóng thì `desk:editor-forget`; autoSave thì lưu luôn; `CCM_E2E_CONFIRM` ok = Lưu, khác = Huỷ, không ghi log confirm) -> census pane (3 s) + run đang chạy -> `ask_ok`.
- Lưu: có `PageWorkspace` (Tauri) thì `save_editors(labels)` mọi trang có editor dirty; không có thì `WorkspaceHost::save_all_editors`. `PageKeep::alive(label)` (vỏ: `get_webview`) loại trang đã đóng.
- `restore.previous` trả `HostCore::previous_unclean` (đặt ở `boot_run`), chưa có thì đọc `RUN_STATE_FILE`.
