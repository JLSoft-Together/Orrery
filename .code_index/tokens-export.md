# tokens-export: CSS sang `themes.json` (native UI, WP-04.1)

Đường vào: `node scripts/tokens-export.mjs` ghi `packages/mist-tokens/dist/themes.json` + `themes.schema.json`; `--check` so với đĩa (không ghi). `node scripts/tokens-verify.mjs` kiểm schema; `--cdp` so mọi token với `getComputedStyle` (Chrome headless tự mở, hoặc `--cdp-port=<port>` dùng Chrome có sẵn; `CHROME_PATH` đè đường dẫn).

## File chính

| File | Vai trò |
|---|---|
| `scripts/tokens-export.mjs` | `buildThemes` (palette next x scheme, 15 theme cũ lên khung next, `frame`, `sky`), `problems` (đủ khoá), `render` |
| `scripts/lib/css-engine.mjs` | `parseCss` (rule `:root`/`.dark`/`html` + `@layer`, bỏ `@media`), `cascade` (specificity, layer, `!important`), `makeResolver` (var lồng + fallback + color-mix) |
| `scripts/lib/css-color.mjs` | `parseColor`, `evalColorMix` (srgb, premultiplied), `lighten` (OKLCH), `toHex` |
| `scripts/lib/token-keys.mjs` | `KEYS` (230 khoá), `kindOf`, `LEGACY_OVERRIDES`, `FRAME_SPEC` (z, size), `ALIASES` |
| `scripts/lib/token-schema.mjs` | sinh `themes.schema.json` từ `KEYS` |
| `scripts/lib/cdp-probe.mjs` | client CDP không dependency (WebSocket Node >= 22) + `PAGE_PROBE` |
| `scripts/tokens-export.test.mjs` | `node --test scripts/tokens-export.test.mjs` |

## Bất biến

- Thứ tự CSS = thứ tự import `apps/web/src/main.ts` (`CSS_FILES`); palette next tính với `data-ui=next` + `data-glass=reduced` (Mist luôn solid), theme cũ tính ở ngữ cảnh classic (`data-theme=<id>`, Apple `light` / `dark` không attr).
- 22 id = 5 palette next (mist graphite mono galaxy orrery) + `random` / `custom` (kind `generated`, không có màu) + 15 theme cũ (Apple light / dark, xcode, github, solarized, islands x2, monokai, dracula, material, one-dark, console). 4 alias: nebula, aurora, dawn, console-next.
- Theme cũ: khoá cùng tên lấy từ cascade classic; ghi đè theo `LEGACY_OVERRIDES` (bg-a/b/c transparent, side = material, glass-edge = line-strong, hover, well-clear, well-dim, grid / flow-dot / edge mix với `canvas`, drawer-scrim); `accent-hi` = OKLCH L x 1.08, giữ chroma (kéo vào gamut); khoá classic không có thì lấy mặc định khung next (`tokens.css`).
- `--cdp` chỉ so khoá lấy thẳng từ classic cho theme cũ (không so khoá ghi đè / tính thêm).
- Màu xuất `#rrggbb` hoặc `#rrggbbaa`; giá trị shadow / gradient giữ chuỗi CSS, color-mix trong chuỗi đã tính thành `rgb(r g b / a)`.
- Khối `shape` (WP-04.14) chỉ cho 15 theme cũ (`legacyShape`, bắt buộc theo schema; palette next không có): `radius.{window,card,control,inner}` (`--radius-*` từ `@theme` của `style.css`, ghi đè trong khối theme; window = card), `space.{gap_shell,pane_ring_w}`, `density.{row,tab,pane_head}` (= `frame.size`), `edge.card_shadow` (đã resolve theo scheme của theme), `label.{font: sans|mono, case: none|uppercase, tracking_milli_em}`. Màu shape nằm trong scheme (`shapeColor`). `--cdp` chưa so `shape` (radius nằm trong `@theme`, không phải custom property chạy được).

## Liên kết

`.planning/native-ui/SPEC-04-design-system.md` mục 1.2, 1.4, 1.5; `.planning/native-ui/wp/WP-04.1.md`; nguồn CSS: `packages/mist-tokens/{tokens,palettes}.css`, `apps/web/src/{style,themes}.css`.

## WP-04.15 chrome
- `scripts/lib/token-chrome.mjs`: `CHROME_PCT`, `FRAME_CHROME` (`frame.elevation`, `frame.pane`), `buildChrome(scheme, name)`. `tokens-export.mjs` ghi `theme.chrome[scheme]` cho palette next + theme cũ; `problems` đòi đủ 3 elevation + 3 tint; schema `chrome` bắt buộc với kind palette / legacy. `--cdp` không so `chrome` (không có custom property tương ứng trong CSS).
