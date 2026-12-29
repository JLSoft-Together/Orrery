# lookup-native-win: việc -> chỗ bắt đầu (app Windows, Orca 2026-12-18)

Path tính từ gốc repo. Phần cũ của app Windows ở `lookup-native.md`.

| Việc | Bắt đầu ở |
|---|---|
| App rail, thẻ nội dung, titlebar, toast, status bar (OP3) | `apps/win/src/app/app_rail.rs`, `apps/win/src/app/shell_card.rs::shell_card`, `apps/win/src/app/titlebar.rs::caption_ink` (`win-shell.md`) |
| Workspace: header pane, tab strip, cột chat, terminal 14 px (OP5) | `apps/win/src/features/workspace/head.rs::render_head`, `apps/win/src/features/workspace/look.rs::body_opacity`, `apps/win/src/term/font.rs::line_px` (`win-workspace.md`) |
| Màu dòng diff, hàng Changes 24, graph Git Log (OP6) | `apps/win/src/ui/kit/diff_line.rs::diff_code_line`, `apps/win/src/features/changes/row.rs::file_row`, `apps/win/src/ui/kit/log_graph.rs::palette` (`win-git.md`) |
| Hàng cây Files 26, toolbar 28, heading markdown, quick open 660 (OP7) | `apps/win/src/features/files/look.rs::tree_row`, `apps/win/src/ui/kit/quick_look.rs` (`win-files.md`, `win-find.md`) |
| Số đo Settings, palette, switcher, hộp mở phiên (OP8) | `apps/win/src/features/settings/look.rs::card_of`, `apps/win/src/features/palette/render.rs`, `apps/win/src/features/launch/switcher_view.rs` (`win-settings.md`) |
| Khung trang (Inbox, Quỹ đạo, Usage, Run, Devices, Disk, History), cây rail không lặp app rail (OP9) | `apps/win/src/features/inbox/view.rs`, `apps/win/src/features/rail/head.rs` (`win-shell.md`) |
| History win: tìm prompt, timeline, chưa dùng, session đã kết thúc, CSV recap (X2) | `apps/win/src/features/history/view.rs`, `apps/win/src/vm/history_feed.rs` (`win-history.md`) |

| So hai đoạn chữ, so hai worktree rồi giữ bên nào (X5) | `apps/win/src/features/compare/worktrees.rs`, `apps/win/src/vm/wt_compare.rs` (`win-compare.md`) |
| Settings là trang trong cửa sổ chính (OP11A) | `apps/win/src/app/settings_win.rs::open_settings`, `Root::close_settings` (`win-shell.md`) |
| Cỡ dialog, hàng cài đặt, code viewer 14/19, token dọn (OP11B) | `apps/win/src/ui/kit/dialog.rs::dialog_sized`, `apps/win/src/ui/kit/form.rs::setting_row`, `apps/win/src/ui/tokens/parts.rs` (`win-kit.md`) |
| Dữ liệu bản release vs debug, thư mục pref / cache native (DATA17) | `apps/win/src/vm/core_env.rs::identity_for`, `apps/win/src/vm/prefs.rs::folder_for` (`win.md`, `host-core-identity.md`) |
| Backup + nhập prefs lần mở đầu (FIRSTRUN19) | `apps/win/src/boot/first_backup.rs::run`, `apps/win/src/boot/first_run.rs::import_prefs`, `apps/core/crates/host-core/src/prefs_boot.rs::imported` (`win.md`); seed locale / theme / tour vào `prefs-v1.json` trước UI: `first_run::seed_prefs_on_start`, `apps/win/src/vm/legacy_seed.rs::apply` |
| Mở HTML bằng trình duyệt của máy | `apps/win/src/features/files/browser_bar.rs`, `apps/win/src/os/browsers.rs` (`files-browser.md`) |
