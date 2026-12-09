# ui-base::term_palette (WP-03.11)

| Việc | Nơi |
|---|---|
| `TermPalette::{from_tokens, for_theme}`, `resolve(TermColor, Role)`, `cell_colors(fg, bg, inverse)` | `term_palette/mod.rs` |
| `Rgba8` (parse `#rrggbb[aa]` / `rgb()`), contrast | `term_palette/rgba.rs` |
| `minimum_contrast(fg, bg, 4.5)`: kéo fg về trắng / đen (theo nền), nhị phân 12 bước | `term_palette/minimum.rs` |
| bảng xterm 256 (cube 16..231, xám 232..255) | `term_palette/xterm.rs` |

- Ánh xạ token theo SPEC-04 3.7; `sky_well` true thì `bg.a = 0`, so contrast dùng nền đã opaque.
- 16 màu đầu lấy palette, 16..255 bảng xterm, truecolor đi thẳng. Bold không đổi màu (caller).
- Chỗ nối: `term-core` thêm `ui-base` vào Cargo.toml rồi `pub use ui_base::term_palette as palette;` (WP-03.3 / 03.10W / 03.10M).
