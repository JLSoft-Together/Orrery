# host-core-vm: VmHandle, Pump dẫn xuất, TermHub marks / menu (WP-HC-WIRE)

Nối view-model thuần (`core-vm`, `term-core`) vào `host-core` để app native nhận frame thật qua `facade::vm` / `facade::term_hub`. Index kế: `host-core-native.md`, `core-vm.md`, `core-vm-derive.md`, `core-vm-rail.md`, `term-core-marks.md`. HC-GAPS (tail, cây sidebar, status bar): `host-core-vm-status.md`. Report: `.planning/native-ui/wp/WP-HC-WIRE-report.md`.

## File chính

| File | Nội dung |
|---|---|
| `apps/core/crates/host-core/src/monitor/vm.rs::VmHandle` | `bind(Option<Monitor>)` (facade `boot_with` gọi sau serve, `before_stop` bỏ bind), `start(sink)` (chưa bind: 1 frame rỗng full rev 0), `stop`, `set_visible`, `focus_session`, `observe(view) -> ObserveGuard`, `send(json)` (`parse_client_message`), `snapshot`, `terminals_json`, `terminal_of_pid`, `set_rail_context(_json)`, `set_inbox_context(_json)`, `set_usage_query(_json)` (merge trên `UsageQuery::default`), `inbox`, `answer_plan(item_id)` |
| `apps/core/crates/host-core/src/monitor/pump.rs` | `PumpConfig { capacity, inputs }`, `VmFrame { frame, rail, inbox, usage }`, trait `VmSink` (blanket cho mọi `FrameSink`), `Worker::derive` / `refresh` (frame chỉ có phần dẫn xuất khi input đổi hoặc tick) |
| `apps/core/crates/host-core/src/monitor/entities.rs` | WP-VM-ENTITIES: `VmFrame.entities()` / `entity_parts(snapshot, changes, full) -> Option<EntityParts>` (JSON đúng shape wire: terminals / agents upsert, activity mới cũ trước, spans theo terminal `{terminalId, spans}` + `spans_removed`, limits / codexLimits khi EXTRAS, favorites khi FAVORITES, snoozes + resources khi SETTINGS, usage `{buckets, scan, roots}` khi USAGE, `history` khi HISTORY; `"null"` = xoá, `None` = không đổi; full = tất cả); `None` khi state chưa `has_data`; `VmHandle::entities()` = full của snapshot hiện tại. Test `monitor/entities_tests.rs` |
| `apps/core/crates/host-core/src/monitor/inputs.rs::VmInputs` | observers theo `DerivedView`, rail / inbox context, `UsageQuery`, `TermBoard`, `HostZone`, `header_every_ms` (60 000), cờ dirty `DIRTY_*` + waker (gửi `Input::Wake` cho pump) |
| `apps/core/crates/host-core/src/monitor/derived.rs::Derived` | `compute(state, inputs, wall_ms, Trigger)`: header khi TERMINALS / EXTRAS / SNAPSHOT / tick, chỉ gửi khi khác; rail / inbox / usage chỉ khi view được observe |
| `apps/core/crates/host-core/src/monitor/rail_feed.rs` | `RailContext` (JSON camelCase: tabs, panes, activeKey, labels, tabTitles, agentLabels, facts, runs, peers, history, order, probeRepos), `session_of` (pane.terminalId -> terminal không stale, subagent working / waiting), `probe_facts` (`.git` dir / file + `commondir`), `RailFeed::update -> RailFrame { heads, delta }` |
| `apps/core/crates/host-core/src/monitor/inbox_feed.rs` | `InboxContext` (loops, stuck, failedRoots, doneUnseen, notes, clashes, panes, paneOf, dismissed, snoozed), `answer_menu(TermMenu) -> AnswerMenu`, `terminal_of_pid`, `inbox_menus`, `build_inbox`, `answer_plan` |
| `apps/core/crates/host-core/src/monitor/zone.rs::HostZone` | `local()` (mac `localtime_r`, Windows `SystemTimeToTzSpecificLocalTime`, khác 0), `fixed(min)` |
| `apps/core/crates/host-core/src/term_hub/track.rs::Track` | mỗi pane: `TermModel` + `ShellMarks` + `TermBookmarks` + `MenuState`; `feed -> MarksDelta` (finish_plan: bookmark lỗi + `CmdEntry`), `reset` (reattach), `poll_menu` |
| `apps/core/crates/host-core/src/term_hub/board.rs::TermBoard` | field `HostCore::term_board`: pane theo id (pid, running, menu đang thấy, Weak client Own), `owner_of(pid)`, `on_change` (VmHandle đánh dấu `DIRTY_MENUS`) |
| `apps/core/crates/host-core/src/term_hub.rs` | `Runner` (Ready của view chờ `Resized` để có cols / rows; Data -> model -> `Marks`), `TermHub::{owner_of, panes, menu_choices, answer_menu, send_keys}`, `TermPane::{bookmarks, toggle_bookmark}` |
| `apps/core/crates/host-core/src/ipc/search.rs` | kênh `ccm:files-search [root, query, limit]` (max 50 kết quả, bỏ thư mục nặng) |
| `apps/core/crates/host-core/src/facade.rs` | `ipc_dispatch`, `notice_reply` (`VmHandle::reply_bytes` + `send_keys`), `term_hub` giữ 1 hub / core |
| `apps/core/crates/host-core/src/config.rs` | `BootOptions` (`headless()`), `ShellConfig::from_lookup`, `pick_core_bin_for` (debug: bản `orrery-core` mới nhất trong `target/debug` hoặc `target/release` của core) |
| `apps/core/crates/ffi-swift/src/vm_dto/frame.rs::FrameDto` | `FrameDto` (rev, base_rev, full, stale, urgent, slices, delta id terminal / agent / link, order, header, rail, `tree: RailTreeDto?`, `status_bar: [StatusCellDto]?`, inbox, usage, `entities: EntitiesDto?`), `VmHandleFfi.entities()`, `HeaderDto`, `RailFrameDto` / `RailHeadDto` / `RailItemDto` / `RailRowDto` / `RailGroupDto`, `InboxItemDto`, `InboxAnswerPlanDto`, `UsageViewDto`; `vm_tree_dto.rs`: `RailTreeDto` / `TreeNodeDto` / `AppPageDto`, `StatusCellDto` / `QuotaWindowDto` |
| `ffi-swift/src/{cancel,vm}.rs`, `tests/frame_stream.rs` | `CancelToken`, `VmHandleFfi.resync()`; bench S6 trên pump thật (`ORRERY_S6_SECS`), số đo `docs/perf/native/s6-real.md` |
| `apps/core/crates/core-vm/src/entities/usage.rs` | `UsageStore` (buckets thứ tự chèn, thay tại chỗ theo key, roots, scan), `HistoryStore` (sessions, timeline, heatmap, toolStats); `MonitorState.usage` / `.history` |

## Bất biến

- `core_vm::` trong host-core chỉ ở `monitor*` (layer-rules); `frames.rs` chỉ re-export.
- `VmFrame.snapshot` là đúng `Arc<VmSnapshot>` pump vừa ghi cho frame đó: entity đọc từ đây, không gọi lại `snapshot()` (lệch rev, sai activity). `FrameDto.stale` = `snapshot.stale` (không còn đọc bit STALE).
- Trả lời menu (`answer_menu`, `send_keys`) chỉ chạy khi app gọi theo cú bấm của chủ nhân (ngoại lệ 6); core không tự trả lời. `answer_keys` từ chối lựa chọn "Other" / submit (cần gõ chữ).
- `send_keys` max 4096 byte; pane mở qua hub ở chế độ Own thì ghi thẳng client, không thì attach view chờ Ready max 3 s rồi detach.
- Rail / inbox / usage không tính khi không có observer; observe lại thì gửi lại đủ (diff từ rỗng). `RailDelta.order` có mặt = danh sách key đầy đủ theo thứ tự.
- Header tick 1 phút chỉ gửi khi `HeaderSlice` khác; ngày đổi thì tính lại usage (`today` theo `HostZone`).
- Trường record FFI không chứa chữ `token` (test `no_secret`): `today_tokens` -> `today_volume`, `ProjectRow.tokens` -> `volume`.

