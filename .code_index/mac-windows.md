# mac-windows: cửa sổ + lifecycle app mac (WP-06.1)

Index kế: `mac.md`, `mac-core.md` (core / instance / quit). Report: `.planning/native-ui/wp/WP-06.1-report.md`.

| File | Vai trò |
|---|---|
| `AppShell/Windows/WindowGeometry.swift` | `PixelBounds` (px vật lý, gốc trên trái, như `appearance::Bounds` của Tauri: vị trí outer, cỡ inner), `ScreenSpec`, `WindowGeometry.toFrame` / `fromFrame` (flip y theo cao màn chính, chia scale của màn chứa cửa sổ, `on_screen` như `window.rs:158` dung sai 8, clamp vào `visibleFrame`), `WindowSpec` (main 1360x860 min 420x480, compact 440x720 min 320x360, settings 1040x760 min 560x420, key `ccm.settings.size`) |
| `AppShell/Windows/WindowBoundsStore.swift`, `CoreBoundsPort.swift` | `WindowBoundsPort`; `CoreBoundsPort(dataDir:)` đọc / ghi bounds qua FFI `appearanceBounds` / `setAppearanceBounds` (`shell-appearance.json` dùng chung Tauri), `dataDir` = `InstancePolicy.dataDir` (có trước khi core boot); file chưa có bounds thì migrate 1 lần UserDefaults `ccm.mac.window.bounds.v1` rồi xoá key; dataDir rỗng thì ở lại UserDefaults. RỦI RO: core đang chạy giữ `look` trong RAM, core save field khác (zoom...) có thể ghi đè bounds bằng giá trị lúc boot (win dùng `LookStore` + slot, mac chưa có API core tương đương). `WindowBoundsKeeper` (restore / save, bỏ qua full screen + miniaturized, zoom chỉ đặt cờ `maximized`) |
| `AppShell/Windows/MainWindowController.swift` | `windowShouldClose` lưu bounds + `orderOut` + trả false (đóng = ẩn); occlusion / key / miniaturize -> `onVisibility(visible, focused)` -> `core.window`; `.fullScreenPrimary`; `onChrome` khi vào / ra full screen |
| `AppShell/Windows/CompactWindowController.swift` | 1 instance (`show()` tái dùng), đóng thật (`windowWillClose` huỷ window, `onClose`), `.fullScreenAuxiliary`. `AppController.trackCompact` đổi cờ `app.compact` (của `Router`) thành mở cửa sổ này rồi reset cờ |
| `AppShell/Windows/SettingsWindow.swift` | `NSWindow` id `settings`, cỡ nhớ qua `SettingsSize` (`WxH`, clamp min + màn) |
| `AppShell/Lifecycle/WindowPolicy.swift` | Thuần: `close(isMain:)`, `reopen(hasVisibleWindows:)` (Dock), `terminateAfterLastWindowClosed` = false, `showOnLaunch(args:)` (`--hidden`) |

## Spike M1

`NSApp.mainMenu` gán từ `MenuSpecBuilder`, mở main + compact bằng `NSHostingView`, show / hide / close, chạy runloop: menu vẫn cùng instance, cùng nội dung. Test `WindowLifecycleTests.testMenuSurvivesHostedSwiftUIWindows`. Chưa kiểm trong app chạy thật (G3).

## Chưa làm

- Bounds qua FFI Rust (`to_mac_frame`), chung file `shell-appearance.json` với Tauri: chờ `ffi-swift` export.
- Zoom UI, nền cửa sổ theo `set_background_all`, `vm.set_visible`.

## Menu bar (WP-06.7)

| File | Vai trò |
|---|---|
| `AppShell/Menu/MenuSpec.swift` | `MenuSpec` decode `menu_spec_json`, `KeyEquivalents`, `MenuSpecBuilder.item` |
| `AppShell/Menu/MainMenu.swift` | `MainMenu.build(spec:target:)`: skeleton hệ thống (About / Hide / Quit, Edit qua responder chain, Window, Help) + section core theo id (`app file edit view go tools`) + mục Swift-only (`legacy`, bỏ phím trùng chord core); `join` bỏ separator thừa |
| `AppShell/Menu/CommandRouter.swift` | `RegistryCommands.map` (id registry -> `CommandId`: settings, palette, wsNew, wsSplitRight, wsClose, wsReopen, wsFocusMode, wsProjects, wsExplorer, wsPrompts), `CommandRouter.dispatch` (modal mở thì chặn `ws*`, đóng tab khi layout rỗng thì ẩn cửa sổ), `AppMenuState` (wsReopen enabled, wsFocusMode check) |
| `AppShell/Menu/MenuTarget.swift` | action `run` -> router; `validateMenuItem`: enabled = state && router.canHandle && không bị core tắt, đặt check |
| `AppShell/Menu/MenuController.swift` | `install()` dựng lại `mainMenu` từ `menuSpecJson`; `trackLanguage` gọi lại khi đổi locale |

Command core chưa có handler Swift (wsFind, wsRecent...) hiện disabled. Rebind phím: chưa có UI đổi, overrides đang `nil`.

## Link (WP-06.5)

| `AppShell/Links/LinkRoute.swift`, `LinkIntake.swift` | WP-06.5: `LinkRouter.route` (thuần: scheme `agent-monitor`, `open` cần `cwd` tuyệt đối max 1024 không control / `//`, preset claude / codex / deepseek / shell; `focus` cần `k`; `menu`, `snooze`; sai thì nil), `LinkQueue` (max 10, bỏ cũ nhất, `markReady` xả theo thứ tự). `LinkIntake` (`@MainActor`): `install` đăng ký `NSAppleEventManager` `kAEGetURL` ở đầu `acquireInstance` (trước `didFinishLaunching`, link mở lạnh không mất); link sai bị bỏ + log; chưa có core thì giữ, `attach` sau `CoreSlot.wait` giao qua `CoreHandle.noticeAction` (Rust `links::handle`, tự xếp hàng tới khi workspace sẵn sàng). Link lúc app khác instance do Rust `Ctl.link` xử lý, Swift chỉ `reopen`. `InstancePolicy.askQuit` = khoá i18n hộp thoại khác kênh (`instance.askQuit.*`, `action.cancel`). R1A-32 (`Links/LinkHandlerRegistrar.swift`): `LinkHandlerPolicy.shouldRegister(channel,isDev,current,own)` thuần (dev không đặt, đã là mình thì bỏ qua, stable luôn đặt, preview chỉ khi `urlForApplication(toOpen:)` nil; dev = bundle id `dev.ccm.orrery.shell` hoặc không phải `.app`), `LinkHandlerRegistrar.registerIfNeeded` gọi `setDefaultApplication(at:toOpenURLsWithScheme:)` lúc khởi động (bỏ qua chế độ snapshot), lỗi chỉ log. Test `LinkTests`, `StatusItemTests` |
