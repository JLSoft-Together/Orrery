# mac-windows: cửa sổ + lifecycle app mac (WP-06.1)

Index kế: `mac.md`, `mac-core.md` (core / instance / quit). Report: `.planning/native-ui/wp/WP-06.1-report.md`.

| File | Vai trò |
|---|---|
| `AppShell/Windows/WindowGeometry.swift` | `PixelBounds` (px vật lý, gốc trên trái, như `appearance::Bounds` của Tauri: vị trí outer, cỡ inner), `ScreenSpec`, `WindowGeometry.toFrame` / `fromFrame` (flip y theo cao màn chính, chia scale của màn chứa cửa sổ, `on_screen` như `window.rs:158` dung sai 8, clamp vào `visibleFrame`), `WindowSpec` (main 1360x860 min 420x480, compact 440x720 min 320x360, settings 1040x760 min 560x420, key `ccm.settings.size`) |
| `AppShell/Windows/WindowBoundsStore.swift` | `WindowBoundsPort` + `DefaultsBoundsPort` (UserDefaults `ccm.mac.window.bounds.v1`, TẠM tới khi `ffi-swift` export `appearance_bounds` / `set_appearance_bounds`), `WindowBoundsKeeper` (restore / save, bỏ qua full screen + miniaturized, zoom chỉ đặt cờ `maximized`) |
| `AppShell/Windows/MainWindowController.swift` | `windowShouldClose` lưu bounds + `orderOut` + trả false (đóng = ẩn); occlusion / key / miniaturize -> `onVisibility(visible, focused)` -> `core.window`; `.fullScreenPrimary`; `onChrome` khi vào / ra full screen |
| `AppShell/Windows/CompactWindowController.swift` | 1 instance (`show()` tái dùng), đóng thật (`windowWillClose` huỷ window, `onClose`), `.fullScreenAuxiliary`. `AppController.trackCompact` đổi cờ `app.compact` (của `Router`) thành mở cửa sổ này rồi reset cờ |
| `AppShell/Windows/SettingsWindow.swift` | `NSWindow` id `settings`, cỡ nhớ qua `SettingsSize` (`WxH`, clamp min + màn) |
| `AppShell/Lifecycle/WindowPolicy.swift` | Thuần: `close(isMain:)`, `reopen(hasVisibleWindows:)` (Dock), `terminateAfterLastWindowClosed` = false, `showOnLaunch(args:)` (`--hidden`) |

## Spike M1

`NSApp.mainMenu` gán từ `MenuSpecBuilder`, mở main + compact bằng `NSHostingView`, show / hide / close, chạy runloop: menu vẫn cùng instance, cùng nội dung. Test `WindowLifecycleTests.testMenuSurvivesHostedSwiftUIWindows`. Chưa kiểm trong app chạy thật (G3).

## Chưa làm

- Bounds qua FFI Rust (`to_mac_frame`), chung file `shell-appearance.json` với Tauri: chờ `ffi-swift` export.
- Zoom UI, nền cửa sổ theo `set_background_all`, `vm.set_visible`.
