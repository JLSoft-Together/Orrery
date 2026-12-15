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
