# fonts: 19 họ font native (WP-04.4)

## Đường vào
`node scripts/gen-fonts-native.mjs` (tải + subset, cần `fonttools` trong PATH hoặc `FONTTOOLS_BIN=<dir>`), `--check` (offline, chạy trong CI).

## File chính
| File | Vai trò |
|---|---|
| `scripts/gen-fonts-native.mjs` | `SOURCES` (19 họ, thứ tự = `apps/web/src/core/lib/fonts.ts`), tải TTF từ `google/fonts` commit ghim, `fonttools varLib.instancer` bỏ trục ngoài `wght`, `pyftsubset` latin + latin-ext + vietnamese, ghi `manifest.json`, `fonts.lock.json`, `LICENSES.txt`, `apps/win/src/ui/fonts_data.rs` |
| `assets/fonts/manifest.json` | catalog: id, family (tên trong bảng `name` của TTF), `variable`, `vietnamese`, `files[{file, weight[min,max], postscript}]` |
| `assets/fonts/fonts.lock.json` | pin: commit `google/fonts`, sha256 + url từng nguồn, sha256 + bytes từng output; `--check` so lại với file trong repo |
| `core-vm::fonts` | `list / entry / visible / resolve / weight_for / file_for / clamp_code_size`; thêm 4 entry system (system, consolas, menlo, courier-new); test parity id với `fonts.ts` |
| `apps/win/src/ui/fonts.rs` + `fonts_data.rs` (sinh) | `ensure_family` nạp lười từng họ vào GPUI, `select(kind, id)`, `apply_prefs` (prefs `ui_font` / `code_font`), `ui()` / `mono()` theo lựa chọn, `installed(family)` cho `HostUi::font_installed` |
| `apps/mac/Sources/OrreryUI/Fonts/{FontCatalog,FontRegistry}.swift` | đọc `manifest.json`, `CTFontManagerRegisterFontsForURLs(.process)`, `font(id:size:weight:)` (variation `wght` hoặc file tĩnh gần nhất), `codeFont(size:weight:id:)`, `uiFont` |
| `apps/mac/project.yml` | `ATSApplicationFontsPath: Fonts` + copyFiles `assets/fonts/*.ttf` + `manifest.json` vào `Resources/Fonts` (2 target) |

## Bất biến
- Nguồn TTF chỉ từ `google/fonts` ở commit ghim; đổi font = đổi `SOURCES` + chạy lại + commit lock. Không lấy nguồn khác.
- Tổng `assets/fonts/*.ttf` max 8 MB (`--check`); hiện 3.68 MB / 25 file.
- Họ `ui` phải đủ chữ Việt (`--check`). Họ `code` Fira Code và Ubuntu Mono không có chữ Việt ở upstream (`vietnamese: false`, giống web): chữ thiếu rơi về fallback.
- Family win / mac = tên trong TTF (`Inter`, không có hậu tố `Variable` như web).
- Không comment trong `fonts_data.rs`; file sinh, không sửa tay.

## R-font-1 (variable hay static)
Kết luận: **giữ variable** (1 file / họ, trục `wght` duy nhất) cho 16 họ; 3 họ upstream chỉ có static (IBM Plex Mono 400 / 500 / 600, Ubuntu Mono 400 / 700, Be Vietnam Pro 400 / 500 / 600 / 700) giữ nguyên static như web.
- mac: đã kiểm bằng test `FontRegistryTests` (CoreText): `kCTFontVariationAttribute {wght}` ra đúng giá trị min / max / 500 cho mọi họ variable; chữ Việt đủ glyph cho 9 họ ui.
- win (DirectWrite qua GPUI): **chưa kiểm được** trên máy mac (test platform GPUI không có text system thật); `FontWeight` của GPUI -> trục `wght` cần xem ở bước QA trên Windows. Phương án dự phòng định sẵn ở SPEC-04 R-font-1: sinh static instance 400 / 500 / 600 / 700 bằng `varLib.instancer` (thêm trường `static` vào `SOURCES`).

## Liên kết
`.planning/native-ui/SPEC-04-design-system.md` (WP-04.4, R-font-1, Q7), `.planning/native-ui/wp/WP-04.4-report.md`, web: `apps/web/src/core/lib/fonts.ts`, `scripts/gen-fonts.mjs`.

## mac: chọn font (WP-06.11)

`apps/mac/Sources/OrreryUI/Fonts/FontSelection.swift`: `Fonts.choices(.ui|.code)` + `Fonts.ui` / `Fonts.code` theo `ThemeStore.uiFontId` / `codeFontId` (pref `ccm.font.ui` / `ccm.font.code`, mặc định `system`). Chi tiết `mac-appearance.md`.

- Test so thứ tự catalog với `fonts.ts` nằm ở `core-vm/tests/fonts_web_parity.rs` (đọc file); `apps/core/crates/core-vm/src/fonts.rs` không còn `std::fs` (core-vm thuần, test `pure_crates_have_no_thread_or_io`).
