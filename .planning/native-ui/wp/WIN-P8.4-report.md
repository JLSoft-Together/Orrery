# WIN-P8.4 Palette (nửa Win)

## Làm được
- `filter.rs`: `rank` dùng `core_vm::search::palette::{searchable,match_text}` (gập dấu NFD / Telex, word start trước); `match_files` dùng `fuzzy_filter` (min 2 ký tự ngoài scope Files, max 50, cờ cắt). Xoá bản fuzzy tự viết và `match_files` cũ trong `vm/palette_rank.rs`.
- `scope.rs`: `split_prefix` = `parse_next_prefix`, `cycle` = `cycle_next_scope`, map `Scope` sang `NextScope`; thêm `Scope::name()`.
- `view.rs` (315 dòng) + `render.rs` mới (98 dòng): list ảo hoá `uniform_list` phẳng (`Line::Header` / `Line::Row`, cùng chiều cao `row_h`), scroll `Nearest` theo mũi tên, `select()`, `lines()`, `selected()`.
- Test id: `kit.input.palette` (combobox), `kit.segment.palette-scope.<scope>` (tab, value = số đếm), `kit.row.palette.<pos>` (option), `kit.list.palette`, `kit.empty.palette`.
- Prefix hint i18n en + vi thêm `#` file.
- Chord: đã có sẵn trong `ui/keymap.rs` (`Ctrl+K` bind `Orrery && !Terminal`, `Ctrl+Shift+K` paletteTerm mở trong terminal); thêm test xác nhận.

## File
- `apps/win/src/features/palette/{filter,scope,view,render,mod}.rs`
- `apps/win/src/vm/palette_rank.rs` (bỏ `match_files`, `FILES_MAX`)
- `apps/win/i18n/p8/{en,vi}.json` (`palette.prefixHint`)
- `apps/win/tests/palette_win.rs` (8 test GPUI)
- `.code_index/win-agent.md`, `.code_index/_meta.md`

## Test
- `cargo test --locked -j 3` trong `apps/win`: 859 passed, 1 ignored.
- `cargo clippy --locked -j 3 --all-targets -- -D warnings` (cả với `--features e2e`): sạch, chỉ còn cảnh báo rustls deprecation của host-core.
- `lint-test-ids` 0 error, `lint-feedback` 0, `lint-ui-strings` 0, `index-check` ok.
- Test mới: gập dấu "dang" khớp "Đăng", Tab / Shift+Tab đổi scope + số đếm, prefix `# @ ;`, mũi tên / Enter / Esc, 2000 dòng một list phẳng, dòng "Hiện thêm", chord theo context Terminal, Root mở palette + Enter chạy lệnh + Esc.

## Lệch / treo
- Chưa có kịch bản `agent-palette` trong `apps/e2e-native/scenarios` (nằm ngoài phạm vi, chỉ có nhóm smoke / sample): test id đã sẵn, chưa viết script Node.
- Trái / Phải đổi scope khi focus tablist (PAL-006) chưa làm: segment chưa nhận focus, Tab / Shift+Tab đang đổi scope.
- Nút xoá query (PAL-003) chưa có; `role=combobox` đã đánh dấu qua `mark`.
- Sessions chưa dùng bucket `core_vm::search::next::bucket_of` (vẫn `session_bucket` local theo status); hàng 52 px chưa áp, hàng đang cao `row_h`.
- Snapshot `palette` x 5 trạng thái chưa chụp; chưa kiểm RAM 2 000 file.
