# mac-palette: palette Cmd+K (FeaturePalette)

Target SwiftPM `FeaturePalette` (deps OrreryUI, OrreryBridge), test `FeaturePaletteTests`. Nối vào `Router/RootView.swift` overlay `.commands` qua `AppModel.paletteModel()` (`Router/AppModel+Palette.swift`). Jump `Cmd+J` và Projects vẫn dùng `OrreryUI/Kit/CommandPalette.swift`.

| File | Việc |
|---|---|
| `PaletteKind.swift` | scope `all, sessions, files, commands, projects, prompts`; `tabs` (5 tab, thứ tự core `NEXT_SCOPES`); `split` = `parse_next_prefix` (`> @ # : ;`); `cycle` = `cycle_next_scope` (prompts hoặc ngoài tab thì idx -1) |
| `PaletteRank.swift` | `rank` (gập dấu qua `TextSearch.fold`, word start 0 / chứa trong label 1 / chỉ trong hay 2, ổn định, truy vấn có dấu thử khớp nguyên văn trước), `matchFiles` (min 2 ký tự trừ scope Files, max 50 + cờ cắt), `cap` (5 dòng / nhóm + `more`) |
| `PaletteModel.swift` | `@Observable`: `query` -> `refilter`, `rows` (item / more / file, `pos`), `PaletteCursor` bọc vòng, `handle(FieldKey)`, `activate` (dòng more đổi tab), nạp file lười qua `loadFiles` |
| `PaletteFiles.swift` | `walk(root:max:)` max 20 000 file, bỏ `.git node_modules target build ...`, không theo symlink |
| `PaletteView.swift` | surface + `KitTextField(id: palette)` + `Segmented(id: palette-scope, role: tablist)` + `KitBigList(name: palette)` + hint bar |

## Test id
`kit.input.palette`, `kit.segmented.palette-scope.<scope>` (win `kit.segment.palette-scope.<scope>`: khác kind, chờ chủ nhân chọn tên chung), `kit.row.palette.<pos>`, `kit.list.palette`, `kit.empty.palette`.

## Invariant
- Cmd+K đi qua menu bar (`MenuSpec` key equivalent) nên SwiftTerm first responder không nuốt; không cần chord riêng.
- Không có export FFI cho `core_vm::search::{palette,next,fuzzy}` trong `ffi-swift`: logic khớp / prefix / cycle viết lại bằng Swift (`PaletteRank`, `PaletteKind`). Thiếu: `search::palette::{searchable, match_text, match_files}`, `search::next::{parse_next_prefix, cycle_next_scope, scope_of_mode}`, `search::fuzzy::fuzzy_filter`.
- Mở file từ palette mới mở tab Files tại root, chưa chọn đúng file (FilesModel tạo lười theo tab).
