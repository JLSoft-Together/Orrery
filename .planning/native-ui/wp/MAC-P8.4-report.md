# MAC-P8.4 Palette (nửa mac)

## Làm được
- Target mới `FeaturePalette`: scope + prefix (`> @ # : ;`), Tab / Shift+Tab đổi scope vòng 5 tab (All, Sessions, Files, Commands, Projects), rank gập dấu tiếng Việt, file match (min 2 ký tự trừ scope Files, max 50), nhóm max 5 dòng + dòng "Hiện thêm N" đổi sang scope của nhóm, list ảo hoá `KitBigList`, phím lên / xuống / page / Enter / Cmd+Enter / Esc, Shift+Backspace quên project.
- Nối `RootView` overlay `.commands` -> `PaletteView(model: app.paletteModel())`. Jump (Cmd+J) và Projects vẫn dùng `CommandPalette` cũ.
- Chord: Cmd+K đi qua menu bar (key equivalent), SwiftTerm không nuốt; test xác nhận `CommandId.palette` = Cmd+K.
- i18n en + vi: thêm `palette.scope.files`, `palette.more`, `palette.empty`.

## File
- `apps/mac/Sources/FeaturePalette/{PaletteKind,PaletteRank,PaletteModel,PaletteFiles,PaletteView}.swift`
- `apps/mac/Tests/FeaturePaletteTests/PaletteTests.swift` (14 test)
- `apps/mac/Package.swift`, `apps/mac/project.yml` (target + test target)
- `apps/mac/Sources/Router/{AppModel+Palette,RootView}.swift` (AppModel.swift không đổi, 300 dòng)
- `apps/mac/Sources/OrreryUI/Resources/Localizable.xcstrings`
- `.code_index/mac-palette.md`, `.code_index/README.md`, `.code_index/_meta.md` (4 dòng cũ dời sang archive)

## Test
- `swift test -j 3` trong `apps/mac`: 0 failures. mac-arch-check 0, lint-ui-strings 0, lint-feedback 0, lint-test-ids 0 error. Xcframework không cần dựng lại.

## Lệch / treo
- Thiếu export FFI trong `ffi-swift` (không đụng Rust): `search::palette::{searchable, match_text, match_files}`, `search::next::{parse_next_prefix, cycle_next_scope, scope_of_mode}`, `search::fuzzy::fuzzy_filter`. Mac dùng bản Swift mỏng (`PaletteRank`, `PaletteKind`, `TextSearch.fold`); file fuzzy chỉ là tier prefix / chứa / subsequence, không điểm fuzzy của core.
- Test id lệch kind: win `kit.segment.palette-scope.<scope>`, mac `Segmented` phát `kit.segmented.palette-scope.<scope>` (đã chuẩn hoá `kit.segmented`). Chưa hack, cần chủ nhân chọn tên chung.
- Mở file từ palette mới mở tab Files tại root, chưa chọn đúng file.
- Sessions chưa xếp theo bucket `needs/running/doneUnseen/recent` (PaletteItem không mang status), hàng cao `Size.row` chưa 52.
- Chưa có snapshot `palette` (3 theme): snapshot target chỉ phụ thuộc OrreryUI, cần thêm dependency FeaturePalette; chưa tạo ảnh nào, không đụng baseline cũ.
- Chưa có kịch bản E2E `agent-palette` phía mac, chưa kiểm RAM 2 000 file.

## PAL-*
- Đạt (logic + test): 001 (Cmd+K), 004, 005, 007, 009, 010, 011 (nửa file), 013, 014, 015.
- Một phần: 003 (có nút xoá của KitTextField, chưa kiểm role combobox), 006 (Segmented có left/right khi focus), 008 (prompts là scope danh sách, Enter chạy item có sẵn), 012 (chưa bucket), 016 (KeyHint trên dòng lệnh).
- Chưa: 002 (override chord, thuộc P10).
