# ui-base::theme (WP-04.2)

Crate lá `apps/core/crates/ui-base` (serde, serde_json), không IO, không thread. Chủ duy nhất theme runtime.

| Việc | Nơi |
|---|---|
| hex / OKLCH / HSV / gamut / contrast / over / fit_contrast, parse `rgb()` + `#rrggbbaa` | `theme/color.rs` |
| palette random: `mau_generate`, `mau_vars`, `mau_checks`, PRNG `MauRng` | `theme/mau.rs` |
| theme custom: `build_custom_scheme`, parse / serialize `ccm.next.custom` v1 | `theme/custom.rs` |
| state random: `RandomPaletteState` v1, launch / reshuffle / hold / pin | `theme/random.rs` |
| nạp `packages/mist-tokens/dist/themes.json` (include_str), alias, `resolve(db, id, scheme, inputs)`, dẫn xuất soft / fill | `theme/resolve.rs` |
| `contrast_report(tokens) -> Vec<Check>` (SPEC-04 1.7) | `theme/contrast.rs` |
| `start_theme`, `toggle_target`, `variant_for`, bảng 18 id web | `theme/start.rs` |
| typed `Tokens` (119 màu `Rgba` + 13 chuỗi `Cow`), `from_map`, `color(key)`, `THEMES` 22, `VARIANTS` 28, `ALIASES` 4, `tokens(id, scheme)`, `shape(id)`, `frame::*` (WP-04.3, SINH, không sửa tay) | `theme/generated.rs` |
| `Rgba(u32)` RRGGBBAA, `parse`, `to_hex` | `theme/rgba.rs` |
| `variant_label` ("Xcode Light", "One Dark", "Galaxy") dùng chung win + ffi | `theme/label.rs` |

- Golden sinh từ code TS (tsx) vào `tests/golden/{mau,custom,random,themes}.json`, lệch cho phép ±1 kênh hex.
- Contrast: `theme_contrast_report_24_sets_pass` đòi 0 ô trượt trên 24 tập; sửa token ở CSS nguồn (themes.css, palettes.css, style.css), `well-dim` khai báo trong block theme thì exporter dùng giá trị đó thay vì mix 62%.
- Custom: nền mist cùng scheme + 15 var; `side` / `surface` = material, `raised` / `control` = material-pop; `bg-image` dựng lại từ bg-a/b/c.
- Random: nền mist + `mau_vars`; `syn-*` dẫn xuất từ ansi vì well sáng.
- Dẫn xuất (`derive_tokens`): `*-soft` (alpha 0.12 / 0.14), `selection`, `line-accent`, `hover`, `fill*`, `ink-disabled`, `well-line`, `well-selection`.
- Thứ tự id: `ThemeDb::ids()` theo bảng chữ cái; thứ tự hiển thị thuộc WP-04.3.

## WP-04.3: codegen
- `node scripts/gen-theme-native.mjs` đọc `packages/mist-tokens/dist/themes.json`, ghi 3 file (`--check` so với file đã commit, lệch thì exit 1; test `codegen_is_stable` gọi `--check`, bỏ qua nếu máy không có node). Generator không in comment.
- Khoá màu = khoá luôn là hex trên mọi tập; khoá còn lại (`bg-image`, `shadow*`, `panel-edge`, `tab-on-*`, `chip-fill`, `pane-*`, `dim-inactive`, `seg-thumb-shadow`) là chuỗi CSS. Tổng 132.
- Khoá variant: theme 2 scheme = `<id>-light|dark` (mist, graphite, mono, orrery, custom, random), còn lại = `<id>` (galaxy, 15 theme cũ). `orrery-light`, `orrery-dark`, `galaxy` giữ nguyên id cũ. Alias (nebula, aurora, dawn, console-next) và id trần ("orrery") được ffi `theme_variant_key` đổi sang khoá variant (scheme đầu tiên).
- `shape(id)`: palette next / generated trả `FRAME_SHAPE` (từ `frame::*`); 15 theme cũ trả `Shape` từ khối `shape` của `themes.json` (WP-04.14).
- `sky` (sao galaxy) chưa sinh: thuộc WP-04.5; `stars` đã có.
- ffi (`ffi-swift/src/theme.rs`): `theme_variants() -> [ThemeVariantDto]`, `theme_resolve(key, custom_json, random_json) -> TokensDto?` (custom / random đi qua `parse_custom_theme` / `parse_random_palette`), `theme_variant_key(id)`.

## WP-04.14: shape theo theme
- `theme/shape.rs`: `ShapeDef` (serde, khớp khối `shape` trong `themes.json`: radius, space, density, edge.card_shadow, label), `ShapeDef::matches(&Shape)`, `Shape::label_tracking_em()`, `Shape::is_frame()`, `shape(id)`, `has_own_shape(id)` (kind Legacy). `resolve::ThemeDef.shape: Option<ShapeDef>`.
- `generated::Shape` (Copy): 9 u16 (`radius_window|card|control|inner`, `gap_shell`, `pane_ring_w`, `row`, `tab`, `pane_head`) + `label_mono`, `label_upper`, `label_tracking_milli_em: i16`, `card_shadow: Option<&'static str>` (None = frame, dùng `tokens.shadow`). `FRAME_SHAPE` cho 5 palette next / generated / id lạ.
- Màu shape (`panel-edge`, `chrome-line`, `tab-*`, `pane-*`, `seg-*`...) đã nằm trong 132 token mỗi scheme (WP-04.1), KHÔNG nhân đôi trong `Shape`.
- `density.*` của 15 theme cũ = `frame.size` (classic không có số riêng theo theme; spec ghi "chưa kiểm số cụ thể").
- ffi: `theme_dto.rs` sinh `ShapeDto` (+ `From<&Shape>`); `theme.rs` có `theme_shape(key) -> ShapeDto` (key = variant key hoặc theme id, id lạ = frame).
- Test: `theme_generated.rs` `next_palette_uses_frame`, `legacy_theme_has_shape`, `legacy_shape_values_follow_classic_css`.
