# core-vm workspace P5.4: switcher, sets, pane menu, drag, requests (WP-08.P5.4, WP-02.20b)

Đường vào: `apps/core/crates/core-vm/src/workspace/mod.rs`. Phần trước: `core-vm-workspace.md`.

## File

Report: `.planning/native-ui/wp/WP-08.P5.4-report.md`.

| File (`core-vm/src/`) | Nội dung |
|---|---|
| `workspace/projects.rs` | `projectSwitcher.ts`: `read_mru` / `touch_mru` / `drop_mru` (max 60), `project_entries` (rail + MRU + favorites, alias `history` về cùng entry), `filter_projects` (fuzzy: tên +20, path), `landing_tab` |
| `workspace/project_sets.rs` | `projectSets.ts`: `record_day` (giữ 30 ngày), `suggest_pairs` (>= 3 ngày, bỏ cặp dismissed / đã nằm trong set), `add_set` (max 8 set, 6 item, tên max 60), `set_layout`, `clean_sets`, `git_state`, `plan_item`, `day_of(ms, offset_min)`; `Ordered<V>` giữ thứ tự chèn của object JS |
| `workspace/pane_menus.rs` | `paneContextMenu` + `layoutPaneMenu.ts`: `pane_layout_entries` / `pane_layout_keys` / `pane_layout_id` / `shortcut_text(&Bindings)` / `detach_shortcut_text` |
| `workspace/tab_strip.rs` | `tabStrip.ts`: `strip_slot`, `slot_moves`, `caret_at`, `tab_move_index`, `step_slot`, `flash_kind` |
| `workspace/drag.rs`, `drag_types.rs` | state machine `usePaneDrag.ts` không DOM: `PaneDrag::{down, moved, swap_changed, escape, up, cancel_pointer, fire_spring, rehit}`; host đưa `DragGeom` (canvas, strip, pane rect đã lọc rect rỗng, tab, tab list) + `DragRules` + `DragConfig`; ngưỡng 5 px, Esc huỷ, Ctrl = swap, compass + `drop_fit`, spring (host chạy timer, báo `fire_spring(n)`) |
| `workspace/store/requests.rs` | `insert_into` / `insert_image` / `request_restart` / `deliver_deferred` / `drop_deferred` (pane `Parked` hoặc đang `waking` thì hoãn + wake, `remove` xoá hàng đợi), `launch_shell_with(cwd, keys)` (shell pane + `typeKeys`); `open_changes` đã có ở `store/open.rs` |

- Golden thêm 5 target: `project_switcher` 7, `project_sets` 13, `layout_pane_menu` 3, `pane_context_menu` 4, `tab_strip` 10. Không golden (không có TS thuần để spy): `suggestPairs` (golden sắp key object nên mất thứ tự chèn), `dayOf` (Date local), drag, requests: unit `tests/p54_unit.rs` 15.
- `detach` không đọc override (TS cũng cố định `Ctrl+Alt+T` / `Alt+Cmd+T`).

## P5.2 bù action + Compact (WP-08.P5.2, WP-08.Compact)

| File (`core-vm/src/`) | Nội dung |
|---|---|
| `workspace/store/extras.rs` | `request_search` / `take_search`, `touch` / `last_seen`, `recent_tabs` (MRU), `last_projects` + `last_moved_dirs`, `dirty_panes`, `telegram_inbound` / `telegram_keys`, `typed_state` + `give_up_typed` (host giữ timeout `telegramTyped`); `WsAction::{RequestSearch, Touch, GiveUpTyped}` |
| `workspace/compact.rs` | `compactHandoff.ts`: `handoff_file(cwd, LocalStamp)`, `compact_state`, `compact_tick`, `CompactFlow`, `COMPACT_STEP_TIMEOUT_MS` 10 phút |
| `workspace/store/compact_flow.rs` | máy trạng thái `useCompact.ts` trên `WorkspaceModel`: `compact_state_of`, `compact_start` (chỉ khi status `idle`), `compact_cancel`, `compact_tick` -> `Idle / Check{file} / Resumed`, `compact_file_checked` (host đọc file rồi báo), `compact_stop_auto`, `compact_sweep(now)` -> (notices, còn cần timer); trả `CompactNotice{key, name, file}`, host dịch + hiện; prefill `/compact` và dòng resume qua `Translate` |

- Chỉ bước tiếp khi pane rảnh: `start` cần `idle`; `Check` chỉ khi agent đã `working` / `waiting` rồi quay lại `idle`; đúng như TS, `Resume` chạy khi `compactions` tăng (không xét status). Auto = true mới arm Enter (`prefillSubmit` + `prefillAuto` = `now`); gõ tay hoặc quá 10 phút thì `auto` -> false, chỉ còn điền sẵn.
- Golden `compact_handoff` (5 case x 2 tz). Unit `tests/p5c_unit.rs` 12 (có "pane bận thì không gửi"), `tests/p52_unit.rs` 7.
