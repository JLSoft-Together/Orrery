# core-vm rail tree + status bar (WP-08.P4.17, WP-08.P4.20)

Model mới cho UI native, dựng trên `derive::rail` (xem `core-vm-rail.md`). Không có TS gốc nên không golden: test `tests/rail_tree.rs`, `tests/statusbar.rs`.

## Cây sidebar (WP-08.P4.17)

`apps/core/crates/core-vm/src/derive/rail_tree/{mod,fold}.rs`: cây `machine > project > worktree > session` thay rail 3 mode + 3 cách gom. Model mới (không có TS gốc, không golden): test `tests/rail_tree.rs`. Report `.planning/native-ui/wp/WP-08.P4.17-report.md`.

- `build_rail_tree(&RailTreeInput { machines, fold, now_ms, tasks }) -> RailTree { pages, nodes, sessions, needs }`: `nodes` là danh sách phẳng đã áp fold (UI virtualize như rail cũ). Id nút: `m:<máy>`, `p:<cluster.key>`, `w:<checkout.key>`, `s:<row.key>`; `depth` 0 đến 3. Cấp worktree chỉ có khi `rail::shows_checkouts`, ngược lại session nằm ngay dưới project (depth 2).
- Hàng session: `dot` (= `stage_badge`: working / waiting / error / completed / idle / stale), `agent`, `model` (`pane.launch.model`), `age` (`compact_elapsed`, ẩn khi không có `since`), `paneKey` / `tabKey` để nối pin, snooze, chọn nhiều, kéo (P4.2 giữ nguyên, khoá theo pane key). Nút cha cộng dồn `sessions` / `needs` (asked) / `failed`.
- Máy: `MachineInput { id, name, local, clusters }`; chỉ `local` cho tới khi WP-11.3 cấp máy ghép (cùng hàm dựng, id `m:<id>`).
- `fold::TreeFold { version, default, folded, opened, scrollTop }` lưu ở khoá `ccm.rail.tree` (bump `TREE_VERSION` khi đổi mặc định). Mặc định: project không live thì gập; `FoldDefault::Needs` gập thêm project live không có hàng asked / failed. `set` / `toggle` chỉ ghi ngoại lệ so với mặc định, `prune(alive)` bỏ id đã biến mất.
- `migrate_legacy(group, collapsed)`: `ccm.next.railGroup = status` thành `FoldDefault::Needs`, `project` / `job` thành `Live`; `ccm.next.railCollapsed` (mảng key project) thành `folded: ["p:<key>"]`. `load_tree_fold` ưu tiên khoá mới, sai version thì migrate lại.
- `app_pages(needs, tasks)`: Search, Inbox (badge = số cần bạn), Tasks; `PALETTE_PAGES` (usage, history, devices, disk, extensions, telegram) cho Ctrl+K.

## Status bar (WP-08.P4.20)

`apps/core/crates/core-vm/src/derive/statusbar.rs`: `status_bar(&StatusBarInput) -> Vec<Cell>` gom quota (`quota_agents`), RAM (`resources::format_bytes`), số terminal / port / máy, update thành 1 model cho thanh dưới cùng (thay NextQuotaBar, HeaderStatusPopover, Resources tách rời). Model mới, test `tests/statusbar.rs` (4). Report `.planning/native-ui/wp/WP-08.P4.20-report.md`.

- Thứ tự ô cố định: `claude`, `codex`, `ram`, `terminals`, `ports`, `machines`, `update`. Số liệu `None` (hoặc RAM không hữu hạn) thì ẩn ô, không bịa; 0 máy ẩn; 0 terminal / port vẫn hiện.
- `Metric<T> { value, stale }`: host đặt `stale` khi nguồn mất. Quota stale theo `limits_stale` (30 phút). Ô quota có `tone` = mức tệ nhất của 5h / 7d (dự báo đầy nâng `ok` lên `warn`) + `windows`.
- Ô update chỉ có khi `UpdateInfo` có mặt (`version`, `ready`).
