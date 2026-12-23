# mac: focus, phím, a11y (WP-06.13)

| File | Vai trò |
|---|---|
| `OrreryUI/Focus/FocusWrap.swift` | `FocusWrap.index(at:step:count:)`, bản Swift của `core-vm::focus::wrap_index` (FFI chưa export; khi có thì đổi sang gọi core) |
| `OrreryUI/Focus/KitFocus.swift` | `.kitFocusable(on, outline:, press:)`: ngoài dialog = `.focusable(on, interactions: .activate)` (chỉ vào vòng Tab khi "Keyboard navigation" hệ thống bật), trong `DialogCard` thành stop của `DialogRing`; dùng ở KitButton, IconButton, TitleHint, SwitchKit; `A11yAnnounce.post(parts...)` (sink thay được khi test) gọi từ `ToastView`, `CoreToastCard` |
| `OrreryUI/Focus/KeyReserving.swift` | protocol `KeyReserving` (`HubTerminalView` adopt), `KeyFocus.capturing / reserving(responder)` |
| `AppShell/Menu/KeyMonitor.swift` | `KeyRouter.decide` thuần (capture đang ghi thì pass; ⌃Tab overview; chord có trong menu thì pass cho menu; terminal giữ chord không có ⌘; modal mở thì pass; còn lại khớp `CommandId.shortcut`), `KeyMonitor` (local monitor keyDown + flagsChanged), `KeyMonitor.menuShortcuts(NSMenu)`; `AppController` chỉ giữ `KeyMonitor.make(app:)` |
| `KitIcon` | `.accessibilityHidden(true)`: icon trang trí, nhãn nằm ở control cha (`IconButton(label:)`) |

Giới hạn: `shortcut_match` chưa có trong `ffi-swift`, router khớp bằng `CommandId.shortcut` (Swift); đổi sang core khi FFI có. Tab ngoài dialog khi tắt Keyboard navigation và VoiceOver là QA tay G3.
Test: `OrreryUITests/FocusA11yTests` (AX tree thật: IconButton có nhãn, glyph ẩn; wrap; announce; KeyFocus), `AppShellTests/KeyRouterTests`.

## A11y Kit (MAC-04.12)

| File | Vai trò |
|---|---|
| `OrreryUI/Kit/A11y.swift` | `A11yText` (thuần): `tone` (nhãn Working / Waiting / Error / Done, idle / unknown / không phải status thì nil), `announces` (chỉ Error / Waiting), `statusSummary` (đếm theo mức nghiêm trọng), `timeline`, `percent`, `fold`, `count`, `region(name)` (khoá `kit.region.<name>`, thiếu khoá thì trả name), `joined`; `.toneA11y(tone?)` gắn nhãn tone lên container |
| `KitIcon(decorative:)` | mặc định ẩn; `StatusIcon` dùng `decorative: false` để nhãn trạng thái đến được VoiceOver (trước đó nhãn nằm trên view đã ẩn) |

Áp dụng: `Chip` / `Tag` (1 phần tử, nhãn = tone + chữ), `CountBadge`, `Meter` / `ProgressBar` (nhãn + %), `StatusDots` (đọc đếm status), `TimelineTrack` (nhãn + status / đang chạy / lỗi), `StatusDot` (On / Off), `Banner` / `ToastView` / `CoreToastCard` / `InlineNote` (container có nhãn tone; Banner và toast tone Error / Waiting tự announce), `ListRow` (value expanded / collapsed, action Press + Expand / Collapse vì `.combine` nuốt nút fold), `Card` (container, tone, selected), `PaneCard`, `CodeLines` (nhãn "Code"), `LogList`, `DialogCard` (nhãn = title + hint Esc), `PromptBox`, `KitTable` / `KitOutline` (nhãn vùng dịch qua `A11yText.region`; tên mới cần khoá `kit.region.<name>` en + vi).

Test: `OrreryUITests/A11yKitTests` (logic thuần, catalog en + vi, quét mọi `Canvas` trong Kit phải có nhãn hoặc ẩn, cây AX thật qua `AXProbe`, `XCTSkip` khi không có window server). E2E: `apps/e2e-native/scenarios/a11y/keyboard-only.e2e.mjs` (id `a11y-keyboard-only`, mac, G3). QA tay: `.planning/native-ui/qa/a11y.md`.

## Phím trong dialog (MAC-B3)

Nguyên nhân cũ: macOS mặc định tắt Keyboard navigation, control `.activate` không nhận focus; Tab từ NSTextField không có key view kế nên mất focus. Vòng Tab của SwiftUI không đủ (kẹt ở item đầu).

| File | Vai trò |
|---|---|
| `OrreryUI/Focus/DialogRing.swift` | `DialogRing` (mỗi `DialogCard` một cái, qua environment): stop = view neo (`DialogStopView`, `FocusingTextField`, `SubmitTextView`), thứ tự `DialogOrder` (hàng trên trước, trái sang phải), `move`, `press`; `.dialogStop(on, outline:, press:)`, `.dialogRegister($focusState)` cho control có focus riêng |
| `OrreryUI/Focus/FocusReturn.swift` | `FocusMemory` + `.kitFocusReturn()`: nhớ first responder khi lớp phủ hiện, trả lại khi đóng nếu focus rơi về window / view cha; gắn ở `DialogKeyAnchor`, `CommandPalette`, `PaletteView`. Không giữ weak ref tới NSWindow (crash khi window đang dealloc) |
| `OrreryUI/Focus/DialogKeys.swift` | `DialogKeyAnchor`: local monitor Tab / Shift+Tab / Space cho dialog trên cùng của cửa sổ; sau 0.1s nếu focus chưa ở trong card thì card nhận first responder (không vẽ ring); Esc từ anchor đóng dialog; đóng thì trả first responder cũ (field editor thì trả field) |

Bất biến: control mới trong dialog phải qua `kitFocusable` / `dialogStop` / `dialogRegister`, nếu không Tab bỏ qua. Tab trong textarea sửa được vẫn chèn tab, Shift+Tab mới ra. Đang ghi phím tắt (`KeyFocus.capturing`) thì monitor không can thiệp.

MAC-C1: stop mở menu (`opensMenu`: `KitSelect`, `KitCombobox`, `MenuField`, `KitMenuButton`) nhận thêm Return / Enter / mũi tên xuống; NSMenu lo mũi tên, Enter, Esc (`KitSelect.present` thay được trong test, `MenuSpot` giữ view neo). `ListRow` là stop qua overlay, tắt bằng `.tabStop(false)`. `SizedDialog` có ring riêng. `CommandPalette` / `PaletteView` gắn `.kitKeyLayer()` (ring rỗng) để Tab không lọt xuống dialog dưới.
Bất biến: `SceneHarness` chạy `DialogAudit` trên mọi scene, control bấm được trong dialog mà không nằm trong stop nào thì đỏ.
Test: `OrreryUITests/DialogFocusTests`, `DialogLayerTests`, `SceneSnapshotTests/DialogStopSceneTests` (`ORRERY_TAB_AUDIT=1` in số stop).
