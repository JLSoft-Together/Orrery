# MAC-04.13 (nửa mac)

Ngày 2026-12-16. Chưa commit.

## Làm được
- ffi-swift `src/syntax.rs`: `syntax_spans(lang, text, start, end)`, `syntax_within_limit`, `syntax_supports`, object `SyntaxHighlighter` (`new`, `is_supported`, `set_text`, `edit`, `highlight`, `is_limited`; `Mutex` bên trong). Offset vào / ra UTF-16, đổi byte <-> UTF-16 bằng bảng `Offsets`. `edit` trả false nếu ngoài biên hoặc giữa cặp surrogate. Quá `within_limit` thì object ở trạng thái limited (trả rỗng). `new` luôn trả object (uniffi không cho constructor trả `Option`), ngôn ngữ lạ thì `is_supported()` false.
- mac bridge `OrreryBridge/SyntaxBridge.swift`: `SyntaxScope`, `ScopedSpan`, `SyntaxBridge`, `IncrementalHighlighter`.
- `OrreryUI/Syntax/CodeSyntax.swift`: engine cho 1 file, parse 1 lần ở luồng nền, tô theo cửa sổ 128 dòng + cache 48 block, span nhiều dòng cắt theo dòng. `SyntaxPalette` thêm `variable` (`syn_var`) và `punct` (well ink), đều qua `readable` nên đạt tương phản 4.5 trên surface và well. Không rẽ nhánh id theme.
- Kit `Kit/CodeView.swift` (CodeLines ảo + dòng thông báo `files.plain` + minimap) và `Kit/Minimap.swift` (`MinimapModel` max 240 dải, click / kéo để seek qua `scrollPosition`). `CodeLines` thêm tham số `top`. `CodeLineStyle.syntax`.
- Files viewer mac: `FilesModel.syntax`, `FilesView` dùng `CodeView`. Diff (`ChangesDiffPane`) giữ tokenizer cũ.
- i18n `files.plain`, `code.minimap` (en, vi) trong `Localizable.xcstrings`.

## File
`apps/core/crates/ffi-swift/{Cargo.toml,src/lib.rs,src/syntax.rs}`, `apps/core/Cargo.lock` (1 dòng, ngoài phạm vi nhưng bắt buộc khi thêm dep `core-syntax`);
`apps/mac/Sources/OrreryBridge/SyntaxBridge.swift`, `Sources/OrreryUI/{Syntax/CodeSyntax,Kit/CodeView,Kit/Minimap,Kit/CodeLines,Kit/CodeLineRow,Theme/Palette,Theme/Palette+Tokens}.swift`, `Sources/OrreryUI/Resources/Localizable.xcstrings`, `Sources/FeatureFiles/{Model/FilesModel,Views/FilesView}.swift`;
tests `Tests/OrreryUITests/CodeSyntaxTests.swift`, `Tests/OrreryUISnapshotTests/CodeViewSnapshotTests.swift`;
`.code_index/{mac-syntax,README,lookup-native,_meta}.md` (4 dòng _meta cũ nhất dời sang `archive/_meta-2026-12.md`).

## Test
- `cargo test --locked -j 3 -p ffi-swift`: 41 lib test xanh (7 test syntax: round trip offset ngoài BMP + tiếng Việt, span cắt lại đúng theo UTF-16, cửa sổ range, ngoài giới hạn, edit tăng dần == parse đầy đủ, edit từ chối giữa surrogate / ngoài biên, thứ tự scope).
- `cargo clippy --locked -j 3 -p ffi-swift --no-deps --all-targets -D warnings`: sạch.
- `node scripts/mac-core.mjs --force`: build xcframework ok.
- `swift test` (apps/mac): toàn bộ xanh (thêm 11 test `CodeSyntaxTests`: span line-relative UTF-16, comment nhiều dòng, cửa sổ block > 0, quá ngưỡng plain, màu từ palette, map Scope -> token + tương phản, edit tăng dần, minimap bands / seek / visible, chuỗi en + vi).
- `node scripts/lint-feedback.mjs`: 0 vi phạm. `node scripts/index-check.mjs`: ok 120 file, 0 lỗi.

## Lệch spec / chưa làm
- Editor NSTextView / TextKit 2 tô tăng dần chưa làm: `IncrementalHighlighter` + `SyntaxHighlighter.edit` đã sẵn và có test, thiếu widget (selection, IME, undo).
- Minimap: hộp vùng nhìn thấy ước lượng bằng `viewport / Size.codeRow`, dòng wrap cao hơn thì hộp hơi to. Minimap hiện luôn kể cả file ngắn.
- Chưa đo S7 (20k dòng mở < 300 ms, gõ < 16 ms), chưa golden so với shiki phía mac (đã có ở core-syntax).
- `AppModel.swift` không đụng.

## Ảnh chờ duyệt (mới, không ghi đè ảnh cũ)
`apps/mac/Tests/OrreryUISnapshotTests/__Snapshots__/CodeViewSnapshotTests/`
- `testCodeViewSyntax.orrery-dark.png`, `testCodeViewSyntax.orrery-light.png`
- `testCodeViewPlainNotice.orrery-dark.png`, `testCodeViewPlainNotice.orrery-light.png`

Snapshot cũ không đổi. Ảnh tạm của con: không có (ảnh trên là reference của test).
