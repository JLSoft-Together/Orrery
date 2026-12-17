# win-host-term: terminal qua TermHub, PaneInput, Agent qua hub (`apps/win`, round 7-8)

Phần terminal của `win-host.md`. Lõi hub (TermBoard, TermHub): `host-core-vm.md`.

## Terminal qua TermHub

- `term/session.rs`: `RemotePty` (input / resize / close) + `TermFeed` (model + exited + wake, `data` / `end`); `TermSession::remote(feed, pty)`; `Drop` gọi `close`.
- `term/remote.rs`: `PaneOpen { Attach(owner), Shell(cwd) }`, trait `PaneHost { owner(pids), open(..), send_keys(owner, bytes), view(..) }`, global `PaneHosts`, `TerminalView::attach(pids, host)` / `hub_shell(cwd, host)`: mở ở background (`owner_of(pid)` của hub, chặn max 3s), `pending` -> "Đang gắn terminal", không có owner -> `unowned` (empty state "chạy ngoài terminal của Orrery"), shell hub lỗi -> shell `portable-pty` local.
- `term/hub.rs` (cfg `host`): `HubHost` dùng `CoreSlot::wait_hub(8s)`; `menu_items` = `TermHub::menu_choices(owner)`, `answer_menu` = `TermHub::answer_menu(owner, item)`; sink ghi `Ready` / `Resized` cols x rows + `Marks` (lệnh xong, đang chạy) vào `term/marks.rs::PaneMarks` (`TermFeed::marks()` / `TermSession::marks()`, chưa có UI hiển thị); session gắn `Attach { view: false }`, đóng tab = `detach`; shell `TermOpen::Shell`, đóng tab = `kill`.
- `features/workspace/view.rs::term_for`: tab session không có screen mẫu + có `processId` / `parentProcessId` (`Terminal::pids`) + có `PaneHosts` -> attach; tab shell local không có command + có `PaneHosts` -> hub shell; còn lại như cũ.

## Round 8

- **PaneInput qua hub**: `term/pane_input.rs::HubPaneInput` (gắn trong `main_win::run` khi có `PaneHosts`) tra pid qua `vm/pane_input.rs::PidBook` (đồng bộ từ `cx.observe(vm)`), `PaneHost::owner` (`TermHub::owner_of(pid)`) -> `PaneHost::send_keys` (`TermHub::send_keys`). Trả lời "Cần bạn": 1 ký tự ASCII chữ / số (`answer_key_allowed`), chỉ máy local; lượt 2: có menu trên màn thì `item_for_key` (số = `TermMenuItem.index`, chữ = nhãn chứa `(y)`) -> `answer_menu(owner, vị trí)`, không khớp = `Refused`, chưa thấy menu thì mới `send_keys` ký tự như cũ. Ghi chú diff: `paste_bytes` = bracketed paste (`ESC[200~` ... `ESC[201~`), bỏ ký tự điều khiển + khoảng trắng cuối, không Enter. Inbox / Changes gọi ở `background_spawn` (trạng thái `Sending`, bấm lại bị chặn).
- **Agent qua hub**: `features/workspace/view.rs::hub_agent(LocalLaunch)` -> `PaneOpen::Agent { preset, cwd, model, permission, effort }` -> `TermOpen::Agent { preset, cwd, model, permission, effort }` (`apps/core/crates/host-core/src/term_hub.rs`, shim; model chỉ khi khác default); đóng tab = kill; hub lỗi thì `LocalFallback` chạy `portable-pty` như cũ. Review with Codex vẫn local. `LocalLaunch.model`, `LaunchRequest::model_arg`. Permission / effort từ template (`win-launch.md`) đi qua cùng đường này.
- **Trả lời menu theo sig**: `term/hub.rs::answer_menu_sig` (`PaneHost`) trả `MenuAnswerOutcome`; Inbox gọi qua `features/inbox/menu_board.rs::answer_confirmed` (`win-inbox.md`).
- **PTY host dev**: `config_from` tự chọn `orrery-core` debug mới nhất.
- **HostUi**: `withdraw` -> `Notifier::withdraw`; `badge` / `attention` / `tray_refresh` -> `UiCall::{Badge, Flash, TrayRefresh}` -> `OsHub`; clipboard ảnh PNG (kiểm magic); `login_item` -> `os::login_item` (HKCU `Run`); `read_page_storage` -> `host/extras.rs::page_storage` (khoá `ccm.native.win.prefs`); `resource` -> file cạnh exe (chặn `..`). Chưa có: `capture`, `font_installed`, `window_background`.
- **OS (`os/`)**: thuần `attention.rs` (`Flash`, `overlay_count`), `autostart.rs` (trước là `login.rs`), `deeplink.rs`, `power.rs`; Windows `os/win/{taskbar,autostart,power}.rs` (overlay badge, `FlashWindowEx`, HKCU `Run`); tray: `win-tray.md`. `OsShell` thêm `set_badge`, `flash`, `set_tray` (mặc định no-op); `OsHub::sync_waiting` cập nhật tray + overlay (bỏ session snooze).

