# mac-palette: palette Cmd+K (FeaturePalette)

Target SwiftPM `FeaturePalette` (deps OrreryUI, OrreryBridge), test `FeaturePaletteTests`. Nối vào `Router/RootView.swift` overlay `.commands` qua `AppModel.paletteModel()` (`Router/AppModel+Palette.swift`). Projects vẫn dùng `OrreryUI/Kit/CommandPalette.swift`.

| File | Việc |
|---|---|
| `PaletteKind.swift` | scope `all, sessions, files, commands, projects, prompts`; `tabs` (5 tab); `split` / `cycle` gọi `PaletteBridge.parsePrefix` / `cycle` (core `parse_next_prefix`, `cycle_next_scope`) |
| `PaletteRank.swift` | `rank` / `matchFiles` gọi `PaletteBridge` (core `match_text`, `match_files`, limit 51 để biết cờ cắt, min 2 trừ scope Files, max 50); `cap` (5 dòng / nhóm + `more`) còn ở Swift |
| `PaletteModel.swift` | `@Observable`: `query` -> `refilter`, `rows` (item / more / file, `pos`), `PaletteCursor` bọc vòng, `handle(FieldKey)`, `activate` (dòng more đổi tab), nạp file lười qua `loadFiles` |
| `PaletteFiles.swift` | `walk(root:max:)` max 20 000 file, bỏ `.git node_modules target build ...`, không theo symlink |
| `PaletteView.swift` | surface + `KitTextField(id: palette)` + `Segmented(id: palette-scope, role: tablist)` + `KitBigList(name: palette)` + hint bar |

## Test id
`kit.input.palette`, `kit.segmented.palette-scope.<scope>` (win `kit.segment.palette-scope.<scope>`: khác kind, chờ chủ nhân chọn tên chung), `kit.row.palette.<pos>`, `kit.list.palette`, `kit.empty.palette`.

## Invariant
- Cmd+K đi qua menu bar (`MenuSpec` key equivalent) nên SwiftTerm first responder không nuốt; không cần chord riêng.
- FFI: `ffi-swift/src/palette.rs` export `palette_*` (DTO `SearchableDto`, `FileHitDto{index,item,score,positions}`, `FileMatchDto`, `NextPrefixDto`; scope / mode là chuỗi lowercase); Swift qua `OrreryBridge/PaletteBridge.swift`, không import `OrreryFFI` trực tiếp trong feature. Đổi Rust thì chạy `node scripts/mac-core.mjs --force`.
- Sessions: `PaletteItem.rank` = `PaletteBridge.sessionBucket(status)` (0 needs / 1 running / 2 doneUnseen / 3 recent; idle và done gửi attention "done", `needs` = chỉ waiting, như win); `PaletteModel.visible` sort ổn định theo rank chỉ cho dòng sessions.
- Mở file: `AppModel.openPaletteFile` mở tab Files, tạo `FilesModel` ngay (`filesModel(for:)`), `start()` rồi `open(root/path)`; không cần pending store.

## Jump Cmd+J (WP-08.P8.15 mac)
- `Jump.swift`: `JumpMachine / JumpProject / JumpWorktree / JumpSession` (DTO thuần, FeaturePalette không import FeatureRail), `JumpBuilder.items` ra `PaletteItem` scope `sessions`: session (rank = `sessionBucket`, trong cùng bucket sort `since` mới trước) -> worktree (rank 4, mở session đầu) -> project (5, mở session mới nhất) -> máy (6, chỉ khi > 1 máy). Subtitle session = `[máy /] project / branch, tên agent (max 3)`, nên fuzzy `match_text` khớp project / branch / agent.
- `PaletteModel.lock = .sessions` (`PaletteModel.jump(items:)`): bỏ parse prefix, Tab / Shift+Tab no-op, không nạp file; `kitName` = `jump` nên test id `kit.input.jump`, `kit.list.jump`, `kit.row.jump.<pos>`, `kit.empty.jump`. `PaletteView` ẩn scope bar, hint `jump.hint.open / move`.
- `AppModel.jumpModel()` (overlay `.jump` trong `RootView`); Enter mở pane qua `openSession`, không chạy lệnh (lệnh ở Cmd+K). Không còn dòng page Inbox trong Jump.
- Chord Cmd+J giữ `CommandId.jump` qua menu bar; win dùng Ctrl+J (`apps/win/src/app/keymap.rs`). Core-vm chưa có `palette/jump.rs`: ranking dùng `palette_match_text` + `palette_session_bucket` có sẵn, không thêm ffi.
- Test: `Tests/FeaturePaletteTests/JumpTests.swift` (6).
