# Hàng đợi yêu cầu pane (MAC-N7)

MCP, phone, Telegram, link mở / đóng pane trong core; vỏ native lấy yêu cầu rồi làm thật. Report: `.planning/native-ui/wp/MAC-N7-report.md`.

## Core (`apps/core/crates/host-core/src/workspace/service/`)
- `requests.rs`: `RequestQueue` (max 64, bỏ cái cũ nhất, `seq` tăng dần), `PaneRequest` {Open, Close{confirm}, Rename, Move, Show, Wake}. `Shape::of` / `diff` so model trước và sau `pane_action` / `tick`; `emit` đẩy yêu cầu, rồi `io.changed`, rồi mới `io.reveal` (nguồn gọi `Acts::reveal`, không gọi `io.reveal` thẳng).
- `take_requests` lấy hết và xoá, chỉ khoá hàng đợi (không khoá model) nên main thread gọi được.
- `save_panes` và `wake` (vỏ gọi) không sinh yêu cầu.
- Prompt không nằm trong yêu cầu: vẫn ở `Pane.prefill`, `Acts::deliver` gõ.
- MCP đóng pane bận: `Close{confirm: true}`, `pending_close` xoá ngay để lần đóng sau không kẹt `busy`.
- Pane Parked có prefill / type_keys chờ: `wake_waiting` chuyển Starting và sinh `Wake`.
- `waking.rs` (MAC-B2): phone `ws.send`, MCP `send_to_session`, Telegram gửi 1 pane agent đang ngủ thì đánh thức rồi mới giao chữ. Chỉ giao khi có link + terminal, status idle / working, không menu, ổn định 1 s; max 45 s, quá thì bỏ chữ và báo `asleep` (pane mất: `gone`). Pane đang giữ tin (`Waking::holds`) thì `deliver` không gõ prefill. MCP không có Enter. Chỉ bật khi vỏ đã gọi `take_requests` (`takes`), nên Windows vẫn từ chối. Thread `ws-wake` 500 ms chỉ sống khi còn tin. Lệnh khác (menu, keys, compact, tail) vẫn từ chối pane parked. Telegram trả `slow` + `ask: wake-N`, `telegram.askWait` lấy kết quả thật. Test: `tests_waking.rs`.
- Nhóm: pane mở từ phone / Telegram / link (`Acts::at_focus`) gửi `tab: None`, vỏ đặt vào nhóm đang focus. Pane agent mở giữ `tab` core chọn (vỏ không gửi canvas nên thường cũng `None`).
- `mirror_carry.rs` `Tracked`: `held` (key core mở, vỏ chưa báo lại), `closing` (core đã đóng, mirror cũ còn liệt kê), `aliases` (key core -> id pty). `carry` chép prefill, openedBy... qua mỗi lần nạp lại model. Người ghi pref không qua `save_panes` thì `Tracked` xoá sạch.
- `model.rs` `link`: pty hết chạy thì Running -> Exited.
- `TermOpen::Ticket` (`term_hub.rs`): gửi `open: <ticket>` để `take_ticket` khớp, `open_session` trả `paneId`.
- Facade `ws_take_requests`; FFI `apps/core/crates/ffi-swift/src/ws_requests.rs`. Test: `tests_requests.rs`.

## JSON của `save_panes`
Thêm `seq` (batch cuối vỏ đã làm), mỗi pane có `sessionId` (id pty đang chạy), `origin` (key trước khi có pty). Thiếu `seq` = vỏ không biết hàng đợi, giữ hành vi cũ.

`active` là key của pane đang focus (không phải key nhóm: core bỏ qua key lạ rồi lấy tab đầu).

## Link và tìm trong file
- `host-core/src/links.rs`: `Open` / `Focus` chạy nối tiếp (`Line`), hộp cảnh báo ở thread riêng nên không chặn link sau. `Menu` / `Snooze` chạy riêng.
- `host-core/src/instance.rs` `all_opened`: bản thứ 2 chuyển mọi link theo thứ tự, max 10 link mới nhất, mỗi link 1 lệnh `Link` như cũ nên bản đang chạy cũ vẫn hiểu. `LinkIntake.late` đọc nốt link đến trong lúc chuyển (0,3 s) trước khi thoát.
- `core-desk/src/preview/searches.rs`: `ccm:search` nhận thêm `query.run` (id lượt tìm) và `query.cancel: true` để dừng đúng lượt đó. Thiếu `run` thì như cũ: lượt mới của cùng cửa sổ dừng lượt cũ.

## Mac
- `FeatureFiles/Model/FinderModel.swift`: mỗi lượt tìm có `run` riêng; `cancel` / `clear` / đóng tab gửi lệnh dừng cho core.
- `Router/AppModel+AgentFiles.swift`: mỗi file agent mở có tab Files riêng; file đã mở thì dùng tab đó, tab trống thì dùng luôn. Từ 8 tab Files cùng thư mục thì thay tab agent mở cũ nhất, trừ tab đang hiện hoặc đang sửa. `claimCoreKey` chuyển key core sang tab vừa dùng. Path của tab agent lưu ở `PaneTab.file` / `SavedTab.file` (đổi theo file đang đọc qua `followFile`); `reopenSavedFiles` nạp lại sau khi khôi phục layout hoặc mở lại tab đã đóng. File mất thì tab giữ nguyên, báo lỗi kèm tên + nút thử lại. Tab người dùng tự mở không lưu path.
- `apps/mac/Sources/OrreryBridge/WorkspaceRequests.swift`: kiểu Swift, `FfiPaneRequests.take`, `HubOpen.requested` / `isShell`.
- `apps/mac/Sources/Router/AppModel+WorkspaceRequests.swift`: `drainPaneRequests` (gọi khi `workspaceChanged` và lúc core sẵn sàng), `revealCorePane`, `tab(core:)`, hỏi trước khi đóng pane bận (xếp hàng nếu đang có overlay).
- `apps/mac/Sources/Router/PaneRequestDesk.swift`: `seq`, `savedWorkspace` (mirror có sessionId, origin, preset agent, tên tab).
- `apps/mac/Sources/FeatureWorkspace/Model/WorkspaceLayout+External.swift`: `openBackground`, `moveBackground` không đổi focus. `PaneTab.coreKey` là key core đặt.
- `apps/mac/Sources/FeatureTerminal/TerminalRegistry+Requests.swift`: `spawnNow` (tab nền vẫn chạy tiến trình ngay), `wakeNow`.
- `WorkspaceMirrorWriter` ghi nối tiếp, không để bản cũ ghi đè bản mới.
- Test: `apps/mac/Tests/AppShellTests/WorkspaceRequestsTests.swift`, `WorkspaceRequestsLiveTests.swift` (core + pty + MCP thật).
