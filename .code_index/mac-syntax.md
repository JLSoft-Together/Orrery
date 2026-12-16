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

## Chưa làm
- Editor NSTextView / TextKit 2 tô tăng dần (`IncrementalHighlighter` đã sẵn, chưa có widget).
- Số đo S7 (20k dòng mở < 300 ms, gõ < 16 ms) chưa đo.
- Visible range của minimap ước lượng từ `viewport / Size.codeRow` (dòng wrap cao hơn thì hộp hơi to).
