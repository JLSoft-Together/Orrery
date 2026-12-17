# host-core-vm-status: tail, shell_exit, cây sidebar, status bar (HC-GAPS)

Phần HC-GAPS của `host-core-vm.md`. Pump và VmHandle: `host-core-vm.md`.

## HC-GAPS: tail / shell_exit, cây sidebar, status bar (2026-12-16)

- `term_hub/board.rs::TermBoard`: `register(id, pid, own, track)` giữ `Weak<Mutex<Track>>` của pane (Own thắng View); `tail(id, lines)` = `Track::tail` (`TermModel::snapshot_text`), `shell_exit(id)` = `Track::last_exit` (lệnh xong cuối, `finished.last().exit_code`) rồi mã thoát tiến trình (`exited(id, code)`). Pane đóng hết (Arc rơi) thì `tail` = `None`.
- `workspace/service/io.rs::HostIo::{tail, shell_exit}` đọc `core.term_board`: `session.tail` hết `gone`, `checklist.run` có `pass` / `fail` ngay khi lệnh xong.
- `monitor/tree_feed.rs::TreeStore` (`bind(prefs)` đọc `ccm.rail.tree`, thiếu thì migrate `ccm.next.railGroup` + `ccm.next.railCollapsed` và ghi khoá mới; `edit` lưu lại), `tree_of` dựng `RailTreeInput` (1 máy `local`).
- `monitor/status_feed.rs::{HostStatus, cells_of}`: terminal (không stale), RAM (`totals.ram_bytes` của `state.resources`), port (`port_rows`), quota từ `state.extras`; máy / update / locale / tasks / tên máy do host đẩy qua `VmHandle::set_host_status`.
- `Derived::compute`: `tree` tính cùng lúc với rail (chỉ khi `DerivedView::Rail` được observe; tick 60 s làm mới `age`), `status_bar` luôn tính (khi header đổi, SETTINGS, `DIRTY_STATUS`, tick), chỉ gửi khi khác. `VmFrame { tree, status_bar }`. `VmHandle::{bind_tree_prefs (gọi từ `HostCore::use_prefs`), tree_fold, set_tree_folded, toggle_tree_node, set_tree_scroll, set_host_status}`.
- Treo: nguồn máy ghép / update / tasks chưa có trong host-core (`set_host_status` chờ WP-11.3 và module update).
