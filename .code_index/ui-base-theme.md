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

- Golden sinh từ code TS (tsx) vào `tests/golden/{mau,custom,random,themes}.json`, lệch cho phép ±1 kênh hex.
- `tests/golden/contrast_known.json`: danh sách ô contrast trượt của theme cũ + mono light (dữ liệu CSS nguồn). Test so bằng, sửa token ở nguồn thì chạy `CONTRAST_WRITE=1 cargo test -p ui-base theme` để ghi lại.
- Custom: nền mist cùng scheme + 15 var; `side` / `surface` = material, `raised` / `control` = material-pop; `bg-image` dựng lại từ bg-a/b/c.
- Random: nền mist + `mau_vars`; `syn-*` dẫn xuất từ ansi vì well sáng.
- Dẫn xuất (`derive_tokens`): `*-soft` (alpha 0.12 / 0.14), `selection`, `line-accent`, `hover`, `fill*`, `ink-disabled`, `well-line`, `well-selection`.
- Thứ tự id: `ThemeDb::ids()` theo bảng chữ cái; thứ tự hiển thị thuộc WP-04.3.
