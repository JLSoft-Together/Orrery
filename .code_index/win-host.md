# win-host: app Windows GPUI chạy trên core thật (`apps/win`, round 7-8)

`apps/win` dùng `apps/core/crates/host-core` in-process (path dep, feature `host` bật mặc định). Chỉ gọi `host_core::facade`; không sửa host-core / ffi-swift / core-vm / core-http / term-core. Khung app: `win.md`, kit: `win-kit.md`, monitor + workspace: `win-monitor.md`. Report: `.planning/native-ui/wp/WIN-SKELETON-report.md` (Round 7).

## Nguồn dữ liệu

| Việc | File |
|---|---|
| Chọn nguồn | `boot/args.rs`: `SourceKind::Core` mặc định (`default_source`, không có feature `host` thì `DevCore`); `--source=dev\|core\|fixture`, `--core=addr` (DevCore), `--fixture`; `parse_env` đọc `ORRERY_SOURCE=dev` khi chưa chọn bằng cờ |
| Env riêng | `vm/core_env.rs`: `defaults` (thuần) + `lookup(key)` (default Win đè env, không `set_var`; `host_config` truyền `lookup` vào `facade::config_from`): `CCM_DATA_DIR` = `<data_dir>/ccm-native-win-dev`, `CCM_PORT` = 4437 (cũng thay khi người dùng đặt 4317 / 4419 / 4427), `CCM_KEYRING_SERVICE` = `Orrery Win Dev` |
| Core | `vm/core_source.rs` (cfg `host`): `CoreSlot` (`core`, `hub()` / `wait_hub(max)` chờ Condvar tới khi boot xong / lỗi / tắt, giữ `ObserveGuard` Header / Rail / Inbox, `shutdown` 1 lần = `vm.stop` + `facade::shutdown`), `CoreSource: SessionSource` (`with_lookup`; thread `orrery-core-host`: `config_from` -> `prepare` -> `attach(WinUi, WinEffects)` -> `boot_with(options)` (`headless()` cho test; lỗi: Offline + backoff max 10s) -> Live -> `facade::vm(core).start(sink(tx))` (sink đọc `VmFrame.snapshot`; VM pump, không còn `monitor_attach` / `parse_frame`; DevCore WS vẫn dùng `parse_frame`) -> `toolSpans.get` 2h -> lệnh `CoreCommand` qua `VmHandle::send`) |
| Feed VM | `vm/core_feed.rs` (cfg `host`): `Feeder::convert(VmFrame, VmSnapshot)` = `parts` (đọc `snapshot().state`: terminals / agents theo `changes` id, activity n mới, limits (EXTRAS), resources + snoozes (SETTINGS), tool spans, usage buckets) -> `vm/feed.rs::events` (thuần, `Memo` hash JSON chỉ gửi span / bucket / limits đổi; frame `full` = `Event::Snapshot` + `ToolSpans`) và `host_feed` -> `SourceMsg::Host(HostFeed)`; `vm/host_view.rs::HostView` (`VmModel.host`: `stale`, `order` = `terminalOrder`, `header` needs / running / idle / ended, `heads` + `rail_items` / `rail_order` từ `rail.heads` / `rail.delta`, `inbox` (`InboxEntry` reason / pane_key), `usage` (`today_volume`), `apply` trả có đổi để khỏi notify thừa) |
| Context | `app/host_ctx.rs` (thuần): `pane_specs(layout, term_of)` (mỗi tab = 1 pane core, key `t<TabId>`, Session -> `terminalId` / preset theo provider, Local -> `shell` / agent, Tool -> `changes` / `file`), `rail_context` (tabs, panes, activeKey, labels, probeRepos), `inbox_context` (`paneOf`), `usage_query` (`30d` + ngày local), trait `HostContext` + global `HostContexts`; `app/host_ctx_core.rs` (cfg `host`) `CoreContext` -> `set_rail_context_json` / `set_inbox_context_json` / `set_usage_query_json` (lần đầu usage thì `observe(Usage)`); `app/root_host.rs`: `Root::sync_host` (sau `observe(vm)` + `observe(workspace)`) và `sync_usage_query` (mở trang Usage), `push` chỉ nhớ payload khi host đã nhận |
| Ghép | `window/core_boot.rs::core_source` (tạo slot, bridge, `PaneHosts` global, `on_app_quit` -> `slot.shutdown()`), `window/main_win.rs::pick_source` / `attach_wiring` |

## HostUi / UiEffects

`app/host_bridge.rs` (thuần, Send + Sync): `WinUi` gửi `UiCall` về main thread; `ask` chờ trả lời (`recv_timeout`) chỉ khi không ở UI thread: clipboard max 2s, confirm / pick / save_as max 300s, ở UI thread trả `None`. `emit` chỉ `ccm:select` -> mở session; `notify` -> `Notifier` của `os/` (id = tag hoặc `core-<seq>`); `open_url` chỉ `http(s)`; `user_dir` qua `dirs`. `WinEffects`: `focus_window`, `reveal_pane` -> mở session, `open_dialog` -> cửa sổ Settings.
`app/host_pump.rs`: `Root::attach_host` (cờ `focused` theo `observe_window_activation`, task nhận `UiCall`: `window.prompt`, `prompt_for_paths`, `prompt_for_new_path`, clipboard GPUI, `open_url`, `open_with_system`, `reveal_path`, `open_settings`, `quit`).

## Terminal qua TermHub

- `term/session.rs`: `RemotePty` (input / resize / close) + `TermFeed` (model + exited + wake, `data` / `end`); `TermSession::remote(feed, pty)`; `Drop` gọi `close`.
- `term/remote.rs`: `PaneOpen { Attach(owner), Shell(cwd) }`, trait `PaneHost { owner(pids), open(..), send_keys(owner, bytes), view(..) }`, global `PaneHosts`, `TerminalView::attach(pids, host)` / `hub_shell(cwd, host)`: mở ở background (`owner_of(pid)` của hub, chặn max 3s), `pending` -> "Đang gắn terminal", không có owner -> `unowned` (empty state "chạy ngoài terminal của Orrery"), shell hub lỗi -> shell `portable-pty` local.
- `term/hub.rs` (cfg `host`): `HubHost` dùng `CoreSlot::wait_hub(8s)`; `menu_items` = `TermHub::menu_choices(owner)`, `answer_menu` = `TermHub::answer_menu(owner, item)`; sink ghi `Ready` / `Resized` cols x rows + `Marks` (lệnh xong, đang chạy) vào `term/marks.rs::PaneMarks` (`TermFeed::marks()` / `TermSession::marks()`, chưa có UI hiển thị); session gắn `Attach { view: false }`, đóng tab = `detach`; shell `TermOpen::Shell`, đóng tab = `kill`.
- `features/workspace/view.rs::term_for`: tab session không có screen mẫu + có `processId` / `parentProcessId` (`Terminal::pids`) + có `PaneHosts` -> attach; tab shell local không có command + có `PaneHosts` -> hub shell; còn lại như cũ.

## Round 8

- **PaneInput qua hub**: `term/pane_input.rs::HubPaneInput` (gắn trong `main_win::run` khi có `PaneHosts`) tra pid qua `vm/pane_input.rs::PidBook` (đồng bộ từ `cx.observe(vm)`), `PaneHost::owner` (`TermHub::owner_of(pid)`) -> `PaneHost::send_keys` (`TermHub::send_keys`). Trả lời "Cần bạn": 1 ký tự ASCII chữ / số (`answer_key_allowed`), chỉ máy local; lượt 2: có menu trên màn thì `item_for_key` (số = `TermMenuItem.index`, chữ = nhãn chứa `(y)`) -> `answer_menu(owner, vị trí)`, không khớp = `Refused`, chưa thấy menu thì mới `send_keys` ký tự như cũ. Ghi chú diff: `paste_bytes` = bracketed paste (`ESC[200~` ... `ESC[201~`), bỏ ký tự điều khiển + khoảng trắng cuối, không Enter. Inbox / Changes gọi ở `background_spawn` (trạng thái `Sending`, bấm lại bị chặn).
- **Agent qua hub**: `features/workspace/view.rs::hub_agent(LocalLaunch)` -> `PaneOpen::Agent { preset, cwd, model }` -> `TermOpen::Agent` (shim, model chỉ khi khác default); đóng tab = kill; hub lỗi thì `LocalFallback` chạy `portable-pty` như cũ. Review with Codex vẫn local. `LocalLaunch.model`, `LaunchRequest::model_arg`.
- **PTY host dev**: `config_from` tự chọn `orrery-core` debug mới nhất.
- **HostUi**: `withdraw` -> `Notifier::withdraw`; `badge` / `attention` / `tray_refresh` -> `UiCall::{Badge, Flash, TrayRefresh}` -> `OsHub`; clipboard ảnh PNG (kiểm magic); `login_item` -> `os::login_item` (HKCU `Run`); `read_page_storage` -> `app/host_extras.rs::page_storage` (khoá `ccm.native.win.prefs`); `resource` -> file cạnh exe (chặn `..`). Chưa có: `capture`, `font_installed`, `window_background`.
- **OS (`os/`)**: thuần `attention.rs` (`Flash`, `TrayItem`, `tray_label` max 60, `overlay_count`), `login.rs`; Windows `os/win/{taskbar,login}.rs` (overlay badge, `FlashWindowEx`, HKCU `Run`), tray menu session đang chờ (max 8, lệnh 100+i). `OsShell` thêm `set_badge`, `flash`, `set_sessions` (mặc định no-op); `OsHub::sync_waiting` cập nhật tray + overlay (bỏ session snooze).

## Bất biến

- Trả lời / dán vào pane chỉ khi chủ nhân bấm, chỉ session local có pid và owner trong PTY host của core này; không Enter sau khi dán.
- Không bao giờ dùng port 4317 / 4419 / 4427 hay data dir của app thật; tắt app = `CoreSlot::shutdown` (serve + PTY host dừng, port trả lại, test `tests/core_host.rs`).
- Cross-check mac: `--no-default-features` (aws-lc-sys cần `windows.h`).
- Không comment trong code.
