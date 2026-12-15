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
| `OrreryBridge/CoreHost.swift` | `CoreEnv.defaults` (thiếu `CCM_DATA_DIR` thì `~/Library/Application Support/ccm-native-dev`; `CCM_PORT` trống / 4317 / 4419 thì 4427), `CoreHost.prepare` / `boot` / `attach` / `shutdown` (typed throws `CoreBootError`), `CoreSlot` (actor: `wait` / `set` / `fail`), `CoreLog` |
| `OrreryBridge/FfiCoreSource.swift` | `SessionSource` từ `CoreHandle.monitorAttach` (snapshot + message cùng JSON với `/ws`, parse bằng `MonitorWire`); `MonitorRelay` giữ message đến trước snapshot rồi đẩy theo thứ tự; `send` qua `monitorSend` (reply resync về cùng stream); serve chưa sẵn thì backoff như `DevCoreSource` |
| `OrreryBridge/FfiChannels.swift` | `FfiChannels` (`Channels` qua `CoreHandle.ipcDispatch(page: "main", channel, argsJson)` trong `Task.detached`; `Unavailable(reason)` -> `ChannelError.from(text:)`, "not ported: " -> `.notPorted`; core fail -> `.offline`), `FfiNoticeReply` (`noticeReply`), `IpcReply` |
| `OrreryBridge/TerminalHub.swift` | `HubOpen` (attach own / view, shell, agent claude / codex + model), `HubEvent` (`.noop` cho `resized` / `marks`; `ready` bỏ cols / rows)`, `HubPane`, `TerminalHub`, `HubPlan.open` (có owner thì attach; session không owner thì shell ở cwd; lệnh agent thì preset; lệnh khác thì nil = process local), `PasteText` (clean, bracketed paste không Enter), `FfiTerminalHub` (gọi FFI trong `Task.detached`) |
| `OrreryBridge/HubPaneInput.swift` | `HubPaneInput` (session: pid -> `owners` -> attach view -> chờ ready max 3 s -> bracketed paste -> detach), `type(key:)` + `HubAnswerSink` (chỉ 1 ký tự chữ / số, chỉ máy local) |
| `FeatureTerminal/HubTerminalView.swift` | `TerminalView` + delegate: byte từ hub -> `feed`, phím -> `pane.input`, resize sau `ready`; `close` kill pane do mình spawn, detach pane đã attach (không giết agent) |
| `FeatureTerminal/TerminalRegistry.swift` | `hub` có thì tab session / shell / agent đi PTY hub của core; `codex review` vẫn process local; `isLiveHub` |
| `Router/WorkspacePaneInput.swift` | `AppModel.useHub`: paste session vào tab hub đang mở trước, không có thì `HubPaneInput` |
| `AppShell/Core/MacUi.swift`, `MacDialogs.swift` | `HostUiCallback` (confirm / pick / saveAs qua `MainHop.run` = main sync khi gọi từ thread Rust; badge, attention, clipboard, open URL chỉ http / https / mailto), `UiEffectsCallback` |
| `AppShell/Core/CoreLifecycle.swift` | `start` (nền: `CoreEnv.applyDefaults`, login shell PATH, prepare, attach, boot; lỗi -> `NSAlert` `host.portInUse` / `host.startFailed`), `requestQuit` (`.terminateLater`, `shutdown` nền rồi `reply`), `SingleInstance.handOff` (cùng bundle id đang chạy thì kích hoạt bản kia, thoát), `SessionLookup` |

## Bất biến

- Token PTY, app key, URL WS không qua FFI: endpoint nằm trong Rust (`host_core::term_hub`).
- `ORRERY_SOURCE` trống = core thật; `dev` = `DevCoreSource` (mặc định `ws://127.0.0.1:4417/ws`), `fixture` = mẫu.
- Không bao giờ dùng cổng 4317 / data dir `ccm` của app chủ nhân.
- Gõ vào pane agent chỉ khi chủ nhân bấm (paste không Enter, phím trả lời 1 ký tự).
