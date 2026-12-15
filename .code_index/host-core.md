# host-core + layer-rules (native UI, P1)

Phần không-Tauri của `apps/shell` (SPEC-01).

## Đường vào

- `apps/core/crates/host-core/src/lib.rs`: re-export trait + type chính.
- `apps/core/crates/layer-rules/tests/edges.rs`: test quy tắc tầng (SPEC-00 mục 3.1, 3.2).

## File chính

| File | Nội dung |
|---|---|
| `apps/core/crates/host-core/src/ui.rs` | `HostUi` (27 hàm vỏ phải cài), `Target`, `Confirm`, `Pick`, `SaveAs`, `Notice`, `NoticeReply`, `Capture`, `UserDir`, `Attention`, `NullUi` |
| `apps/core/crates/host-core/src/effects.rs` | `UiEffects` (hiệu ứng UI thuần cho `WorkspaceService`), `NativeDialog` |
| `apps/core/crates/host-core/src/workspace/mod.rs` | `WorkspaceHost`, `WorkspaceAction` (38 biến thể, `ALL`, `as_str`, `parse`), `Caller`, `Asked`, `NullWorkspace` |
| `apps/core/crates/host-core/src/testing.rs` | `FakeUi`, `FakeEffects`, `FakeWorkspace` (bảng action -> `Value`, mặc định `Offline`), `WorkspaceCall`, `lock` |
| `apps/core/crates/host-core/src/facade.rs` | lối vào duy nhất của `ffi-swift`, rỗng ở P1 |
| `apps/core/crates/host-core/tests/actions.rs` | `ALL` khớp `handleOrrery('..')` của web; action MCP, telegram (`hosts/telegram.rs::orrery_action`), remote đã phân loại |
| `apps/core/crates/host-core/tests/traits.rs` | object-safe `Arc<dyn HostUi>`, `Arc<dyn UiEffects>`, `Arc<dyn WorkspaceHost>`; hành vi fake |
| `apps/core/crates/layer-rules/tests/support/rules.rs` | bảng cạnh chuẩn `RULES`, token cấm, danh sách façade `FACADE` |
| `apps/core/crates/layer-rules/tests/support/check.rs` | đọc `Cargo.toml` / `Cargo.lock` bằng `toml`, quét mọi file .rs trong src của từng crate |

## Module dời từ shell (WP-01.1)

| Đường `host_core::` | File | Tên cũ ở vỏ |
|---|---|---|
| `appearance`, `capture`, `config`, `log`, `mem_log`, `stdio`, `mac_env`, `resources`, `strings`, `webstorage`, `worktree` (+ `worktree/tests.rs`), `wtcopy`, `tray_state` | `apps/core/crates/host-core/src/<tên>.rs` | cùng tên |
| `text::{desk, host_extra, preview, disk, disk_move}` | `apps/core/crates/host-core/src/text/` | `desk_text`, `host_extra_text`, `preview_text`, `disk_text`, `disk_move_text` |
| `agent_env::{shell_init, shim, presets}` | `apps/core/crates/host-core/src/agent_env/` (gồm `shim/tests.rs`) | cùng tên |
| `pty::{branch, host}`, `serve`, `episodes`, `mcp` | `apps/core/crates/host-core/src/` (WP-01.4, 01.5) | dùng `host_core::x` ở gốc vỏ |
| `tray_state::theme` | `apps/core/crates/host-core/src/tray_state/theme.rs` | `tray_theme` |

- Vỏ giữ tên cũ bằng `use host_core::...` ở gốc `apps/shell/src/main.rs` (alias `tray_theme`...); WP-01.11 xoá.
- Ở lại vỏ: `config.rs`, `capture.rs` (`arboard`), `webstorage.rs` (`legacy`, WebviewWindow), `folder_pick.rs`.
- Chưa dời: `vault.rs`, `secret_store.rs`, `legacy.rs` (cần `remote::keys`, dời cùng / sau WP-01.7). `Vault` cài `host_core::Keychain` ở `apps/shell/src/hosts.rs`.
- `mem_log::spawn(memory)` nhận hàm đọc RAM (vỏ đưa `disk_ram::memory`, dời ở WP-01.9).
- `config::repo_root()` = `CARGO_MANIFEST_DIR/../../../..`; `config::test_temp_dir()` (test) ở macOS là thư mục `test-tmp` trong target của workspace `apps/core`.
- `resources::PINNED_KIT` đọc `apps/layout-daemon/kit.json` qua `include_str!("../../../../layout-daemon/kit.json")`.
- `pty::branch`: gắn watcher xong đọc lại `HEAD` 1 lần; test chờ `watcher` trong map (deadline 30 s) rồi mới checkout.
- `agent_env`: `PS_SHIM_FIRST` (`function global:claude` / `codex` -> `<shim>\*.cmd`, thắng `claude.ps1`, alias); `opts.shim` nạp shim sau khi agent thoát (tránh cờ 2 lần); `apply_loopback_no_proxy` thêm `127.0.0.1,localhost` vào `NO_PROXY`; test `run_auth`: `printf` cần dấu cách sau format.

## HostCore (WP-01.2 đến 01.5, 01.12)

- `core.rs`: `prepare(HostConfig)` (`Arc::new_cyclic`: dựng luôn `pty: PtyHost` với `Weak` về core, origins `pty::app_origins` = app + `orrery-remote://gateway` + `orrery-native://app`); `attach(ui, ShellKind)` 1 lần (trước đó `NullUi` / `NullWorkspace`); `shutdown` idempotent: `before_stop`, `at_stop`, rồi `pty.stop()`, `stop_serve()`.
- `serve.rs`: `Serve::start(cfg, emit, picker)`; `HostCore::{start_serve, stop_serve, serve_tap (bản lọc), post_to_serve, episode_sink}`. `episodes.rs`: `EpisodeQueue` (field core, thay `static`), `start(core, EpisodeHooks)` 1 lần; hook vỏ: busy/toast, remote, disk.
- `monitor.rs`: `HostCore::monitor()` -> `Monitor` (attach + send đủ `ClientMessage`) từ `core_http::TrustedTap`; `RunningServer::take_trusted_tap` trao đúng 1 lần, chỉ `core-http` dựng được (test quét nguồn thay doc test `compile_fail` vì luật không comment). Remote chỉ cầm `StoreTap` lọc `TAP_ALLOWED`.
- `mcp.rs`: `McpSlot` (field, retry 5 s), `start_mcp`, `mcp_link`, `WorkspaceBridge` (`Weak`; offline -> `unavailable`, action lạ -> `failed`).
- `workspace/page.rs`: `PageWorkspace` (ask `ccm:orrery` tới `Target::Main` qua `WebGate` + `AskTable`, `focus_terminal` = `ccm:focus`, `save_editors(labels)`, `ask_page` park cho Telegram); `PageKeep` do vỏ cài (`apps/shell/src/page_workspace.rs`, App Nap). `workspace/gate.rs` = `WebGate` cũ.
- `ask.rs`: `AskTable`, `Replies`; `sync::lock` bỏ qua poison.
- Vỏ: `Shell { core, webview_dir, init_script, page, page_app, prefs }` `Deref` sang `HostCore` (`shell.pty`, `shell.serve` đi qua Deref); `tauri_ui.rs::TauriUi` cài `HostUi`.
- `desk_wire.rs`: `boot`, `wire(core, desk, HostCall, EmitHook)` (`Weak`); `HostCore::emit` (hook remote chỉ `prompts::CHANGED` / `ccm:run-event`, rồi `Target::Pages`), `call_desk`, `call_inside*`. `attach` chạy trước `desk::wire`.

## Hosts (WP-01.6)

- `hosts/mod.rs`: `call(core, caller_label, method, p)`; `None` = vỏ xử lý (`backup.restoreLocal`, `buildClean.trash`, `mcpDesk.disk`, `remote.*`, `run.origin`, `layout.urlFor`, `gate.*`, `preview.*` ở `apps/shell/src/hosts.rs`). `HostBridge` (vỏ cài `ShellBridge`: scope phone, `ask_device`, `Keychain`, picker, `load_sample`, `refresh_toast_health` Windows). `HostsState` field core thay static.
- `hosts/confirm.rs`: `HostCore::confirm` = scope (chỉ 2 nút) -> `CCM_E2E_CONFIRM` -> `show_main` khi ẩn -> `ui.confirm`; `ask_ok`, `relaunch`.
- `hosts/{run,devices,extra,telegram}.rs`, `update.rs`, `notice.rs`, `collector.rs`, `text/devices.rs`. Telegram: có `use_page` thì ask park qua `PageWorkspace`, không thì `WorkspaceHost::ask(Caller::Telegram)`; run log nghe ở `HostCore::emit(RUN_EVENT)` sau lần gọi host đầu.

## WP-01.10

- `lifecycle`, `power`, `toast`, `attention`, `menu_toast`, `tray_waiting`, `links` (field core, không static). Toast/menu toast qua `HostUi::notify` / `withdraw`. Chi tiết `shell-hosts.md`.

## Bất biến

- `host-core` không phụ thuộc `tauri*`, `gpui*`, `uniffi*`, `wry`, `objc2-app-kit`, `webview2-com` (`layer-rules` bắt cạnh lẫn token).
- Crate / dep nội bộ mới: sửa SPEC-00 mục 1.1, 3.1 và `RULES` cùng lúc (`manifests_follow_edge_table`).
- `core-*` cũ giữ đúng cạnh nội bộ hôm nay (chép trong `RULES`); `core-pty` được thêm `term-proto`.
- Thêm action workspace: sửa `WorkspaceAction` + page `handleOrrery` cùng lúc; test `all_matches_page_handlers` so 2 chiều.
- Chuỗi action mới trong `remote/` hoặc telegram phải nằm trong `WorkspaceAction::ALL` hoặc bảng `DIRECT` của `tests/actions.rs`.
- `pub fn` trong `facade` phải có trong `FACADE` (SPEC-00 mục 5.3).
- `core_vm::` trong `host-core` chỉ ở thư mục workspace/service và `monitor.rs` (pump WP-02.7).
- `tokio`, `serde_json` cùng major giữa Cargo.lock của apps/core, apps/shell, apps/win (khi có).
- `scripts/qa-fast.mjs` thêm `-p layer-rules` khi đổi `Cargo.toml` / `Cargo.lock` hoặc `.rs` trong `apps/core/crates/*/src`.

## Liên kết

- Spec: `.planning/native-ui/SPEC-01-host-core.md` mục 4, 5, WP-01.0; `.planning/native-ui/SPEC-00-architecture.md` mục 1, 3, 5.3.
- Vỏ hiện tại: `shell.md`, `shell-hosts.md`, `shell-remote.md`.
