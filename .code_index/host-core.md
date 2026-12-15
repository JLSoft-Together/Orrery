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
| `apps/core/crates/host-core/tests/actions.rs` | `ALL` khớp `handleOrrery('..')` của `apps/web/src`; action MCP (`pane_host.rs::tool_action`), telegram (`host_telegram.rs::orrery_action`), remote đều đã phân loại; inventory 27 chuỗi không qua `WorkspaceHost` |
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

- Vỏ giữ tên cũ bằng `use host_core::...` ở gốc `apps/shell/src/main.rs` (alias `desk_text`, `tray_theme`...); WP-01.11 xoá các alias này. `host_extra.rs` dùng `use host_core::text::host_extra as text`.
- Ở lại vỏ: `config.rs` (`APP_VERSION`, `test_temp_dir`), `capture.rs` (`arboard` kéo `objc2-app-kit`), `webstorage.rs` (`with_import` cần `legacy`, `loaded` cần WebviewWindow), `folder_pick.rs` (picker đưa vào `start_serve`).
- Chưa dời: `vault.rs`, `secret_store.rs`, `legacy.rs`. `secret_store` dùng `remote::keys::{KeyStore, OsKeyring, Read}` (dời ở WP-01.7); `legacy` dùng `vault::{LegacyKey, LegacySource, mac_key}`. Dời cả 3 cùng hoặc sau WP-01.7.
- `mem_log::spawn(memory)` nhận hàm đọc RAM (vỏ đưa `disk_ram::memory`, dời ở WP-01.9).
- `config::repo_root()` = `CARGO_MANIFEST_DIR/../../../..`; `config::test_temp_dir()` (test) ở macOS là thư mục `test-tmp` trong target của workspace `apps/core`.
- `resources::PINNED_KIT` đọc `apps/layout-daemon/kit.json` qua `include_str!("../../../../layout-daemon/kit.json")`.
- `pty::branch`: sau khi gắn watcher thì đọc lại `HEAD` một lần (checkout xảy ra giữa lần đọc đầu và lúc watcher chạy không bị mất). Test chờ `watcher` có trong map (deadline 30 s) rồi mới checkout, `recv_timeout` 30 s.
- `agent_env` MCP: `PS_SHIM_FIRST` định nghĩa `function global:claude` / `codex` -> `<shim>\*.cmd` (thắng `claude.ps1` npm, alias profile). Pane agent có `opts.shim`: shim chỉ nạp sau khi agent thoát (lần chạy đầu giữ PATH, tránh thêm cờ 2 lần). `apply_loopback_no_proxy`: có proxy thì thêm `127.0.0.1,localhost` vào `NO_PROXY`.
- `agent_env/shim/tests.rs` `run_auth`: script giả in `AUTH=` phải có dấu cách giữa format `printf` và đối số đầu, thiếu thì `ANTHROPIC_API_KEY` dính vào format và cột lệch.

## HostCore (WP-01.2 đến 01.5, 01.12)

- `core.rs`: `prepare(HostConfig)` (`Arc::new_cyclic`: dựng luôn `pty: PtyHost` với `Weak` về core, origins `pty::app_origins` = app + `orrery-remote://gateway` + `orrery-native://app`); `attach(ui, ShellKind)` 1 lần (trước đó `NullUi` / `NullWorkspace`); `shutdown` idempotent: `before_stop`, `at_stop`, rồi `pty.stop()`, `stop_serve()`.
- `serve.rs`: `Serve::start(cfg, emit, picker)`; `HostCore::{start_serve, stop_serve, serve_tap (bản lọc), post_to_serve, episode_sink}`. `episodes.rs`: `EpisodeQueue` (field core, thay `static`), `start(core, EpisodeHooks)` 1 lần; hook vỏ: busy/toast, remote, disk.
- `monitor.rs`: `HostCore::monitor()` -> `Monitor` (attach + send đủ `ClientMessage`) từ `core_http::TrustedTap`; `RunningServer::take_trusted_tap` trao đúng 1 lần, chỉ `core-http` dựng được (test quét nguồn thay doc test `compile_fail` vì luật không comment). Remote chỉ cầm `StoreTap` lọc `TAP_ALLOWED`.
- `mcp.rs`: `McpSlot` (field, retry 5 s), `start_mcp`, `mcp_link`, `WorkspaceBridge` (`Weak`; offline -> `unavailable`, action lạ -> `failed`).
- `workspace/page.rs`: `PageWorkspace` (ask `ccm:orrery` tới `Target::Main` qua `WebGate` + `AskTable`, `focus_terminal` = `ccm:focus`, `save_editors(labels)`, `ask_page` park cho Telegram); `PageKeep` do vỏ cài (`apps/shell/src/page_workspace.rs`, App Nap). `workspace/gate.rs` = `WebGate` cũ.
- `ask.rs`: `AskTable`, `Replies`; `sync::lock` bỏ qua poison.
- Vỏ: `Shell { core, webview_dir, init_script, page, page_app, prefs }` `Deref` sang `HostCore` (`shell.pty`, `shell.serve` đi qua Deref); `tauri_ui.rs::TauriUi` cài `HostUi`.
- `desk_wire.rs`: `boot`, `wire(core, desk, HostCall, EmitHook)` (`Weak`); `HostCore::emit` (hook remote chỉ `prompts::CHANGED` / `ccm:run-event`, rồi `Target::Pages`), `call_desk`, `call_inside*`. `attach` chạy trước `desk::wire`.

## Bất biến

- `host-core` không phụ thuộc `tauri*`, `gpui*`, `uniffi*`, `wry`, `objc2-app-kit`, `webview2-com`; `layer-rules` bắt cả cạnh `Cargo.toml` lẫn token trong source.
- Thêm crate mới dưới `apps/core/crates/` hoặc dep nội bộ mới: sửa SPEC-00 mục 1.1, 3.1 và `RULES` cùng PR, nếu không `manifests_follow_edge_table` báo "crate lạ" / "cạnh lạ".
- `core-*` cũ giữ đúng cạnh nội bộ hôm nay (chép trong `RULES`); `core-pty` được thêm `term-proto`.
- Thêm action workspace: sửa `WorkspaceAction` + page `handleOrrery` cùng lúc; test `all_matches_page_handlers` so 2 chiều.
- Chuỗi action mới trong `remote/` hoặc telegram phải nằm trong `WorkspaceAction::ALL` hoặc bảng `DIRECT` của `tests/actions.rs`.
- Dời `host_telegram.rs` / `remote/` sang `host-core` (WP-01.6, WP-01.7): cập nhật hằng `TELEGRAM`, `REMOTE_DIRS` trong `tests/actions.rs` nếu đường dẫn khác `hosts/telegram.rs`, `remote/`.
- `pub fn` trong `facade` phải có trong `FACADE` (SPEC-00 mục 5.3).
- `core_vm::` trong `host-core` chỉ ở thư mục workspace/service và `monitor.rs` (pump WP-02.7).
- `tokio`, `serde_json` cùng major giữa Cargo.lock của apps/core, apps/shell, apps/win (khi có).
- `scripts/qa-fast.mjs` thêm `-p layer-rules` khi đổi `Cargo.toml` / `Cargo.lock` hoặc `.rs` trong `apps/core/crates/*/src`.

## Liên kết

- Spec: `.planning/native-ui/SPEC-01-host-core.md` mục 4, 5, WP-01.0; `.planning/native-ui/SPEC-00-architecture.md` mục 1, 3, 5.3.
- Vỏ hiện tại: `shell.md`, `shell-hosts.md`, `shell-remote.md`.
