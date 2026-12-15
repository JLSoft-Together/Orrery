# HC-GAPS report (2026-12-16, chưa commit)

## 1. ServiceIo::tail + shell_exit thật

- `term_hub/board.rs`: `TermBoard::register(id, pid, own, track)` giữ `Weak<Mutex<Track>>`; `tail(id, lines)`, `shell_exit(id)` (lệnh xong cuối, rồi mã thoát tiến trình qua `exited(id, code)`). `term_hub/track.rs`: `last_exit`, `tail`. `term_hub.rs` Runner truyền track + exit code.
- `workspace/service/io.rs:203-211`: `HostIo::tail` / `shell_exit`. `session.tail` hết `gone` khi pane có track; `checklist.run` nhận `pass` / `fail` khi lệnh xong.
- Test mới: `tail_and_shell_exit_read_the_registered_track_then_the_process_exit` (board.rs).
- Treo: pane chưa có terminal (chưa Ready) vẫn `gone`; View-attach không ghi đè track của Own.

## 2. RailTreeInput + pref `ccm.rail.tree`

- `monitor/tree_feed.rs`: `TreeStore` (`bind(prefs)` đọc `ccm.rail.tree`, thiếu thì migrate `ccm.next.railGroup` / `ccm.next.railCollapsed` và ghi khoá mới; `edit` lưu), `tree_of` (1 máy `local`).
- `monitor/derived.rs`: tree dựng cùng clusters với rail (`RailFeed::update_clusters`), chỉ khi `DerivedView::Rail` được observe; `VmFrame.tree`.
- `VmHandle::{bind_tree_prefs, tree_fold, set_tree_folded, toggle_tree_node, set_tree_scroll}`; `HostCore::use_prefs` gọi `bind_tree_prefs`.
- Test: `legacy_keys_migrate_once_and_the_new_key_wins_afterwards`, `an_empty_layout_gives_one_local_machine_node`, `the_tree_follows_the_rail_view_and_the_status_bar_follows_the_host`.

## 2b. StatusBarInput

- `monitor/status_feed.rs`: `cells_of` (terminal không stale, RAM = `totals.ram_bytes`, port = `port_rows`, quota từ `state.extras`), `HostStatus` (máy, update, locale, tasks, tên máy) qua `VmHandle::set_host_status`. `VmFrame.status_bar` luôn tính, chỉ gửi khi khác.
- Test: `without_a_resource_report_ram_and_ports_are_hidden_and_host_metrics_show`.

## 3. ws.compact / session.compact

Bỏ, ghi treo: flow §11x là máy trạng thái nhiều bước (handoff prompt, chờ file handoff qua readFile, `compactions` tăng, auto mode, timeout 10 phút) mà core-vm chưa có bản Rust (không sửa core-vm). Cần port `useCompact.ts` + `compactState`, rồi test "không chạy khi pane bận".

## Treo chung

- `FrameDto` (ffi-swift) chưa mang `tree` / `status_bar`.
- Nguồn máy ghép / update / tasks chưa có trong host-core: host gọi `set_host_status` khi có (WP-11.3, module update).
