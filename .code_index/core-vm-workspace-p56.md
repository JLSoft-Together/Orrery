# core-vm workspace P5.6 + P5.3: pane lifecycle, close flow, layouts, restore (WP-08.P5.6, WP-08.P5.3)

Đường vào: `apps/core/crates/core-vm/src/workspace/mod.rs`. Phần trước: `core-vm-workspace-p54.md`. Reports: `.planning/native-ui/wp/WP-08.P5.6-report.md`, `WP-08.P5.3-report.md`.

## File

| File (`core-vm/src/workspace/`) | Nội dung |
|---|---|
| `pane_life.rs` | `usePtySession.ts` không DOM: `PtyEvent` (Ready / Pid / Resized / Branch / Cwd / Exit / Gone / Error / Closed / OpenFailed / PresetOff) -> `WorkspaceModel::on_pty_event(key, ev, LifeCtx) -> Vec<LifeEffect>` (patch pane + `remember` / `forget` / `remove` / `deliver_deferred`); `start_plan` (Parked / Attach / Spawn + `restored_on_mount`), `begin_reconnect`, `begin_restart(key, keep_session)` (mint uuid claude, shell chạy agent thì mở lại là agent), `settle_fork`, `kill_plan`, `reload_mcp(key, owner_click)`. Lỗi lưu là key i18n (`ERR_GONE`, `ERR_DISCONNECTED`, `error_key(msg)`), host dịch |
| `pane_state.rs` | thêm `BootClock` (start / tick / on_output, `BOOT_SLOW_MS` 3s, `BOOT_MAX_MS` 30s), `mcp_missing(pane, McpFacts)` (PHD-015, `MCP_GRACE_MS` 30s), `plan_refit` (thu nhỏ normal buffer: gửi `resize` trước, fit sau 100 ms), `RESIZE_DEBOUNCE_MS` 150 |
| `close_flow.rs` | `useCloseFlow.ts` không animation: `plan_close` / `plan_close_now` -> `CloseStep::{Nothing, SaveThenClose, Ask, Remove}` (busy / dirty / hook RunClose `RunHook`), `close_sheet`, `save_files` / `save_and_close` / `save_all_dirty` qua trait `FileSaver`, `kill_targets`, `undo_info`, `UndoFlow` |
| `layouts.rs` | `layouts.ts`: `capture_layout`, `layout_counts`, `LayoutDraft`, `SavedLayout` (`to_open`, `counts`, `overwrite_options`, `renamed`, `start_toggle_target`) |
| `restore.rs` | `workspaceRestore.ts` + `RestorePicker.vue` + `App.vue` startup: `RestoreMode` (ask / auto / off), `startup_plan`, `gone_dirs`, `RestorePicker` (tick, `run_count`, `PickAction`, `result`), `last_summary`, `project_name`, `login_hint_visible` |

## Bất biến

- Không có byte nào ghi vào pane: `LifeEffect` không có biến thể write; `SchedulePending` / `ArmPrefill` chỉ khi pane có `pendingCommand` / `prefill` do chủ nhân đặt, và không phát lại khi `replay`. `reload_mcp` không làm gì nếu `owner_click` false.
- `Gone` trên pane vừa khôi phục (`restored_on_mount`) thì gỡ pane; pane đang dùng thì `state: gone`.
- Đã có từ trước (không viết lại): `menu_queue.rs` + golden `menuQueue` 8 / `menuToast` 8 (`tests/golden_fns/p4_monitor.rs`), `term-core::{client,reattach}` (claim, reattach 4001), `term-core::{marks,bookmarks,history}` + golden `fixtures/golden/marks.json`, `store/{close,load,layout_open}.rs`, `closed.rs`.

## Test

- `tests/p56_unit.rs` 17, `tests/p53_unit.rs` 19; golden `layouts` (TS `features/workspace/lib/layouts.test.ts`, adapter `tests/golden_fns/p53.rs`).
