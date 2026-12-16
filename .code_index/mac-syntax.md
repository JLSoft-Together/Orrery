# mac syntax + code view (WP-04.13 mac)

## FFI (`ffi-swift/src/syntax.rs`)
- `syntax_spans(lang, text, start, end) -> [SyntaxSpanDto{start,end,scope u8}]`: offset vào / ra là UTF-16 (NSString), đổi byte <-> UTF-16 bằng bảng `Offsets` (có test ký tự ngoài BMP + tiếng Việt). `scope` = vị trí trong `core_syntax::Scope::ALL` (keyword, string, number, comment, type, func, var, punct).
- `SyntaxHighlighter` (uniffi Object, `Mutex` bên trong): `new(lang)` luôn trả object, `is_supported()` false nếu ngôn ngữ lạ; `set_text`, `edit(start16, old_len16, replacement)` (false nếu ngoài biên / giữa surrogate), `highlight(start16, end16)`, `is_limited()` (quá `within_limit` thì coi như plain, trả rỗng). `syntax_within_limit(text)`, `syntax_supports(lang)`.

## Swift
- `OrreryBridge/SyntaxBridge.swift`: `SyntaxScope` (8 giá trị), `ScopedSpan`, `SyntaxBridge.{languageName(path:), withinLimit, spans}`, `IncrementalHighlighter` (bọc object FFI, dùng cho editor sau này).
- `OrreryUI/Syntax/CodeSyntax.swift`: 1 object mỗi file mở; parse 1 lần ở luồng nền, `spans(line:)` tính theo cửa sổ 128 dòng (cache max 48 block), cắt span nhiều dòng theo từng dòng, `attributed(line:text:palette:)`. `SyntaxPalette` thêm `variable` (`syn_var`) và `punct` (= well ink); Scope -> màu ở `CodeSyntax.color`, không rẽ nhánh id theme.
- `CodeLineStyle.syntax` (engine) thay tokenizer cũ cho dòng plain; diff (`ChangesDiffPane`) vẫn dùng `SyntaxHighlight` cũ.
- `Kit/CodeView.swift`: `CodeLines` (LazyVStack = ảo hoá, chỉ dòng hiện mới tô) + dòng thông báo `files.plain` khi `syntax.isLimited` + `Minimap`. `Kit/Minimap.swift`: `MinimapModel.bands` (max 240 dải), `line(atFraction:)`, `visible(top:...)` (pure), view `Canvas` + drag seek qua `scrollPosition(id:)` của `CodeLines(top:)`.
- `FeatureFiles/FilesModel.syntax` dựng cùng lúc với `lines`; `FilesView` dùng `CodeView`. Chuỗi mới: `files.plain`, `code.minimap` (en, vi).

## Editor (WP-04.13 mac editor)
- `Kit/CodeEditorLogic.swift` (thuần): `EditorIndent` (Enter giữ thụt lề tới caret, Tab = 4 space, smart Home), `UndoGrouper` (gõ liền nhau / xoá liền nhau = 1 nhóm, paste / replace / Enter = nhóm riêng, caret di chuyển tách nhóm, IME cả lần soạn = 1 nhóm, `maxGroups` 500), `HighlightWindow` (cửa sổ thấy +- 3000 UTF-16 căn theo dòng), `LineIndex` (+ `apply(old:replacement:)` cập nhật tăng dần).
- `Kit/CodeEditorTextView.swift`: `EditorTextView: NSTextView` (TextKit 1, `allowsNonContiguousLayout`) với `NSUndoManager` riêng `groupsByEvent=false` mở / đóng nhóm trong `shouldChangeText`, `undo` / `redo` ghi đè (đóng nhóm trước, cờ `applyingHistory`), `insertNewline`, `insertTab`, `moveToBeginningOfLine` / `moveToLeftEndOfLine` = smart Home.
- `Kit/CodeEditorCore.swift`: `EditorCore` giữ stack TextKit 1, là `NSTextStorageDelegate`: `didProcessEditing` -> `IncrementalHighlighter.edit` (UTF-16 khớp NSString) + `LineIndex.apply`; tô qua temporary attributes `.foregroundColor` chỉ vùng thấy + đệm (`refresh`, chạy lại khi cuộn / sửa / đổi palette); quá `syntax_within_limit` -> plain. Màu / font / caret / selection từ `Palette` + `TypeStyle.mono`.
- `Kit/CodeEditor.swift`: `CodeEditorModel` (`setText`, `text`, `caret`, `setCaret`, `seek(line:)`, `visible`, `lineCount`, `onChange`) + view `CodeEditor` (dòng `files.plain` + minimap, ẩn khi `visible.count >= lineCount`). `MinimapModel.fits` + `CodeView.hideWhenShort` ẩn minimap khi file ngắn hơn khung nhìn. Chuỗi mới `code.editor` (en, vi).
- Số đo S7 debug: xem `.planning/native-ui/wp/MAC-04.13-editor-report.md` (core Rust cũng bản debug).

## Chưa làm
- Editor chưa gắn màn nào (Files viewer vẫn read-only), chưa gutter, find / replace, wrap, Tab nhiều dòng, smart Home khi shift.
- S7 chưa đo trên core release.
- Visible range minimap của `CodeView` ước lượng từ `viewport / Size.codeRow`.
