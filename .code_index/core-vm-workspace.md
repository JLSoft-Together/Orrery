# core-vm workspace: layout, preset, snap, undo, stage, persist, WorkspaceModel (WP-02.11)

Đường vào: `apps/core/crates/core-vm/src/workspace/mod.rs`. Chủ duy nhất `core-vm::workspace` (Z3). Instance sống + PTY ở `host-core::workspace::service` (SPEC-01). Index chính: `core-vm.md`; rail: `core-vm-rail.md`.

## File chính

| File | Nội dung |
|---|---|
| `apps/core/crates/core-vm/src/workspace/layout/{node,geom,groups}.rs` | `splitLayout.ts` 1:1: `LayoutNode` (serde untagged đúng JSON `ccm.workspace.panes`), split / dock / move / swap / ratio, `boxes` / `dock_spot` / `neighbor`, group (`settle_groups`, `dock_group`, `take_group`, `move_group`, `set_group_meta` với `GroupMetaPatch`) |
| `apps/core/crates/core-vm/src/workspace/model.rs` | `Pane` (mọi field store dùng + `extra` flatten giữ field lạ), `Tab`, `primary_pane_key`, `tab_project`, `pane_project_of`, `tab_title`, `project_of` |
| `apps/core/crates/core-vm/src/workspace/clean.rs` | luật làm sạch của `workspace.ts`: `is_abs`, `is_web`, `within`, `same_project`, `fits_group`, `agent_id`, `clean_tab_name` (60), `sanitize_account` (64), `parse_job` (`jobLabel.ts`), `clean_pane_prompt` (8000), `fork_name`, `can_fork`, `PANE_LIVE_MAX` 16 |
| `apps/core/crates/core-vm/src/workspace/closed.rs` | `ClosedEntry` / `ClosedTab` / `ClosedLoose` / `ClosedAnchor` / `ClosedPane`, `anchor_of`, `wrap_group`, `reopen_as`, `untouched`, `agent_live`, `agent_now`, `session_link_patch`, `fallback_name`, `CLOSED_MAX` 10 |
| `apps/core/crates/core-vm/src/workspace/persist.rs` | `SavedWorkspace` / `SavedPane` (thứ tự field = `persistNow`), `LastWorkspace` / `LastPane`, `parse_saved`, `write_saved`, key `ccm.workspace.*` |
| `apps/core/crates/core-vm/src/workspace/store/mod.rs` | `WorkspaceModel` (panes, tabs, active, last, recent, preset, closed stack, pending close / launch / account / name, terminals, namer), `settle`, `activate`, `update` (patch JSON, `null` = xoá field), `remove`, `remember` / `forget`, `session_live` |
| `apps/core/crates/core-vm/src/workspace/store/env.rs` | `WsEnv` (ids, now, canvas, `DeepSeekGate`, default account), trait `WsIds` + `SeqIds` (key `p`/`t` + stamp + base36 seq, uuid tuần tự), `WsTerminal`, `PendingLaunch`, `PendingAccount` |
| `apps/core/crates/core-vm/src/workspace/store/action.rs` | `WsAction` (mỗi hàm store một variant), `WsOut`, `WsChanges { out, dirty, wake, writes }`, `dispatch` |
| `apps/core/crates/core-vm/src/workspace/store/{open,layout_open}.rs` | `open`, `launch`, `open_session` (`OPEN_POLICY` theo `Source`), viewer (`open_browser/file/changes/log/run`), `auto_open_dev_preview`, `split`, `resume_session`, `fork_session`, `run_script`, `open_layout` |
| `apps/core/crates/core-vm/src/workspace/store/place.rs` | `add_pane` / `add_view`, `place_new`, `project_tab`, `join_project`, `dock_near`, `attach`, `foreign_project` |
| `apps/core/crates/core-vm/src/workspace/store/{moves,groups}.rs` | tab / pane: activate_tab, cycle, focus, move / swap / merge / detach / ungroup, move_tab, set_layout, restore_layout; group: meta, focus / shift, group_to_tab, group / ungroup panes, bring_project |
| `apps/core/crates/core-vm/src/workspace/store/{close,agent}.rs` | request / confirm / cancel close, `record_closed`, `reopen_closed`, zoom, dirty; `show_for_agent`, `hand_back`, `session_panes`, `resolve_target`, `send_prompt`, `type_keys`, `resolve_agent_pane`, `next_attention` |
| `apps/core/crates/core-vm/src/workspace/store/{load,save}.rs` | `WsStorage`, `load` (luật `loadSaved` / `loadLast` / recent / preset), `reloaded`, `restore_last`, `reopen_interrupted`, `materialize`; `saved`, `last_snapshot`, `persist(at)` |
| `apps/core/crates/core-vm/src/workspace/{presets,snap,undo,stage}.rs` | `layoutPresets.ts`, `layoutSnap.ts` + `layoutSplitHint.ts`, `layoutUndo.ts` (`LayoutUndo`), `lib/stage.ts` |

## Bất biến

- Store JS trả object Pane; Rust trả key. Tab / pane tham chiếu bằng key, index tab tìm lại sau mỗi thao tác xoá / chèn.
- `persist` chỉ ghi khi state (panes, tabs, active) khác lần ghi trước; JS ghi khi có mutation, kết quả giống trừ lần gán lại cùng giá trị. `ccm.workspace.last` chỉ ghi khi còn pane.
- Load: pane có field chính sai kiểu JSON bị bỏ (JS giữ); field lạ giữ trong `extra`.
- Ghi storage và wake không chạy trong model: trả trong `WsChanges.writes` / `.wake`, host áp dụng (debounce 400 ms ở host).
- Group đổi node theo thứ tự `group_nodes` (port danh tính JS); round-trip byte đúng cho dạng `persistNow` sinh (`tests/ws_model.rs`, `tests/workspace.rs`).

## Golden

- `tests/golden_fns/workspace.rs`: lib (`ws_layout`, `ws_presets`, `ws_snap`, `ws_split_hint`, `ws_undo`, `ws_stage`).
- `ws_model` (111 kịch bản): helper `apps/web/src/golden/workspaceScenario.ts` chạy store Pinia thật theo `steps` (`$n` = key kết quả bước n, `$n.tab` = tab chứa), key alias `p~N` / `t~N`, `Date.now` + `randomUUID` cố định; test `workspaceScenario.test.ts`. Runner Rust `tests/golden_fns/ws_model.rs` (SeqIds stamp `~`, storage giả lập, op `persist` / `reload` / `clock` / `namer` / `terminals`).
- `ws_store` (17): hàm thuần `workspace.ts` spy trong `workspace.test.ts`; runner `ws_store.rs`.
- `setup.ts` hỗ trợ hàm async (ghi output sau khi Promise xong).

## Chưa port (cố ý)

Peers opened link, sleep defer, insert / restart / search request, `telegramTyped`, `saveFiles`, `recentTabs` (mru), `lastSeen`, `layoutPaneMenu.ts` (chờ WP-04.11), round-trip layout thật của chủ nhân (fixture ngoài repo).

## Liên kết

Spec `.planning/native-ui/SPEC-02-ui-api-core-vm.md` B5. Report `.planning/native-ui/wp/WP-02.11-report.md`.

## P5 mở rộng (WP-02.20)

Hàm thuần port từ `features/workspace/lib` + `features/next/lib` + `features/files/lib`. Report: `.planning/native-ui/wp/WP-02.20-report.md`.

| File (`core-vm/src/`) | Nội dung |
|---|---|
| `workspace/stage_list.rs` | `stage_list(clusters, pane_keys_of)` (needs asked → failed → since → pane key, chip pane phụ), `is_need`, `stage_word`, `stage_badge` |
| `workspace/focus.rs` | `parse_focus`, `set_focus` (bỏ key tab đã đóng), `serialize_focus` (`ccm.workspace.focusTabs`) |
| `workspace/overview.rs` | thẻ Ctrl+Tab: `sort_cards`, `tail_lines`, `match_cards` (gập dấu), `step_match`, `settle`, `move_grid`, `start_index`, `next_query` |
| `workspace/head_actions.rs`, `pane_state.rs` | nút ghim header theo bề rộng (`pinned_shown`, `menu_keys`); `boot_done`, `should_boot` (+ hằng `BOOT_MAX_MS`, `BOOT_SLOW_MS`) |
| `workspace/drop_compass.rs`, `explorer_pin.rs` | la bàn 5 ô, `drop_fit`, `zone_rect`; bề rộng Explorer (220 đến 640, ghim cần canvas >= 560, đẩy cần >= 640) |
| `workspace/templates.rs`, `launch.rs` | `clean_template(s)`, `clean_defaults`, `choose_for`, `remember_choice` (max 50, theo thứ tự chèn nên `ProjectDefaults` là `Vec`), `launch_resumables` |
| `workspace/tab_menu.rs`, `keys.rs` | `tab_menu` (dùng `derive::pane_menu::canonical_menu` + `compact_entry`); `workspace_action(KeyEvent, KeyEnv)` (đọc `Bindings::override_action` / `is_rebound`), `mark_key_action`, `history_key`, `pick_element_key`, `DROP_TERM_KEYS` |
| `file_links/hover.rs`, `checks.rs` | `is_secret_path`, `line_window`, `place_popover`, `git_pill`, `unavailable_of`; `check_options`, `group_errors` |

Chưa port: `projects` / `projectSwitcher` / `projectSets`, state machine `drag` (`usePaneDrag`), `pane_menu` (`layoutPaneMenu`, chờ `shortcut_text`), `insert_into`, `open_changes`, `launch_shell_with`, `close` dạng hàm riêng (đã có `store/close.rs`), model `pane_state` đầy đủ (MCP thiếu, WP-08.P5.6).

Tiếp: `core-vm-workspace-p54.md` (project switcher / sets, pane menu, drag, insert_into).
