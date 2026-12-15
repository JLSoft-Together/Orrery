# win-host: app Windows GPUI chạy trên core thật (`apps/win`, round 7-8)

`apps/win` dùng `apps/core/crates/host-core` in-process (path dep, feature `host` bật mặc định). Chỉ gọi `host_core::facade`; không sửa host-core / ffi-swift / core-vm / core-http / term-core. Khung app: `win.md`, kit: `win-kit.md`, monitor + workspace: `win-monitor.md`. Report: `.planning/native-ui/wp/WIN-SKELETON-report.md` (Round 7).

## Nguồn dữ liệu

| Việc | File |
|---|---|
| Chọn nguồn | `boot/args.rs`: `SourceKind::Core` mặc định (`default_source`, không có feature `host` thì `DevCore`); `--source=dev\|core\|fixture`, `--core=addr` (DevCore), `--fixture`; `parse_env` đọc `ORRERY_SOURCE=dev` khi chưa chọn bằng cờ |
| Env riêng | `vm/core_env.rs`: `defaults` (thuần) + `lookup(key)` (default Win đè env, không `set_var`; `host_config` truyền `lookup` vào `facade::config_from`): `CCM_DATA_DIR` = `<data_dir>/ccm-native-win-dev`, `CCM_PORT` = 4437 (cũng thay khi người dùng đặt 4317 / 4419 / 4427), `CCM_KEYRING_SERVICE` = `Orrery Win Dev` |
| Core | `vm/core_source.rs` (cfg `host`): `CoreSlot` (`core`, `hub()` / `wait_hub(max)` chờ Condvar tới khi boot xong / lỗi / tắt, giữ `MonitorGuard`, `shutdown` 1 lần), `CoreSource: SessionSource` (thread `orrery-core-host`: `facade::config_from(version, [], core_env::lookup)` -> `facade::prepare` -> `attach(WinUi, WinEffects)` -> `boot_with(options)` (`CoreSource::headless()` = `BootOptions::headless()` cho test) (lỗi: Offline + backoff max 10s) -> `monitor_attach` (snapshot + frame, cùng `parse_frame` với DevCore) -> Live -> `toolSpans.get` 2h -> lệnh `CoreCommand` qua `monitor_send`, reply cũng parse) |
| Ghép | `window/core_boot.rs::core_source` (tạo slot, bridge, `PaneHosts` global, `on_app_quit` -> `slot.shutdown()`), `window/main_win.rs::pick_source` / `attach_wiring` |

## HostUi / UiEffects

`app/host_bridge.rs` (thuần, Send + Sync): `WinUi` gửi `UiCall` qua channel về main thread; `ask` (chờ trả lời, `mpsc::recv_timeout`) chỉ khi không ở UI thread: clipboard max 2s, confirm / pick / save_as max 300s, ở UI thread trả `None`. `emit`: chỉ `ccm:select` (id chuỗi) -> mở session; event khác bỏ qua. `notify` -> `Notifier` của `os/` (toast Windows / `LogNotifier`), id = tag hoặc `core-<seq>`, session lấy đuôi `link`. `open_url` chỉ `http(s)`. `user_dir` qua `dirs`. Badge / tray / clipboard ảnh / capture / login item / page storage: chưa có (trả rỗng). `WinEffects`: `focus_window` -> hiện cửa sổ, `reveal_pane` -> mở session, `open_dialog` Settings / About -> cửa sổ Settings.
`app/host_pump.rs`: `Root::attach_host` (cờ `focused` theo `observe_window_activation`, task nhận `UiCall`: `window.prompt`, `prompt_for_paths`, `prompt_for_new_path`, clipboard GPUI, `open_url`, `open_with_system`, `reveal_path`, `open_settings`, `quit`).

## Terminal qua TermHub

- `term/session.rs`: `RemotePty` (input / resize / close) + `TermFeed` (model + exited + wake, `data` / `end`); `TermSession::remote(feed, pty)`; `Drop` gọi `close`.
- `term/remote.rs`: `PaneOpen { Attach(owner), Shell(cwd) }`, trait `PaneHost { owner(pids), open(..), send_keys(owner, bytes), view(..) }`, global `PaneHosts`, `TerminalView::attach(pids, host)` / `hub_shell(cwd, host)`: mở ở background (`owner_of(pid)` của hub, chặn max 3s), `pending` -> "Đang gắn terminal", không có owner -> `unowned` (empty state "chạy ngoài terminal của Orrery"), shell hub lỗi -> shell `portable-pty` local.
- `term/hub.rs` (cfg `host`): `HubHost` dùng `CoreSlot::wait_hub(8s)`; session gắn `Attach { view: false }`, đóng tab = `detach`; shell `TermOpen::Shell`, đóng tab = `kill`.
- `features/workspace/view.rs::term_for`: tab session không có screen mẫu + có `processId` / `parentProcessId` (`Terminal::pids`) + có `PaneHosts` -> attach; tab shell local không có command + có `PaneHosts` -> hub shell; còn lại như cũ.

## Round 8

- **PaneInput qua hub**: `term/pane_input.rs::HubPaneInput` (gắn trong `main_win::run` khi có `PaneHosts`) tra pid qua `vm/pane_input.rs::PidBook` (đồng bộ từ `cx.observe(vm)`), `PaneHost::owner` (`TermHub::owner_of(pid)`) -> `PaneHost::send_keys` (`TermHub::send_keys`). Trả lời "Cần bạn": 1 ký tự ASCII chữ / số (`answer_key_allowed`), chỉ máy local. Ghi chú diff: `paste_bytes` = bracketed paste (`ESC[200~` ... `ESC[201~`), bỏ ký tự điều khiển + khoảng trắng cuối, không Enter. Inbox / Changes gọi ở `background_spawn` (trạng thái `Sending`, bấm lại bị chặn).
- **Agent qua hub**: `features/workspace/view.rs::hub_agent(LocalLaunch)` -> `PaneOpen::Agent { preset, cwd, model }` -> `TermOpen::Agent` (shim, model chỉ khi khác default); đóng tab = kill; hub lỗi thì `LocalFallback` chạy `portable-pty` như cũ. Review with Codex vẫn local. `LocalLaunch.model`, `LaunchRequest::model_arg`.
- **PTY host dev**: `facade::config_from` tự chọn `orrery-core` debug mới nhất của repo (win không còn `dev_core_bin`). Bản release 11/11 chưa có multi-viewer nên attach view không nhận input.
- **HostUi**: `withdraw` -> `Notifier::withdraw(tag, "core")` (Windows: `ToastNotificationHistory::RemoveGroupedTagWithId`); `badge` / `attention` / `tray_refresh` -> `UiCall::{Badge, Flash, TrayRefresh}` -> `OsHub::{badge, flash, refresh}`; clipboard ảnh PNG qua clipboard GPUI (`UiCall::ClipboardImage`, `SetClipboardImage`, kiểm magic PNG); `login_item` -> `os::login_item` (Windows HKCU `Run`, tên `Orrery` / `Orrery Win Dev`; mac / dev trả `None`); `read_page_storage` -> `app/host_extras.rs::page_storage` (prefs win thành 1 khoá `ccm.native.win.prefs`); `resource` -> file cạnh exe (chặn `..`, đường tuyệt đối). Chưa có: `capture`, `font_installed`, `window_background`.
- **OS (`os/`)**: thuần `attention.rs` (`Flash` -> cờ `FlashWindowEx`, `TrayItem`, `tray_label` 1 dòng, `&&`, max 60, `overlay_count`), `login.rs` (`run_command` có ngoặc kép, `is_enabled`); Windows `os/win/taskbar.rs` (`ITaskbarList3::SetOverlayIcon` + `FlashWindowEx`), `os/win/login.rs`, tray menu có session đang chờ (max 8, lệnh 100+i -> `OsEvent::OpenSession`). `OsShell` thêm `set_badge`, `flash`, `set_sessions` (mặc định no-op). `OsHub::sync_waiting` cập nhật tray + overlay theo số chờ (bỏ session local đang snooze trong menu).

## Bất biến

- Trả lời / dán vào pane chỉ khi chủ nhân bấm, chỉ session local có pid và owner trong PTY host của core này; không Enter sau khi dán.
- Không bao giờ dùng port 4317 / 4419 / 4427 hay data dir của app thật; tắt app = `CoreSlot::shutdown` (serve + PTY host dừng, port trả lại, test `tests/core_host.rs`).
- Cross-check Windows trên mac: `--no-default-features` (aws-lc-sys của host-core cần `windows.h`, chỉ build được trên Windows thật).
- Không comment trong code.
