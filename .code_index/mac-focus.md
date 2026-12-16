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

## A11y Kit (MAC-04.12)

| File | Vai trò |
|---|---|
| `OrreryUI/Kit/A11y.swift` | `A11yText` (thuần): `tone` (nhãn Working / Waiting / Error / Done, idle / unknown / không phải status thì nil), `announces` (chỉ Error / Waiting), `statusSummary` (đếm theo mức nghiêm trọng), `timeline`, `percent`, `fold`, `count`, `region(name)` (khoá `kit.region.<name>`, thiếu khoá thì trả name), `joined`; `.toneA11y(tone?)` gắn nhãn tone lên container |
| `KitIcon(decorative:)` | mặc định ẩn; `StatusIcon` dùng `decorative: false` để nhãn trạng thái đến được VoiceOver (trước đó nhãn nằm trên view đã ẩn) |

Áp dụng: `Chip` / `Tag` (1 phần tử, nhãn = tone + chữ), `CountBadge`, `Meter` / `ProgressBar` (nhãn + %), `StatusDots` (đọc đếm status), `TimelineTrack` (nhãn + status / đang chạy / lỗi), `StatusDot` (On / Off), `Banner` / `ToastView` / `CoreToastCard` / `InlineNote` (container có nhãn tone; Banner và toast tone Error / Waiting tự announce), `ListRow` (value expanded / collapsed, action Press + Expand / Collapse vì `.combine` nuốt nút fold), `Card` (container, tone, selected), `PaneCard`, `CodeLines` (nhãn "Code"), `LogList`, `DialogCard` (nhãn = title + hint Esc), `PromptBox`, `KitTable` / `KitOutline` (nhãn vùng dịch qua `A11yText.region`; tên mới cần khoá `kit.region.<name>` en + vi).

Test: `OrreryUITests/A11yKitTests` (logic thuần, catalog en + vi, quét mọi `Canvas` trong Kit phải có nhãn hoặc ẩn, cây AX thật qua `AXProbe`, `XCTSkip` khi không có window server). E2E: `apps/e2e-native/scenarios/a11y/keyboard-only.e2e.mjs` (id `a11y-keyboard-only`, mac, G3). QA tay: `.planning/native-ui/qa/a11y.md`.
