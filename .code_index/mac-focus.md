# mac: focus, phím, a11y (WP-06.13)

| File | Vai trò |
|---|---|
| `OrreryUI/Focus/FocusWrap.swift` | `FocusWrap.index(at:step:count:)`, bản Swift của `core-vm::focus::wrap_index` (FFI chưa export; khi có thì đổi sang gọi core) |
| `OrreryUI/Focus/KitFocus.swift` | `.kitFocusable(_)` = `.focusable(on, interactions: .activate)` (vào vòng Tab cả khi "Keyboard navigation" hệ thống tắt; dùng ở KitButton, IconButton, TitleHint); `A11yAnnounce.post(parts...)` (sink thay được khi test) gọi từ `ToastView`, `CoreToastCard` |
| `OrreryUI/Focus/KeyReserving.swift` | protocol `KeyReserving` (`HubTerminalView` adopt), `KeyFocus.capturing / reserving(responder)` |
| `AppShell/Menu/KeyMonitor.swift` | `KeyRouter.decide` thuần (capture đang ghi thì pass; ⌃Tab overview; chord có trong menu thì pass cho menu; terminal giữ chord không có ⌘; modal mở thì pass; còn lại khớp `CommandId.shortcut`), `KeyMonitor` (local monitor keyDown + flagsChanged), `KeyMonitor.menuShortcuts(NSMenu)`; `AppController` chỉ giữ `KeyMonitor.make(app:)` |
| `KitIcon` | `.accessibilityHidden(true)`: icon trang trí, nhãn nằm ở control cha (`IconButton(label:)`) |

Giới hạn: `shortcut_match` chưa có trong `ffi-swift`, router khớp bằng `CommandId.shortcut` (Swift); đổi sang core khi FFI có. Tab khi tắt Full Keyboard Access và VoiceOver là QA tay G3.
Test: `OrreryUITests/FocusA11yTests` (AX tree thật: IconButton có nhãn, glyph ẩn; wrap; announce; KeyFocus), `AppShellTests/KeyRouterTests`.
