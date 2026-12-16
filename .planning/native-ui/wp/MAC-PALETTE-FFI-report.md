# MAC-PALETTE-FFI

## Làm được
- `apps/core/crates/ffi-swift/src/palette.rs` (mới) export: `palette_searchable`, `palette_match_text`, `palette_match_files`, `palette_fuzzy_filter`, `palette_parse_next_prefix`, `palette_scope_of_mode`, `palette_cycle_scope`, `palette_session_bucket` (core `bucket_of` + `BUCKET_ORDER`). DTO: `SearchableDto`, `FileHitDto` (có `index`), `FileMatchDto`, `NextPrefixDto`. Khai báo ở `lib.rs`.
- 6 test Rust trong `palette.rs`; xcframework dựng lại (debug, `mac-core.mjs --force`).
- `apps/mac/Sources/OrreryBridge/PaletteBridge.swift` (mới). `PaletteKind.split/cycle` và `PaletteRank.rank/matchFiles` gọi bridge; logic Swift trùng đã xoá (`wordStart`, `run`, tier file, parse prefix, cycle). `cap` giữ ở Swift (không có export core).
- Sessions: `PaletteItem.rank` (OrreryUI/Kit/CommandPalette.swift), `jumpItems` gán `PaletteBridge.sessionBucket`, `PaletteModel.visible` sort ổn định theo rank chỉ cho sessions (như win `view.rs:208`). Bucket idle/done = 2, stale/error = 3, needs chỉ waiting (như win).
- Mở file từ palette: `AppModel.openPaletteFile` (AppModel+Palette.swift) mở tab Files, tạo `FilesModel` ngay, `start()` rồi `open(root/path)`. Thay cho "pending path": cùng kết quả, không thêm stored property, AppModel.swift vẫn 300 dòng.
- Thêm 2 test mac (bucket order + stable ties, bucket mapping).

## Test
- `cargo test --locked -j 3 -p ffi-swift`: 47 + các test tích hợp, 0 failed. clippy `-p ffi-swift --no-deps --all-targets -D warnings`: sạch.
- `swift test -j 3` (apps/mac): 165 test, 0 failures. mac-arch-check 0, lint-ui-strings 0, lint-test-ids 0 error, lint-feedback 0, index-check ok.

## Lệch / treo
- Mở file chưa expand cây tới file đó (chỉ chọn + hiển thị trong viewer).
- Chưa kiểm tay trên app chạy thật; chưa snapshot palette.
- `.code_index/_meta.md` dời 2 dòng cũ sang archive.
