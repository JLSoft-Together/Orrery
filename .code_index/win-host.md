# win-host: app Windows GPUI chạy trên core thật (`apps/win`, round 7-8)

`apps/win` dùng `apps/core/crates/host-core` in-process (path dep, feature `host` bật mặc định). Chỉ gọi `host_core::facade`; không sửa host-core / ffi-swift / core-vm / core-http / term-core. Khung app: `win.md`, kit: `win-kit.md`, monitor + workspace: `win-monitor.md`, terminal qua TermHub: `win-host-term.md`. Report: `.planning/native-ui/wp/WIN-SKELETON-report.md` (Round 7).

## Nguồn dữ liệu

| Việc | File |
|---|---|
| Chọn nguồn | `boot/args.rs`: `SourceKind::Core` mặc định (`default_source`, không có feature `host` thì `DevCore`); `--source=dev\|core\|fixture`, `--core=addr` (DevCore), `--fixture`; `parse_env` đọc `ORRERY_SOURCE=dev` khi chưa chọn bằng cờ |
| Env riêng | `vm/core_env.rs` (một nguồn cho thư mục, cổng, keyring; `Identity::Dev` cho debug / test / e2e, `Real` chỉ khi `boot::run` gọi `claim` ở bản release: `%LOCALAPPDATA%\ccm`, 4317, `Orrery`, đường thật trong `real_data_dir(get)`): `defaults` (thuần) + `lookup(key)` (default Win đè env, không `set_var`; `host_config` truyền `lookup` vào `facade::config_from`): `CCM_DATA_DIR` = `<data_dir>/ccm-native-win-dev`, `CCM_PORT` = 4437 (cũng thay khi người dùng đặt 4317 / 4419 / 4427), `CCM_KEYRING_SERVICE` = `Orrery Win Dev` |
| Core | `vm/core_source.rs` (cfg `host`): `CoreSlot` (`core`, `hub()` / `wait_hub(max)` chờ Condvar tới khi boot xong / lỗi / tắt, giữ `ObserveGuard` Header / Rail / Inbox, `shutdown` 1 lần = `vm.stop` + `facade::shutdown`), `CoreSource: SessionSource` (`with_lookup`; thread `orrery-core-host`: `config_from` -> `prepare` -> `attach(WinUi, WinEffects)` -> `boot_with(options)` (`headless()` cho test; lỗi: Offline + backoff max 10s) -> Live -> `facade::vm(core).start(sink(tx))` (sink đọc `VmFrame.snapshot`; VM pump, không còn `monitor_attach` / `parse_frame`; DevCore WS vẫn dùng `parse_frame`) -> `toolSpans.get` 2h -> lệnh `CoreCommand` qua `VmHandle::send`) |
| Feed VM | `vm/core_feed.rs` (cfg `host`): `Feeder::convert(VmFrame, VmSnapshot)` = `parts` (đọc `snapshot().state`: terminals / agents theo `changes` id, activity n mới, limits (EXTRAS), resources + snoozes (SETTINGS), tool spans, usage buckets) -> `vm/feed.rs::events` (thuần, `Memo` hash JSON chỉ gửi span / bucket / limits đổi; frame `full` = `Event::Snapshot` + `ToolSpans`) và `host_feed` -> `SourceMsg::Host(HostFeed)`; `vm/host_view.rs::HostView` (`VmModel.host`: `stale`, `order` = `terminalOrder`, `header` needs / running / idle / ended, `heads` + `rail_items` / `rail_order` từ `rail.heads` / `rail.delta`, `inbox` (`InboxEntry` reason / pane_key), `usage` (`today_volume`), `apply` trả có đổi để khỏi notify thừa) |
| Context | `app/host_ctx.rs` (thuần): `pane_specs(layout, term_of)` (mỗi tab = 1 pane core, key `t<TabId>`, Session -> `terminalId` / preset theo provider, Local -> `shell` / agent, Tool -> `changes` / `file`), `rail_context` (tabs, panes, activeKey, labels, probeRepos), `inbox_context` (`paneOf`), `usage_query` (`30d` + ngày local), trait `HostContext` + global `HostContexts`; `app/host_ctx_core.rs` (cfg `host`) `CoreContext` -> `set_rail_context_json` / `set_inbox_context_json` / `set_usage_query_json` (lần đầu usage thì `observe(Usage)`); `app/root_host.rs`: `Root::sync_host` (sau `observe(vm)` + `observe(workspace)`) và `sync_usage_query` (mở trang Usage), `push` chỉ nhớ payload khi host đã nhận |
| Ghép | `window/core_boot.rs::core_source` (tạo slot, bridge, `PaneHosts` global, `on_app_quit` -> `slot.shutdown()`), `window/main_win.rs::pick_source` / `attach_wiring` |

## HostUi / UiEffects

`host/bridge.rs`: `WinUi` gửi `UiCall` về main thread; `ask` chờ trả lời (`recv_timeout`) chỉ khi không ở UI thread: clipboard max 2s, confirm / pick / save_as max 300s. `emit` chỉ `ccm:select` -> mở session; `notify` -> `Notifier` của `os/`; `open_url` chỉ `http(s)`. `WinEffects`: `focus_window`, `reveal_pane` -> mở session, `open_dialog` -> cửa sổ Settings.
`host/filters.rs`: `picked` lọc đuôi theo `Pick.filters`, `saved` thêm đuôi; Test: `tests/host_ui.rs`.
`app/host_pump.rs`: `Root::attach_host` (cờ `focused` theo `observe_window_activation`, task nhận `UiCall`: `window.prompt`, `prompt_for_paths`, `prompt_for_new_path`, clipboard GPUI, `open_url`, `open_with_system`, `reveal_path`, `open_settings`, `quit`).

## Bất biến

- Trả lời / dán vào pane chỉ khi chủ nhân bấm, chỉ session local có pid và owner trong PTY host của core này; không Enter sau khi dán.
- Debug, test, e2e không bao giờ dùng port 4317 / 4419 / 4427 hay data dir của app thật (chỉ bản release qua `claim(Real)`); tắt app = `CoreSlot::shutdown` (serve + PTY host dừng, port trả lại, test `tests/core_host.rs`).
- Cross-check mac: `--no-default-features` (aws-lc-sys cần `windows.h`).
- Không comment trong code.
