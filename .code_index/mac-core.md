# mac-core: app mac chạy trên core Rust thật qua FFI (WP-06.0)

`apps/mac` gọi `OrreryCore.xcframework` (crate `ffi-swift`, UniFFI) thay WS dev. Index kế: `mac.md`, `host-core-native.md`. Report: `.planning/native-ui/wp/WP-06.0-report.md`.

## Build

- `apps/mac/Package.swift`: `binaryTarget OrreryCore` (`Frameworks/OrreryCore.xcframework`) + target `OrreryFFI` (`Sources/OrreryFFI/OrreryCore.swift` sinh, Swift 5 mode, link Security / SystemConfiguration / CoreServices / AppKit / iconv / resolv). `OrreryBridge` và `AppShell` phụ thuộc `OrreryFFI`; 2 thư mục sinh trong `.gitignore`.
- `project.yml`: `options.preGenCommand` (xcframework phải có trước khi SwiftPM nạp package), scheme `build.preActions` + `preBuildScripts` chạy `node scripts/mac-core.mjs --xcode` (stamp, lần 2 < 300 ms), `postBuildScripts` `--copy-bins` chép `orrery-core` + `orrery-bridge` debug vào `Contents/MacOS` (bỏ chép khi file đích mới hơn, `sameFile`). Scheme pre-action có `NATIVE_ARCH_ACTUAL=undefined_arch`: `parseArgs` bỏ giá trị lạ.
- Bundle id `dev.ccm.orrery.shell.dev` (không dùng `dev.ccm.orrery.shell` của Tauri dev, không dùng `dev.ccm.monitor`).
- `scripts/mac-arch-check.mjs` bỏ qua `Sources/OrreryFFI` (mã sinh).

## Luồng

| File | Vai trò |
|---|---|
| `OrreryBridge/CoreHost.swift` | `CoreEnv.defaults` (`processDefaults()` đưa vào `corePrepareEnv(inherit: true)`, không còn `setenv`) (thiếu `CCM_DATA_DIR` thì `~/Library/Application Support/ccm-native-dev`; `CCM_PORT` trống / 4317 / 4419 thì 4427), `CoreHost.prepare` / `boot` / `attach` / `shutdown` (typed throws `CoreBootError`), `CoreSlot` (actor: `wait` / `set` / `fail`), `CoreLog` |
| `OrreryBridge/CoreDerived.swift`, `VmFeed.swift` | Lượt 2: `FfiVmFeed` (`VmObserver`) gọi `vm().start` + giữ 4 `ObserveGuardFfi` (header / rail / inbox / usage) tới khi `detach`; `CoreDerived` reducer thuần (`apply(FrameDto)`: header, `rail.heads` + `rail.delta` upsert / remove / order, inbox, usage, stale, `terminalOrder`, JSON entity qua `terminalsJson(ids)` trong Task nền); `DerivedFeed` (`frames()`, `setRailContext` / `setInboxContext` / `setUsageQuery`, ghi nhớ rồi gửi lại khi attach); `SessionSource.derived`, `MonitorStore.derived` |
| `Router/CoreContexts.swift`, `AppModel+Core.swift` | build `RailContext` (1 tab / nhóm, chuỗi split row, `pane.key` = hub id từ `Ready` qua `TerminalRegistry.paneId`, nếu chưa có thì tab id), `InboxContext` (`snoozed`), `UsageQuery` (range + ngày local); `pushCoreContexts` dedupe theo chuỗi, gọi từ `refresh`, `onChange` layout / `usage.period`; `AppModel.core` giữ `CoreDerived`; `refreshInbox` đưa `CoreInboxItem` (theo terminalId) vào `InboxMachineInput.core` (câu hỏi lấp chỗ trống của thẻ waiting); `noticeTarget` cho trả lời thông báo |
| `OrreryBridge/FfiCoreSource.swift`, `CoreEntities.swift` | WP-VM-ENTITIES: `SessionSource` chỉ từ VM (`FfiVmFeed.attach(vm, entities:)`), không còn `monitorAttach` / `MonitorRelay`. `CoreEntities(frame:)` parse `FrameDto.entities` (nil khi core chưa có data: giữ state cache, vẫn `.connecting`); `EntityGate` / `CoreEntities.updates`: `stale` -> `.state(.connecting)` (giữ state cũ), hết stale -> `.live`, rồi `SourceUpdate.entities`; `MonitorState.apply(CoreEntities)` (full = thay hết, delta = thay nguyên terminal / agent, append activity cap 400, span theo terminal, `PlanLimits??` / `UsageSnapshot??` để xoá được); `MonitorStore` gửi `toolSpans.get` sau full khi live; `send` qua `VmHandleFfi.send`. `FfiVmFeed` lấy JSON terminal từ chính frame (bỏ `terminalsJson` trong Task). Test `CoreEntitiesTests` |
| `OrreryBridge/FfiChannels.swift` | `FfiChannels` (`Channels` qua `CoreHandle.ipcDispatch(page: "main", channel, argsJson)` trong `Task.detached`; `Unavailable(reason)` -> `ChannelError.from(text:)`, "not ported: " -> `.notPorted`; core fail -> `.offline`), `FfiNoticeReply` (`noticeReply`; `AppController.onReply` dùng khi core có inbox item của session, hỏng thì `HubPaneInput.reply`), `IpcReply` |
| `OrreryBridge/TerminalHub.swift` | `HubOpen` (attach own / view, shell, agent claude / codex + model), `HubEvent` (`.resized(cols, rows)`, `.marks(HubMarks)`; `ready` bỏ cols / rows)`, `HubPane`, `TerminalHub`, `HubPlan.open` (có owner thì attach; session không owner thì shell ở cwd; lệnh agent thì preset; lệnh khác thì nil = process local), `PasteText` (clean, bracketed paste không Enter), `FfiTerminalHub` (gọi FFI trong `Task.detached`) |
| `OrreryBridge/HubPaneInput.swift`, `HubMarks.swift` | `HubPaneInput` (pid -> `ownerOf` -> `sendKeys`; không còn attach view), `type(key:)`: có menu numbered và key khớp item thường (không Other / submit) thì `menuChoices` + `answerMenu`, không thì `sendKeys` (chỉ khi chủ nhân bấm), `HubAnswerSink` (1 ký tự chữ / số, chỉ local); `HubMenu`, `MenuAnswer`, `HubMarks` / `ShellMarks` (lệnh xong, bookmark, history max 200) |
| `FeatureTerminal/HubTerminalView.swift` | `TerminalView` + delegate: byte từ hub -> `feed`, phím -> `pane.input`, resize sau `ready`, `paneId` từ `ready`, `.resized` cập nhật `grid` (chỉ ghi, không ép resize SwiftTerm vì `resize` softReset + vọng lại `sizeChanged`), `.marks` vào `ShellMarks`; `TerminalRegistry.marks / gridSize / paneId / toggleBookmark`; `close` kill pane do mình spawn, detach pane đã attach (không giết agent) |
| `FeatureTerminal/TerminalRegistry.swift` | `hub` có thì tab session / shell / agent đi PTY hub của core; `codex review` vẫn process local; `isLiveHub` |
| `Router/WorkspacePaneInput.swift` | `AppModel.useHub`: paste session vào tab hub đang mở trước, không có thì `HubPaneInput` |
| `AppShell/Core/MacUi.swift`, `MacDialogs.swift` | `HostUiCallback` (confirm / pick / saveAs qua `MainHop.run` = main sync khi gọi từ thread Rust; badge, attention, clipboard, open URL chỉ http / https / mailto), `UiEffectsCallback` |
| `AppShell/Core/CoreLifecycle.swift` | `start` (nền: `CoreEnv.applyDefaults`, login shell PATH, prepare, attach, boot; lỗi -> `NSAlert` `host.portInUse` / `host.startFailed`), `requestQuit` (`.terminateLater`, `shutdown` nền rồi `reply`), `SingleInstance.handOff` (cùng bundle id đang chạy thì kích hoạt bản kia, thoát), `SessionLookup` |

## Bất biến

- Token PTY, app key, URL WS không qua FFI: endpoint nằm trong Rust (`host_core::term_hub`).
- `ORRERY_SOURCE` trống = core thật; `dev` = `DevCoreSource` (mặc định `ws://127.0.0.1:4417/ws`), `fixture` = mẫu.
- Không bao giờ dùng cổng 4317 / data dir `ccm` của app chủ nhân.
- Gõ vào pane agent chỉ khi chủ nhân bấm (paste không Enter, phím trả lời 1 ký tự).
