# host-core + layer-rules (native UI, P1)

Phần không-Tauri của `apps/shell` (đích SPEC-01). WP-01.0 dựng khung: trait cho vỏ, action workspace, fake để test, façade rỗng. WP-01.1 dời module lá (loại a) từ shell sang.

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
| `pty::branch` | `apps/core/crates/host-core/src/pty/branch.rs` | `pty_branch` |
| `tray_state::theme` | `apps/core/crates/host-core/src/tray_state/theme.rs` | `tray_theme` |

- Vỏ giữ tên cũ bằng `use host_core::...` ở gốc `apps/shell/src/main.rs` (alias `desk_text`, `pty_branch`, `tray_theme`...); WP-01.11 xoá các alias này. `host_extra.rs` dùng `use host_core::text::host_extra as text`.
- Ở lại vỏ: `config.rs` (re-export + `APP_VERSION = env!("ORRERY_VERSION")` + `test_temp_dir` theo manifest shell + test `the_app_version_is_the_shell_package_version`), `capture.rs` (re-export + ghi clipboard bằng `arboard`, vì `arboard` kéo `objc2-app-kit`), `webstorage.rs` (re-export + `with_import` cần `legacy`, `loaded` cần WebviewWindow).
- Chưa dời: `vault.rs`, `secret_store.rs`, `legacy.rs`. `secret_store` dùng `remote::keys::{KeyStore, OsKeyring, Read}` (dời ở WP-01.7); `legacy` dùng `vault::{LegacyKey, LegacySource, mac_key}`. Dời cả 3 cùng hoặc sau WP-01.7.
- `mem_log::spawn(memory)` nhận hàm đọc RAM (vỏ đưa `disk_ram::memory`, dời ở WP-01.9).
- `config::repo_root()` = `CARGO_MANIFEST_DIR/../../../..`; `config::test_temp_dir()` (test) ở macOS là thư mục `test-tmp` trong target của workspace `apps/core`.
- `resources::PINNED_KIT` đọc `apps/layout-daemon/kit.json` qua `include_str!("../../../../layout-daemon/kit.json")`.
- `pty::branch`: sau khi gắn watcher thì đọc lại `HEAD` một lần (checkout xảy ra giữa lần đọc đầu và lúc watcher chạy không bị mất). Test chờ `watcher` có trong map (deadline 30 s) rồi mới checkout, `recv_timeout` 30 s.
- `agent_env` MCP: `PS_SHIM_FIRST` định nghĩa `function global:claude` / `codex` -> `<shim>\*.cmd` (thắng `claude.ps1` npm, alias profile). Pane agent có `opts.shim`: shim chỉ nạp sau khi agent thoát (lần chạy đầu giữ PATH, tránh thêm cờ 2 lần). `apply_loopback_no_proxy`: có proxy thì thêm `127.0.0.1,localhost` vào `NO_PROXY`.
- `agent_env/shim/tests.rs` `run_auth`: script giả in `AUTH=` phải có dấu cách giữa format `printf` và đối số đầu, thiếu thì `ANTHROPIC_API_KEY` dính vào format và cột lệch.

## HostCore (WP-01.2, 01.3)

- `core.rs`: `prepare(HostConfig)` (data dir, `log::install`, appearance); `attach(ui, ShellKind)` 1 lần; trước `attach` `ui()` / `workspace()` là `NullUi` / `NullWorkspace`; `shutdown` idempotent: mọi `before_stop` rồi mọi `at_stop` theo thứ tự đăng ký. Lib re-export qua `self::core` (tránh trùng crate `core`).
- `ask.rs`: `AskTable`, `Replies`; `WebGate` vỏ dùng `replies()` (park / resume) tới WP-01.4. `sync::lock` bỏ qua poison.
- Vỏ: `Shell { core, webview_dir, init_script, pty, serve, gate, prefs }` `Deref` sang `HostCore`; pty / serve / prefs dừng qua `at_stop` (prefs flush, pty, serve) tới WP-01.5. `tauri_ui.rs::TauriUi` cài `HostUi`, `mac_confirm` N nút; `hosts::confirm` qua `ui().confirm`.
- `desk_wire.rs`: `env_for`, `boot` (trả `Desk`), `allow_answer`, `error_text`, `wire(core, desk, HostCall, EmitHook)` (sink / host link giữ `Weak`). `HostCore::emit`: `EmitHook` chỉ cho `prompts::CHANGED` / `ccm:run-event`, rồi `ui.emit(Target::Pages)`; `call_desk(caller)`, `call_inside*`; chưa wire thì `not ported: <c>`. Vỏ `desk.rs` chỉ còn hook (label -> `Webview`, remote) + `dispatch` page; `DeskState` bỏ, dùng `shell.desk()`. `attach` phải chạy trước `desk::wire`.

## Bất biến

- `host-core` không phụ thuộc `tauri*`, `gpui*`, `uniffi*`, `wry`, `objc2-app-kit`, `webview2-com`; `layer-rules` bắt cả cạnh `Cargo.toml` lẫn token trong source.
- Thêm crate mới dưới `apps/core/crates/` hoặc dep nội bộ mới: sửa SPEC-00 mục 1.1, 3.1 và `RULES` cùng PR, nếu không `manifests_follow_edge_table` báo "crate lạ" / "cạnh lạ".
- `core-*` cũ giữ đúng cạnh nội bộ hôm nay (chép trong `RULES`); `core-pty` được thêm `term-proto`.
- Thêm action workspace: sửa `WorkspaceAction` + page `handleOrrery` cùng lúc; test `all_matches_page_handlers` so 2 chiều.
- Chuỗi action mới trong `remote/` hoặc telegram phải nằm trong `WorkspaceAction::ALL` hoặc bảng `DIRECT` của `tests/actions.rs`.
- Dời `host_telegram.rs` / `remote/` sang `host-core` (WP-01.6, WP-01.7): cập nhật hằng `TELEGRAM`, `REMOTE_DIRS` trong `tests/actions.rs` nếu đường dẫn khác `hosts/telegram.rs`, `remote/`.
- `pub fn` trong `facade` phải có trong `FACADE` (SPEC-00 mục 5.3).
- `core_vm::` trong `host-core` chỉ ở thư mục workspace/service và module monitor (chưa có, P2 / P4.0).
- `tokio`, `serde_json` cùng major giữa Cargo.lock của apps/core, apps/shell, apps/win (khi có).
- `scripts/qa-fast.mjs` thêm `-p layer-rules` khi đổi `Cargo.toml` / `Cargo.lock` hoặc `.rs` trong `apps/core/crates/*/src`.

## Liên kết

- Spec: `.planning/native-ui/SPEC-01-host-core.md` mục 4, 5, WP-01.0; `.planning/native-ui/SPEC-00-architecture.md` mục 1, 3, 5.3.
- Vỏ hiện tại: `shell.md`, `shell-hosts.md`, `shell-remote.md`.
