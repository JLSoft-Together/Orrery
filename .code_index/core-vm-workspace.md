# core-vm workspace: layout tree, preset, snap, undo, stage, persist (WP-02.11 phần 1)

Đường vào: `apps/core/crates/core-vm/src/workspace/mod.rs`. Chủ duy nhất `core-vm::workspace` (Z3). Hàm thuần; instance sống + PTY ở `host-core::workspace::service` (SPEC-01). Index chính: `core-vm.md`; rail: `core-vm-rail.md`.

## File chính

| File | Nội dung |
|---|---|
| `apps/core/crates/core-vm/src/workspace/layout/node.rs` | `LayoutNode` (`Pane` / `Group(GroupNode)` / `Split(SplitNode)`, serde untagged đúng JSON `ccm.workspace.panes`), `GroupMeta`, `SplitDir`, `Edge`, `FocusDir`, `leaves`, `split_leaf`, `remove_leaf`, `dock_tree`, `move_pane`, `swap_panes`, `set_ratio`, `map_leaves`, `meta_of`, `clean_groups`, `is_layout` (Value, sâu max 16), `parse_layout` |
| `apps/core/crates/core-vm/src/workspace/layout/geom.rs` | `boxes` / `group_boxes` (`Vec` thứ tự chèn như `Map`), `dividers`, `neighbor`, `dock_spot` (sort chèn ổn định, không panic khi comparator có epsilon), `edge_at`, `drop_target_at`, `viewport_fits`, `fold_layout`, `MIN_PANE` |
| `apps/core/crates/core-vm/src/workspace/layout/groups.rs` | `has_groups`, `group_nodes`, `groups_of`, `group_of`, `find_group`, `ungrouped`, `settle_groups`, `dock_group`, `take_group`, `move_group`, `set_group_meta` (`GroupMetaPatch`: `Some(None)` = xoá field như `{ tone: undefined }`), `neighbor_group`, `folded_keys` |
| `apps/core/crates/core-vm/src/workspace/model.rs` | `Pane` (field chính + `extra` flatten giữ field lạ), `Tab`, `PaneState`, `PaneKind`, `Attention`, `ShellLast`; `is_term`, `preset_now`, `work_cwd`, `primary_pane_key`, `tab_project`, `tab_title`, `base_of`, `folder_name`, `project_of` (`<repo>-wt/<branch>`) |
| `apps/core/crates/core-vm/src/workspace/presets.rs` | `layoutPresets.ts`: `preset_layout`, `line_of`, `chunk`, `order_keys`, `even_layout`, `preset_allowed`, `layout_fits`, `same_layout` |
| `apps/core/crates/core-vm/src/workspace/snap.rs` | `layoutSnap.ts` (`snap_ratio`, `snapped_stop`, `ratio_label`) + `layoutSplitHint.ts` (`is_cramped`, `split_suggestion`, `parse_skipped`, `add_skipped`) |
| `apps/core/crates/core-vm/src/workspace/undo.rs` | `layoutUndo.ts`: `layout_signature`, `snapshot_layout`, `snapshot_panes`, `same_pane_set`, `clone_tabs`, `LayoutUndo` (thay `createLayoutUndo`) |
| `apps/core/crates/core-vm/src/workspace/stage.rs` | `stage.ts`: `StagePair`, `WsMode`, `StageSeg`, `parse_mode` / `parse_count` / `parse_pair`, `follow_active`, `open_beside`, `stage_keys`, `stage_boxes`, `seg_of`, `side_pick` |
| `apps/core/crates/core-vm/src/workspace/persist.rs` | `SavedWorkspace` / `SavedPane` (key `ccm.workspace.panes`, thứ tự field = `persistNow`), `parse_saved` (dạng object + danh sách pane P1, bỏ tab có layout hỏng), `write_saved` |
| `apps/core/crates/core-vm/src/workspace/num.rs` | serialize `f64` nguyên thành số nguyên (`0.5` giữ, `3.0` ra `3`) cho round-trip JSON |

## Bất biến

- Đổi node theo danh tính JS (`swapNode`, `dropNode` so `===`) port bằng thứ tự group trong `group_nodes` (group không lồng group); `move_group` trừ 1 index khi group đích nằm sau group bị rút.
- Group JS có thứ tự key khác nhau (`{...metaOf, group, node}` / `{group, node}`); Rust ghi `name, tone, folded, group, node`. Round-trip byte đúng cho dạng `cleanGroups` / `persistNow` sinh (`tests/workspace.rs`), so giá trị luôn đúng.
- `parse_saved` chưa áp luật làm sạch của `workspace.ts::load` (`cleanPane`, `agentId`, cắt `command` 300, `sanitizeAccount`): phần đó thuộc `WorkspaceModel` (chưa port).

## Golden

`apps/core/crates/core-vm/tests/golden_fns/workspace.rs`: module `ws_layout` (splitLayout 24 test, target bật `keepUndefined` để giữ `{ "$undef": true }`), `ws_presets`, `ws_snap`, `ws_split_hint`, `ws_undo`, `ws_stage`. Spy giữ danh tính output trả lại đúng tham số (`apps/web/src/golden/setup.ts::inputObjects`, `golden.ts::track` tham số `keep`). Test thêm: `apps/core/crates/core-vm/tests/workspace.rs`.

## Còn thiếu (WP-02.11 phần 2)

`WorkspaceModel { panes, tabs, layout, undo }` + `WsAction` / `dispatch` từ `apps/web/src/features/workspace/stores/workspace.ts`, golden kịch bản từ `workspace.test.ts` (102 test), `layoutPaneMenu.ts` (chờ registry phím WP-04.11), round-trip với layout thật của chủ nhân (fixture ngoài repo).

## Liên kết

Spec `.planning/native-ui/SPEC-02-ui-api-core-vm.md` B5. Report `.planning/native-ui/wp/WP-02.11-report.md`.
