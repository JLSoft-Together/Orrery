# Hàng đợi yêu cầu pane (MAC-N7)

MCP, phone, Telegram, link mở / đóng pane trong core; vỏ native lấy yêu cầu rồi làm thật. Report: `.planning/native-ui/wp/MAC-N7-report.md`.

## Core (`apps/core/crates/host-core/src/workspace/service/`)
- `requests.rs`: `RequestQueue` (max 64, bỏ cái cũ nhất, `seq` tăng dần), `PaneRequest` {Open, Close{confirm}, Rename, Move, Show, Wake}. `Shape::of` / `diff` so model trước và sau `pane_action` / `tick`; `emit` đẩy yêu cầu, rồi `io.changed`, rồi mới `io.reveal` (nguồn gọi `Acts::reveal`, không gọi `io.reveal` thẳng).
- `take_requests` lấy hết và xoá, chỉ khoá hàng đợi (không khoá model) nên main thread gọi được.
- `save_panes` và `wake` (vỏ gọi) không sinh yêu cầu.
- Prompt không nằm trong yêu cầu: vẫn ở `Pane.prefill`, `Acts::deliver` gõ.
- MCP đóng pane bận: `Close{confirm: true}`, `pending_close` xoá ngay để lần đóng sau không kẹt `busy`.
- Pane Parked có prefill / type_keys chờ: `wake_waiting` chuyển Starting và sinh `Wake`. Phone `agent_pane`, Telegram `session_panes`, MCP `live()` vẫn từ chối pane parked.
- `mirror_carry.rs` `Tracked`: `held` (key core mở, vỏ chưa báo lại), `closing` (core đã đóng, mirror cũ còn liệt kê), `aliases` (key core -> id pty). `carry` chép prefill, openedBy... qua mỗi lần nạp lại model. Người ghi pref không qua `save_panes` thì `Tracked` xoá sạch.
- `model.rs` `link`: pty hết chạy thì Running -> Exited.
- `TermOpen::Ticket` (`term_hub.rs`): gửi `open: <ticket>` để `take_ticket` khớp, `open_session` trả `paneId`.
- Facade `ws_take_requests`; FFI `apps/core/crates/ffi-swift/src/ws_requests.rs`. Test: `tests_requests.rs`.

## JSON của `save_panes`
Thêm `seq` (batch cuối vỏ đã làm), mỗi pane có `sessionId` (id pty đang chạy), `origin` (key trước khi có pty). Thiếu `seq` = vỏ không biết hàng đợi, giữ hành vi cũ.

## Mac
- `apps/mac/Sources/OrreryBridge/WorkspaceRequests.swift`: kiểu Swift, `FfiPaneRequests.take`, `HubOpen.requested` / `isShell`.
- `apps/mac/Sources/Router/AppModel+WorkspaceRequests.swift`: `drainPaneRequests` (gọi khi `workspaceChanged` và lúc core sẵn sàng), `revealCorePane`, `tab(core:)`, hỏi trước khi đóng pane bận (xếp hàng nếu đang có overlay).
- `apps/mac/Sources/Router/PaneRequestDesk.swift`: `seq`, `savedWorkspace` (mirror có sessionId, origin, preset agent, tên tab).
- `apps/mac/Sources/FeatureWorkspace/Model/WorkspaceLayout+External.swift`: `openBackground`, `moveBackground` không đổi focus. `PaneTab.coreKey` là key core đặt.
- `apps/mac/Sources/FeatureTerminal/TerminalRegistry+Requests.swift`: `spawnNow` (tab nền vẫn chạy tiến trình ngay), `wakeNow`.
- `WorkspaceMirrorWriter` ghi nối tiếp, không để bản cũ ghi đè bản mới.
- Test: `apps/mac/Tests/AppShellTests/WorkspaceRequestsTests.swift`, `WorkspaceRequestsLiveTests.swift` (core + pty + MCP thật).
