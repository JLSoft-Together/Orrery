# host-core pane life: cầu ClientEvent -> PtyEvent, McpFacts (WP-08.P5.6 phần treo)

Model: `core-vm-workspace-p56.md` (`on_pty_event`, `LifeEffect`, `mcp_missing`). Service: `host-core-workspace.md`. Report: `.planning/native-ui/wp/WP-08.P5.6-host-report.md`.

## File

| File | Nội dung |
|---|---|
| `host-core/src/workspace/service/pane_life.rs` | `pty_event_of(&ClientEvent) -> Option<PtyEvent>` (Data / Cmd / Owners / Worktree / Reattaching bỏ), `open_failure_event(&TermOpen)` (preset ngoài claude / codex -> `PresetOff`, còn lại `OpenFailed`); `WorkspaceService::{on_pty_event, on_client_event, start_plan, begin_reconnect, begin_restart, pane_mcp_missing, reload_mcp}`; `PaneTap` (impl `LifeTap`: map -> `on_pty_event` -> callback `LifeFx`, ctx từ `LifeCtxFn`) |
| `host-core/src/term_hub.rs` | trait `LifeTap { on_client(&ClientEvent) }`, `TermHub::open_tapped(what, cols, rows, sink, tap)`; `open` = `open_tapped(.., None)`; `Runner::on_event` gọi tap trước khi xử lý (không đổi `TermEvent`, ffi-swift / win không vỡ match) |
| `host-core/src/facade.rs` | `pane_tap(core, key, ctx, fx) -> Arc<PaneTap>` + re-export `LifeTap`, `LifeCtx`, `LifeEffect`, `LifeFx`, `LifeCtxFn`, `PaneTap`, `PtyEvent`; `FACADE` của layer-rules thêm `pane_tap` |
| `workspace/service/io.rs` | `ServiceIo::mcp_facts(session_id) -> McpFacts` (mặc định rỗng); `HostIo`: `Registry::mcp_state` |
| `core-desk/src/mcp/registry.rs`, `pane_host.rs` | `Pane.called` (đặt khi `Registry::caller(token)` xác thực được request MCP đầu), `Registry::mcp_state(id) -> Option<(called, age_ms)>` |

## Bất biến

- `on_pty_event` chạy trên `ModelMirror::mutate` (persist `ccm.workspace.panes`). Effect trả về cho shell (timer, focus, resize, boot overlay) trừ `ArmPrefill`: service gọi `Acts::deliver(key)`, chỉ gõ `prefill` / `type_keys` do các đường ngoại lệ đã đặt, và `ready_to_type` còn chặn khi chưa có terminal; `replay` không phát `ArmPrefill` (model) nên không gõ lại.
- `SchedulePending` (`pending_command` của `run_script`) KHÔNG được service gõ: trả về shell, chưa có đường gõ ở host-core (checklist / merge của WP-01.16 dùng đường riêng).
- `reload_mcp(key, owner_click=false)` không làm gì; `true` chỉ `request_restart`, không gõ `/mcp`.
- `pane_mcp_missing`: `has_token` = pane có trong Registry MCP, `called` = đã có request MCP xác thực, `age_ms` = tuổi từ lúc reserve.

## Test

- `host-core/src/workspace/service/tests_life.rs` 6 (map 12 loại event, vòng đời patch pane + 0 byte, `ArmPrefill` + replay, `PaneTap`, `mcp_missing`, `reload_mcp`).

- HOST-HISTORY-WAKE: `WorkspaceService::wake(keys) -> Vec<String>` (pane_life.rs) dispatch `WsAction::Wake` chỉ cho pane đang `Parked` trong mirror (nạp từ pref `ccm.workspace.panes`), trả key đã chuyển sang `Starting`; facade `ws_wake`; ffi `ws_wake.rs::ws_wake(core, keys)`. Mac chưa ghi `ccm.workspace.panes` nên mirror rỗng thì trả `[]`. Swift: `OrreryBridge/PaneWake.swift` `FfiPaneWake`, `AppModel.wakePane` gắn `terminals.onWake` (chỉ khi owner bấm Enter).
- `service/ui_sync.rs` (23/12): `WorkspaceService::sync_ui(UiLayout) -> Vec<WsPane>` (facade `ws_sync`, `ws_panes`). Lần đầu thay hết pane nạp từ pref; pane UI đã báo mà nay thiếu -> gỡ; pane service mở mà UI chưa báo -> giữ; pane service đã đóng -> không thêm lại. Không gọi `workspace_changed`. `HostIds` cấp uuid thật cho pane và session (thay `SeqIds`, chỉ còn cho test / golden).
- Message `spawn` nhận `pane` (uuid): `res.rs` dùng làm pty id nếu chưa có pane nào giữ id đó. `TermHub::open_keyed` gắn sẵn `pane_tap`.
- `model.rs::link` cập nhật `agent` / `session` theo terminal (gõ `claude` trong shell cũng nhận prompt) và chuyển `Exited` khi pty thoát.

## Khởi động native (2026-12-23)

- `facade::boot_with` (`desk: true`, serve vừa khởi động) gọi `native_start.rs::start`: `disk::start` (thiếu bước này mọi `ccm:diskmap-*` trả `not ported`), `boot_run` (`previous_unclean`), `episodes::start` (Telegram, phone, báo ổ đĩa, `busy` sang giữ máy thức), `power::watch`; lúc tắt `power::dispose` + `disk::stop`. `remote_hook` đưa `prompts::CHANGED` và `ccm:run-event` sang phone.
- `toast.show` / `toast.hide` của core bị bỏ qua ở native: `Notifier` (mac) và `notify_hub` (win) tự báo từ frame, nối thêm là hiện trùng. Nên trả lời agent đang rảnh ngay trên thông báo (ngoại lệ 10) chưa chạy ở native.
- `HostCore::migrate_bridges` chưa gọi ở native: nó ghi `settings.json` thật của Claude, và test Swift boot core trong cùng HOME.
