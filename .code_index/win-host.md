# win-host: app Windows GPUI chạy trên core thật (`apps/win`, round 7)

`apps/win` dùng `apps/core/crates/host-core` in-process (path dep, feature `host` bật mặc định). Chỉ gọi `host_core::facade`; không sửa host-core / ffi-swift / core-vm / core-http / term-core. Khung app: `win.md`, kit: `win-kit.md`, monitor + workspace: `win-monitor.md`. Report: `.planning/native-ui/wp/WIN-SKELETON-report.md` (Round 7).

## Nguồn dữ liệu

| Việc | File |
|---|---|
| Chọn nguồn | `boot/args.rs`: `SourceKind::Core` mặc định (`default_source`, không có feature `host` thì `DevCore`); `--source=dev\|core\|fixture`, `--core=addr` (DevCore), `--fixture`; `parse_env` đọc `ORRERY_SOURCE=dev` khi chưa chọn bằng cờ |
| Env riêng | `vm/core_env.rs`: `defaults` (thuần) + `apply_defaults` (gọi trong `main` trước mọi thread): `CCM_DATA_DIR` = `<data_dir>/ccm-native-win-dev`, `CCM_PORT` = 4437 (cũng thay khi người dùng đặt 4317 / 4419 / 4427), `CCM_KEYRING_SERVICE` = `Orrery Win Dev` |
| Core | `vm/core_source.rs` (cfg `host`): `CoreSlot` (`core`, `hub()` / `wait_hub(max)` chờ Condvar tới khi boot xong / lỗi / tắt, giữ `MonitorGuard`, `shutdown` 1 lần), `CoreSource: SessionSource` (thread `orrery-core-host`: `ShellConfig::from_env` -> `facade::prepare` -> `attach(WinUi, WinEffects)` -> `boot` (lỗi: Offline + backoff max 10s) -> `monitor_attach` (snapshot + frame, cùng `parse_frame` với DevCore) -> Live -> `toolSpans.get` 2h -> lệnh `CoreCommand` qua `monitor_send`, reply cũng parse) |
| Ghép | `window/core_boot.rs::core_source` (tạo slot, bridge, `PaneHosts` global, `on_app_quit` -> `slot.shutdown()`), `window/main_win.rs::pick_source` / `attach_wiring` |

## HostUi / UiEffects

`app/host_bridge.rs` (thuần, Send + Sync): `WinUi` gửi `UiCall` qua channel về main thread; `ask` (chờ trả lời, `mpsc::recv_timeout`) chỉ khi không ở UI thread: clipboard max 2s, confirm / pick / save_as max 300s, ở UI thread trả `None`. `emit`: chỉ `ccm:select` (id chuỗi) -> mở session; event khác bỏ qua. `notify` -> `Notifier` của `os/` (toast Windows / `LogNotifier`), id = tag hoặc `core-<seq>`, session lấy đuôi `link`. `open_url` chỉ `http(s)`. `user_dir` qua `dirs`. Badge / tray / clipboard ảnh / capture / login item / page storage: chưa có (trả rỗng). `WinEffects`: `focus_window` -> hiện cửa sổ, `reveal_pane` -> mở session, `open_dialog` Settings / About -> cửa sổ Settings.
`app/host_pump.rs`: `Root::attach_host` (cờ `focused` theo `observe_window_activation`, task nhận `UiCall`: `window.prompt`, `prompt_for_paths`, `prompt_for_new_path`, clipboard GPUI, `open_url`, `open_with_system`, `reveal_path`, `open_settings`, `quit`).

## Terminal qua TermHub

- `term/session.rs`: `RemotePty` (input / resize / close) + `TermFeed` (model + exited + wake, `data` / `end`); `TermSession::remote(feed, pty)`; `Drop` gọi `close`.
- `term/remote.rs`: `PaneOpen { Attach(owner), Shell(cwd) }`, trait `PaneHost { owner(pids), open(..) }`, global `PaneHosts`, `TerminalView::attach(pids, host)` / `hub_shell(cwd, host)`: mở ở background (owners chặn max 3s trong host-core), `pending` -> "Đang gắn terminal", không có owner -> `unowned` (empty state "chạy ngoài terminal của Orrery"), shell hub lỗi -> shell `portable-pty` local.
- `term/hub.rs` (cfg `host`): `HubHost` dùng `CoreSlot::wait_hub(8s)`; session gắn `Attach { view: false }`, đóng tab = `detach`; shell `TermOpen::Shell`, đóng tab = `kill`.
- `features/workspace/view.rs::term_for`: tab session không có screen mẫu + có `processId` / `parentProcessId` (`Terminal::pids`) + có `PaneHosts` -> attach; tab shell local không có command + có `PaneHosts` -> hub shell; còn lại như cũ.

## Bất biến

- Không bao giờ dùng port 4317 / 4419 / 4427 hay data dir của app thật; tắt app = `CoreSlot::shutdown` (serve + PTY host dừng, port trả lại, test `tests/core_host.rs`).
- Cross-check Windows trên mac: `--no-default-features` (aws-lc-sys của host-core cần `windows.h`, chỉ build được trên Windows thật).
- Không comment trong code.
