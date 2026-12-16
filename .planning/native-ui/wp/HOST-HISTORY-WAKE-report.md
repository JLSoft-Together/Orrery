# HOST-HISTORY-WAKE

## 1. History in-process
- Phát hiện: đường mac (`VmHandleFfi.send` -> pump -> `TrustedTap.send`) dùng `TrustedTap`, không qua `TAP_ALLOWED`; `core-serve` dispatch đã trả `history.data`, `timeline.data`, `heatmap.data`, `toolstats.data` cho mọi tap. `core-vm` `MonitorState.history` đã giữ các message đó. Chỗ thiếu thật: `EntityParts` không mang history nên Swift không nhận.
- `core-http/src/tap.rs`: `TAP_ALLOWED` 8 -> 11 (`timeline.get`, `heatmap.get`, `toolstats.get`; `history.get` đã có).
- `host-core/src/monitor/entities.rs`: `HistoryParts` + `EntityParts.history` khi slice HISTORY (sessions chỉ khi `loaded`; timeline / heatmap / tool_stats). Cùng shape JSON với WS, không thêm field, không lộ raw tool args (dữ liệu từ store đã sanitize).
- `ffi-swift/src/vm_dto.rs`: `HistoryEntitiesDto`, `EntitiesDto.history`.
- Swift: `CoreEntities.history` -> `MonitorState.apply(e)` dùng `HistoryFeed.apply`.

## 2. ws_wake
- `host-core/.../service/pane_life.rs`: `WorkspaceService::wake(keys)` dispatch `WsAction::Wake`, chỉ pane `Parked`, trả key đã sang `Starting`. Facade `ws_wake`. ffi `ffi-swift/src/ws_wake.rs` (lib.rs: `mod` + `pub use`).
- Swift: `OrreryBridge/PaneWake.swift`, `AppModel.paneWake`, `AppController.startCore` gán, `AppModel+Terminal.swift` `wakePane` gắn `terminals.onWake` (chỉ khi owner bấm Enter, không gửi prompt).
- Giới hạn: mirror workspace của service nạp từ pref `ccm.workspace.panes`; mac chưa ghi pref này và `CoreRailPane` chưa có `state`, nên hôm nay `ws_wake` trả `[]` ở app mac. PTY spawn vẫn do `TerminalRegistry` mac (local un-park). Việc tiếp: mac ghi `ccm.workspace.panes` hoặc gửi pane state trong rail context.

## Test
- `cargo test -p core-http`: xanh (tap test thêm 3 lệnh + days không hợp lệ). `-p ffi-swift`: xanh (`ws_wake`). `-p host-core`: 1186 xanh (mới `history_events_reach_the_entity_parts`, `wake_moves_only_parked_panes_to_starting`); `remote::viewer_tests::watch_events_...` fail 1 lần khi chạy song song, chạy riêng xanh (flaky, không liên quan).
- clippy: `core-http`, `host-core` sạch. Lỗi có sẵn ngoài phạm vi: `core-transcript` (collapsible_match, manual_strip) và `ffi-swift/src/git_diff.rs:118` (clone slice).
- `node scripts/mac-core.mjs`: xong. `swift test --filter HistoryEntitiesTests|CoreEntitiesTests|HistoryFeedTests|TerminalWireTests`: 0 failure (HistoryEntitiesTests mới 2).
