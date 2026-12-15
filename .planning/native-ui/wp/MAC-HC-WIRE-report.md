# MAC-HC-WIRE report

## Đã làm

- `node scripts/mac-core.mjs`: xcframework + bindings mới (arm64 debug), core build sạch.
- Build đỏ duy nhất do `TermEventDto.ready` đổi thành 6 trường. Sửa `OrreryBridge/TerminalHub.swift` (`HubEvent.init`: bỏ `cols/rows`; `.resized` / `.marks` map sang `HubEvent.noop`) và `FeatureTerminal/HubTerminalView.swift` (`case .noop: break`).
- `OrreryBridge/FfiChannels.swift` mới: `FfiChannels` gọi `CoreHandle.ipcDispatch(page: "main", channel, argsJson)` trong `Task.detached` (sync, off main), lỗi `Unavailable` đi qua `ChannelError.from(text:)`; core fail thì `.offline`. `FfiNoticeReply.send` gọi `noticeReply`.
- `AppController.swift`: `MissingChannels()` thay bằng `FfiChannels(slot: core.slot)` khi chạy core thật. `MissingChannels` giữ lại cho test.
- Test mới `Tests/OrreryBridgeTests/FfiChannelsTests.swift` (4).

## Test

`xcodebuild build test`: BUILD + TEST SUCCEEDED, 350 test (346 + 4), 0 lỗi. Chưa chạy app thật nên chưa kiểm từng channel page với core.

## Còn lại

- `FfiCoreSource` vẫn dùng `monitorAttach` (còn tồn tại, chạy được); chưa chuyển sang `VmHandleFfi.observe` / `FrameDto` mới (cần giữ `ObserveGuardFfi`), nên rail / inbox / usage từ core chưa vào UI, app vẫn tự tính.
- Chưa dùng `TermHubFfi.ownerOf/sendKeys/menuChoices/answerMenu` (còn `owners` 3 s ở `HubPaneInput`), `TermPaneFfi.bookmarks`, `setRailContext` / `setInboxContext` / `setUsageQuery`, `corePrepareEnv`, `bootWith`. `HubEvent` chưa dùng `resized` / `marks`.
- `FfiNoticeReply` chưa gắn vào luồng thông báo trả lời (app còn đi `HubPaneInput`).
- Chưa kiểm các channel trang Settings / Run / Disk / AgentTools trả dữ liệu thật; cần chạy debug bundle `dev.ccm.orrery.shell.dev` (port 4427).

## Lượt 2

### Đã làm

- `FfiVmFeed` (`OrreryBridge/VmFeed.swift`): `vm().start` + giữ 4 `ObserveGuardFfi` (header, rail, inbox, usage), bỏ khi `detach`. `CoreDerived` (reducer thuần) áp `FrameDto`: header, `rail.heads` / `rail.delta`, inbox, usage, stale, `terminalOrder` / `terminalsRemoved`, JSON entity qua `terminalsJson(ids)` (Task nền, không gọi lại Rust trong callback).
- `Router/CoreContexts.swift` + `AppModel+Core.swift`: gửi `setRailContext` / `setInboxContext` / `setUsageQuery` khi layout, snooze, kỳ usage đổi (dedupe theo chuỗi). `pane.key` = hub id (từ `Ready`) để `paneKey` của inbox khớp `notice_reply`.
- Inbox: `InboxMachineInput.core` (theo terminalId), câu hỏi của core lấp thẻ waiting không có `waitingFor`.
- `TermHubFfi`: `HubPaneInput` dùng `ownerOf` + `sendKeys` (bỏ `owners` và attach view); nút trả lời menu: `menuChoices` + `answerMenu` khi key khớp item thường, ngoài ra `sendKeys`; chỉ chạy theo cú bấm.
- `HubEvent.resized` (ghi `grid`, không ép resize terminal) và `.marks` (`ShellMarks`: lệnh xong, bookmark, history max 200); `TerminalRegistry.marks / gridSize / toggleBookmark`.
- `FfiNoticeReply` nối vào `onReply` (có inbox item của session thì dùng, hỏng thì `HubPaneInput.reply`).
- `corePrepareEnv(inherit: true)` thay `setenv`.

### Chưa làm / vướng core

- `FrameDto` chỉ mang id cho agents / links, không có activity, limits, spans, favorites, snoozes, conflicts; `terminalsJson` chỉ cho terminal. Nên `FfiCoreSource` vẫn giữ `monitorAttach` làm nguồn entity cho `MonitorState`, VM feed chạy song song (không chuyển hẳn được cho tới khi core thêm các entity này).
- Rail UI (`RailTree`), Usage UI (`UsageReport`) vẫn tự tính từ `MonitorState`; `AppModel.core.railRows / usage / header` đã có dữ liệu nhưng chưa thay view.
- Chưa có UI cho bookmark / command history; `bootWith` chưa dùng (`boot` = mặc định). Rail context chưa đẩy lại ngay khi hub id đến muộn (chờ `refresh` kế).
- Chưa chạy app thật nên chưa kiểm frame / context với core sống.
