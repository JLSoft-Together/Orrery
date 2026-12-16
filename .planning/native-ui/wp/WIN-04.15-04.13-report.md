# WIN-04.15 + WIN-04.13 (nửa win)

## Làm được
- 04.15: `Theme.elev` (`ui_base::theme::elevation::Chrome`) nạp cùng `Tokens` trong `Theme::load` bằng `Chrome::of_map` (fallback `Chrome::of`), thay field `shadow`. `ui/chrome.rs`: `box_shadow` (dy, blur, spread, color), `level_shadow`, `ring`, `hairline`, `tints`, `pane(th)` (`PaneChrome::of(shape)` + màu Hsla). Kit: `surface::shadow` / `panel` đọc `elev`; tab pill active = `tint_selected` + viền pane, hover = `tint_hover`; card và drag ghost viền hairline. Không rẽ nhánh id theme.
- 04.13: dep `core-syntax` (path). `ui/syntax/engine.rs::CodeSyntax` (Highlighter tăng dần, chỉ tính cửa sổ 128 dòng quanh dòng đang vẽ, cache; `edit()` cho editor; ngôn ngữ ngoài core-syntax rơi về lexer cũ; quá `within_limit` thì plain + dòng thông báo `files.plain` en / vi). Scope -> `SyntaxKind` (thêm `Punct`) -> `SyntaxColors` (`Var` -> `key`, `Punct` -> `punct` = well ink). Files viewer dùng `CodeSyntax`. Widget `kit/minimap.rs` (`Minimap`, `MinimapRow`, `bands` max 240, click dải để seek).
- Offset: GPUI `HighlightStyle` dùng byte UTF-8 nên không cần đổi sang UTF-16; span đổi sang tương đối từng dòng, cắt ở `\n` / `\r\n`.

## File
`apps/win/Cargo.toml`, `Cargo.lock`, `src/ui/{chrome,theme,mod}.rs`, `src/ui/kit/{surface,tab,card,drag,code,minimap,mod}.rs`, `src/ui/syntax/{engine,mod}.rs`, `src/features/files/{view,render}.rs`, `i18n/{en,vi}.json`, `tests/{chrome,theme_shape}.rs`, `.code_index/{win-kit,_meta}.md`.

## Test
- `cargo test --locked -j 3` (apps/win): 642 lib + các tests/ đều xanh (thêm `tests/chrome.rs` 5 test: 3 mức theo Chrome mọi theme, floating sâu hơn raised, tint, pane theo Shape; 8 test `CodeSyntax`; 4 test minimap). Bỏ test cũ `raised_shadow_uses_card_shadow...` (hành vi đổi).
- `cargo clippy --locked -j 3 --all-targets -- -D warnings`: sạch cho orrery-win.
- `node scripts/lint-feedback.mjs`: 4 vi phạm, đều mac, win 0. `node scripts/index-check.mjs`: ok 118 file.
- Layer-rules test: không có file riêng; `tests/arch.rs` nằm trong suite xanh.

## Lệch spec / chưa làm
- Editor đầy đủ (`kit/code_editor.rs`) chưa làm: `CodeSyntax::edit` + `Highlighter` tăng dần đã sẵn, thiếu widget editor (selection, IME, undo) trên engine text.
- Minimap chưa gắn vào Files viewer (cần range hàng đang thấy từ scroll handle của `CodeScroll`). Diff (`changes`) vẫn lexer cũ.
- `shape::card_shadow` (CSS theme cũ) không còn dùng ở Raised, hàm còn trong `ui/shape.rs`; theme cũ mất bóng riêng, dùng bóng token chung (theo spec "chỉ đọc token").
- Raised vẫn có viền hairline 1px (spec ring Raised = none) để thẻ không chìm trên nền đen galaxy.
- Chưa đo 20k dòng mở < 300 ms / gõ < 16 ms; chưa có snapshot ảnh (cổng chủ nhân).
- Cảnh báo `query_source_for_test` unused nằm trong core-syntax (agent khác đang sửa), không thuộc phạm vi.
