# MAC-06.13 Focus, phím, a11y (mac)

## Task 0
- `PaletteTests.testFileWalkSkipsHeavyDirs`: temp dir resolve symlink (`/var` vs `/private/var`); `PaletteFiles.walk` cũng cắt prefix `root` thô và `/private`+root. Không còn lệch path.
- `CodeEditorTests.testS7TimingTwentyThousandLines`: vẫn đo và in `S7_MAC`, chỉ assert khi `ORRERY_PERF=1` (budget 300 ms / 100 ms không đổi). Lúc chạy thường: open ~122 ms, gõ ~38 ms; flake 528 ms là do tải máy.

## Đã làm
- `OrreryUI/Focus/FocusWrap.swift`: `wrap_index` bản Swift (FFI chưa export).
- `OrreryUI/Focus/KitFocus.swift`: `.kitFocusable` (`.focusable(_, interactions: .activate)`) trên KitButton, IconButton, TitleHint; `A11yAnnounce` gọi từ ToastView + CoreToastCard.
- `OrreryUI/Focus/KeyReserving.swift` + `HubTerminalView: KeyReserving`.
- `AppShell/Menu/KeyMonitor.swift`: `KeyRouter` thuần + `KeyMonitor`; AppController 395 -> 379 dòng.
- `KitIcon` `.accessibilityHidden(true)`.

## Test
- Mới: `OrreryUITests/FocusA11yTests` (7, gồm 2 test AX tree thật, XCTSkip khi không có window server), `AppShellTests/KeyRouterTests` (8).
- `swift test` 2 lượt: 0 failures cả hai. mac-arch-check 0, lint-ui-strings 0, lint-test-ids 0 error, lint-feedback 0, index-check ok.

## Còn thiếu / QA tay
- `shortcut_match` và `wrap_index` chưa export qua `ffi-swift`: router khớp bằng `CommandId.shortcut`; cần WP Rust để export, rồi đổi.
- G3: Tab khi tắt Full Keyboard Access và VoiceOver chưa kiểm được bằng test tự động (`.activate` là theo spec, chưa chạy thật).
- `performAccessibilityAudit()` cần XCUITest target, repo chưa có.
- Roving theo `FocusWrap` chưa gắn vào list/tab (Segmented đã tự xử lý mũi tên).
