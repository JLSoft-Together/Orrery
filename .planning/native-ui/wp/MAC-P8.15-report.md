# MAC-P8.15 Jump palette (nửa mac)

## Làm được
- Jump Cmd+J dùng chung `PaletteView` / `PaletteModel` với Cmd+K nhưng khoá scope sessions (`PaletteModel.lock`): không prefix, Tab no-op, không nạp file, không scope bar.
- Nguồn: session (needs lên đầu, rồi running / done chưa xem / gần đây theo bucket core, cùng bucket sort theo `since`), worktree, project, máy (chỉ khi > 1 máy ghép).
- Fuzzy theo project, branch, tên agent (subtitle session chứa `project / branch, agent...`) qua `palette_match_text` có sẵn, gập dấu.
- Enter mở pane qua `openSession`, không chạy lệnh. Dòng page Inbox đã bỏ khỏi Jump.
- Test id `kit.input.jump`, `kit.list.jump`, `kit.row.jump.<pos>`, `kit.empty.jump`.

## File
- Mới: `apps/mac/Sources/FeaturePalette/Jump.swift`, `apps/mac/Tests/FeaturePaletteTests/JumpTests.swift` (6 test)
- Sửa: `FeaturePalette/{PaletteModel,PaletteView}.swift`, `Router/{AppModel+Palette,RootView}.swift` (AppModel.swift không đổi), `OrreryUI/Resources/Localizable.xcstrings` (+4 key `jump.*`, sửa `jump.placeholder`; file bị json-format lại gọn thành khối nhiều dòng nên diff lớn, nội dung chỉ +4 key)
- Docs: `.code_index/{mac-palette,lookup-native,_meta}.md` (2 dòng _meta cũ dời sang `archive/_meta-2026-12.md`)

## Lệch / treo
- `core-vm/src/palette/jump.rs` chưa tồn tại và không được sửa core-vm: không thêm ffi mới, logic xếp hạng dùng ffi palette có sẵn (`palette_match_text`, `palette_session_bucket`). Sắp xếp theo `since` nằm ở Swift.
- Chord Cmd+J đã có sẵn (`CommandId.jump`), `Shortcuts.swift` không đổi. Win dùng Ctrl+J.
- Chưa có snapshot `palette-jump` và E2E `palette-jump` phía mac; chưa kiểm bằng mắt.

## Test
- `node scripts/mac-core.mjs`: up to date. `swift test -j 3`: 0 failures (FeaturePaletteTests 21 test gồm 6 mới). `node scripts/index-check.mjs`: ok 138 file.
- Lần build đầu lỗi ở `AppModel+Tools.swift` (`ChangesModel.onLoaded`, agent khác), chờ rồi chạy lại là xanh.
