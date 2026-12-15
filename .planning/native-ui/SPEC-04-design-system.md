# SPEC-04: Design system native (token, font, motion, i18n, widget, focus, bàn phím)

Bản 2 (sau R1), 09/12/2026. Thuộc `PLAN-native-ui.md` (P2, P3; widget code editor P6). Token theme, tính màu và i18n runtime nằm ở crate lá **`ui-base`** (X2, SPEC-00 mục 3.1), không ở `core-vm`; highlight cú pháp ở crate **`core-syntax`** (X19). Đường dẫn Swift theo SPEC-06 mục 1.2 (X17). Quyết định gốc: `DECISIONS.md` (C2 chỉ next, C3 đủ theme, C4 bỏ lottie giữ sao tĩnh, C5 font, C9 titlebar hệ thống, C10 menu mac đầy đủ, C11 a11y cơ bản). Số liệu khảo sát: `research/R0-digest.md` mục 5, 6.

Quy ước: "chưa kiểm" = không đọc được trong repo này (API GPUI, gpui-component, SwiftUI chưa chạy thử ở rev pin). Mọi con số đếm chạy lệnh thật ngày 09/12/2026 trên `feat/new_engine_ui`.

## 0. Phát hiện cần chủ nhân biết trước khi đọc tiếp

1. **15 theme cũ chưa từng chạy trên khung next.** `apps/web/index.html:76` gọi `r.removeAttribute('data-theme')` khi `ui === 'next'`; chỉ `data-next-theme` được đặt. Theme cũ (`themes.css`, `data-theme=...`) chỉ sống ở giao diện classic. Nghĩa là yêu cầu "theme cũ áp được lên khung next" là **tính năng mới**, không phải port: cần bảng ánh xạ vai trò (mục 1.5) và chủ nhân duyệt hình dáng từng theme. Chủ nhân chốt (R3 C2): theme cũ áp **cả màu và hình** (bo góc, mật độ, khoảng cách, viền) lên khung next; token có nhóm shape theo theme (mục 1.4, 1.5), WP-04.14.
2. **Đếm "23 theme" chưa khớp code.** `index.html:48` (`var NP`) nhận 11 id palette next: `mist graphite mono galaxy orrery nebula aurora dawn console random custom`. `packages/mist-tokens/palettes.ts` có 5 palette chính (`NEXT_PALETTES`) + 4 palette legacy (`NEXT_LEGACY_PALETTES`: nebula, aurora, dawn, console) + `random` + `custom`. `lib/themes.ts` có 18 mục `THEMES`: 3 mục giữ lại (`orrery-light`, `galaxy`, `orrery-dark`, trùng palette `orrery` / `galaxy` của next) + **15 mục `legacy: true`** (Apple 2, Xcode 2, GitHub 2, Solarized 2, Islands 2, Monokai, Dracula, Material, One Dark, Console). Phép tính ra: 7 palette hiển thị mặc định (5 + random + custom) + 15 = **22**; thêm 1 (palette `console` của next, hoặc 1 mục khác) mới ra 23. Spec này làm **22 theme chọn được + 4 alias** (nebula, aurora, dawn, console-next trỏ tới mist / mist / orrery / graphite theo `CLAUDE.md` mục v108). Chủ nhân chốt (R3 C1, X26): 22 theme thật + 4 tên cũ trỏ về. Danh sách id chốt dùng cho mọi test đếm (R1B-19): palette next `mist`, `graphite`, `mono`, `orrery`, `galaxy`, `random`, `custom`; theme cũ `apple-light`, `apple-dark`, `xcode-light`, `xcode-dark`, `github-light`, `github-dark`, `solarized-light`, `solarized-dark`, `islands-light`, `islands-dark`, `monokai`, `dracula`, `material`, `one-dark`, `console` (id chính xác lấy từ `THEMES` ở `core/lib/themes.ts` khi chạy `tokens-export`, test đếm đọc từ `themes.json`, không hard-code số). "24 tập" ở mục 1.7 là số tổ hợp đã resolve (palette x scheme + theme cũ), không phải số theme.
3. **Next đang chạy solid, không blur.** `uiGeneration.ts:50` và `index.html:55` luôn trả `glass: 'reduced'`; `tokens.css:201-212` đổi mọi lớp glass thành `material`. Token alpha (`--ccm-surface: rgb(255 255 255 / 0.58)`, `--ccm-glass*`, `--ccm-glass-blur*`) **không cần port**; native lấy giá trị đã resolve theo `data-glass=reduced`.
4. **fontsource không có TTF/OTF** (`find node_modules/@fontsource-variable/inter -name '*.ttf'` = 0 file); chỉ woff2. Native phải lấy font gốc từ upstream (mục 2.2).
5. **Số liệu i18n trong R0 chỉ tính `i18n/en.ts`.** Tính cả 129 file message không phải `vi` dưới `i18n/` và `features/*/i18n/`: 3 206 dòng có `{name}`, 238 dòng có ` | ` (cả en và vi). Chiều dài thật của bài toán plural lớn hơn R0 ghi (14).

## 1. Token

### 1.1 Hiện trạng (đã kiểm)

| Thứ | Vị trí | Ghi chú |
|---|---|---|
| Token next, sáng | `packages/mist-tokens/tokens.css:1-89` | `:root[data-ui='next']`: radius, dur, ease, bg, surface, ink, accent, status, agent, well, shadow |
| Token next, tối | `tokens.css:91-146` | `.dark`, chỉ ghi đè phần khác |
| Dẫn xuất | `tokens.css:148-199` | `color-mix` cho soft / fill / line / grid; shape token (`--ccm-pane-*`, `--ccm-seg-*`, `--ccm-gap-shell` 12px) |
| Glass reduced | `tokens.css:201-212` | surface / raised / side / glass = material; control = material-pop |
| Motion | `tokens.css:12-22, 214-251` | full / reduced / off + `data-paused` |
| Palette | `palettes.css` 376 dòng | graphite 1/18, mono 35/98, orrery 161/178, nebula 195/212, aurora 229/246, dawn 263/280, console 297, galaxy 314-376 (sao). **`mist` không có khối**: nó là giá trị mặc định của `tokens.css` |
| Palette meta | `palettes.ts` 180 dòng | `NEXT_PALETTES`, `NEXT_LEGACY_PALETTES`, `nextSchemeFor` (`:163`), `isNextPaletteId` (`:155`), preview 8 màu |
| Theme cũ | `apps/web/src/themes.css` 1 289 dòng, 1 187 dòng khai báo `--ccm-*` | khối dẫn xuất `:11-49`; mỗi theme 1 khối: xcode-light `:51`, xcode-dark `:118`, monokai `:185`, dracula `:252`, solarized `:319/386`, github `:453/520`, material `:587`, one-dark `:654`, islands `:721/788`, orrery-dark `:855`, orrery-light `:951`, console `:1047`, galaxy `:1147`. Apple light / dark **không có khối**, nằm ở `style.css` `:root` / `.dark` |
| Danh sách theme | `core/lib/themes.ts` 87 dòng | `THEMES` 18 mục, `swatch`, `agents`, `pair`, `legacy` |
| Test contrast | `core/lib/themes.test.ts:100` | text 4.5:1, glyph 3:1; `:54` đủ token `#RRGGBB`; `:122` shape token |
| Custom / Random | `features/next/lib/customTheme.ts` 394 dòng, `mau.ts` 345, `randomPalette.ts` | OKLCH, gamut, fitContrast, mauGenerate seed |
| Áp trước paint | `apps/web/index.html:48-98` | set `data-ui`, `data-next-theme`, `dark`, inline var cho custom / random (`:85`, `:95`) |

Hai bộ palette không cùng "độ dày": palette next chỉ ghi ~15 biến (`CUSTOM_VAR_KEYS` ở `customTheme.ts:21-37` đúng 15: canvas, bg-a/b/c, material, material-pop, ink x3, accent, accent-ink, on-accent, accent-hi, well, glass) rồi **thừa kế** status / agent / diff từ `tokens.css`. Theme cũ ghi ~60 biến (xcode-light `themes.css:51-117`: surface, raised, control, focus, selection, well-ink, status x6, diff x3, agent x8, ansi 0..15, syn x6, cat 1..8).

### 1.2 Nguồn sự thật mới

Chốt: **JSON do script sinh ra từ CSS hiện có (1 lần), rồi JSON là nguồn**; CSS cho web sinh ngược từ JSON cho tới P12.

| Giai đoạn | Nguồn | Sinh ra |
|---|---|---|
| P2 đến hết P11 | CSS hiện có (web còn sống, vẫn sửa được) | `packages/mist-tokens/dist/themes.json` bằng `scripts/tokens-export.mjs`; commit file sinh; test `tokens-check` so CSS với JSON |
| P12 | `packages/mist-tokens/themes.src.json` (viết tay, có schema) | `themes.json` đầy đủ, Rust, Swift; không sinh CSS (treemap / sunburst, preview đã port native theo R3 C3, C9; Browser pane không dùng token) |

Lý do không đổi nguồn ngay: web phải còn chạy bản Tauri 4.2.x, sửa token ở 2 nơi là lệch. Lý do không giữ CSS làm nguồn vĩnh viễn: Rust và Swift không đọc được `color-mix` / `var()` lồng nhau.

### 1.3 Script xuất `scripts/tokens-export.mjs`

1. Parse `tokens.css`, `palettes.css`, `themes.css`, `style.css` bằng `postcss`. Với mỗi tổ hợp thật mà `index.html` đặt: `data-ui=next`, `data-glass=reduced`, `data-motion=full`, `data-next-theme=<id>` hoặc `data-theme=<id>`, `class dark`, `data-stars` on, dựng cascade theo thứ tự nguồn và độ đặc hiệu.
2. Resolve `var()` (lồng nhiều tầng) và `color-mix(in srgb, A p%, B)` kể cả alpha, `transparent`, `rgb(r g b / a)`. Viết evaluator nhỏ trong script (không phụ thuộc trình duyệt). Màu có alpha giữ nguyên `#rrggbbaa`, **không** làm phẳng, vì GPUI và SwiftUI đều vẽ chồng alpha được; chỗ cần màu đặc để tính contrast thì tính ở Rust (mục 1.7).
3. Kiểm chéo (chạy tay trên máy, C16): `scripts/tokens-verify.mjs` mở bản web dev qua CDP đã có (e2e), đặt từng theme, đọc `getComputedStyle` cho mọi token, so với JSON, lệch > 1/255 mỗi kênh thì fail.
4. Ghi `themes.json`, ghi `themes.schema.json`, in số theme / số token.
5. `--check` (cho `npm run qa`): sinh vào bộ nhớ, so với file đã commit.

Riêng galaxy: khối `palettes.css:314-358` có 3 lớp sao (`--ccm-sky` 12 chấm trong 2 tile 280x260 và 120x110; `--ccm-sky-twinkle` 7 chấm trong tile 380x340). Script bóc thành dữ liệu có cấu trúc (mục 3.5), không giữ chuỗi `radial-gradient`.

### 1.4 Schema JSON

Khoá vai trò = tên biến CSS bỏ tiền tố `--ccm-` (giữ để `ccm.next.custom` / `ccm.next.randomPalette` đã lưu, vốn là map `--ccm-*`, đọc được nguyên xi: `index.html:85, 95`).

```json
{
  "schema": 1,
  "frame": {
    "radius": { "window": 24, "card": 18, "control": 12, "inner": 8, "pill": 999 },
    "space": { "gap_shell": 12, "pane_ring_w": 2 },
    "type": {
      "2xs": { "size": 11, "line": 14 },
      "xs": { "size": 12, "line": 16 },
      "sm": { "size": 13, "line": 18 },
      "base": { "size": 14, "line": 20 },
      "lg": { "size": 16, "line": 22 },
      "xl": { "size": 20, "line": 26 }
    },
    "motion": { "instant": 80, "press": 80, "fast": 150, "base": 220, "slow": 320, "signal": 450, "stagger": 28 },
    "ease": { "standard": [0.2, 0, 0, 1], "enter": [0.22, 1, 0.36, 1], "exit": [0.4, 0, 1, 1] },
    "z": { "chrome": 10, "drawer": 20, "popover": 30, "dialog": 40, "toast": 50, "tooltip": 60 },
    "size": { "row": 32, "tab": 28, "tabstrip": 36, "pane_head": 34, "rail": 264, "rail_avatar": 56 }
  },
  "themes": {
    "mist": {
      "kind": "palette",
      "name_key": "mist.palette.mist",
      "schemes": ["light", "dark"],
      "light": { "canvas": "#eef3f6", "bg-a": "#c9ece2", "surface": "#f7fafb", "ink": "#1b2a33", "...": "..." },
      "dark": { "canvas": "#0f171d", "...": "..." }
    },
    "xcode-light": {
      "kind": "legacy",
      "name": "Xcode",
      "pair": "xcode-dark",
      "schemes": ["light"],
      "shape": {
        "radius": { "window": 12, "card": 12, "control": 8, "inner": 6 },
        "space": { "gap_shell": 8, "pane_ring_w": 2 },
        "density": { "row": 28, "tab": 26, "pane_head": 30 },
        "edge": { "panel_edge": "line", "card_shadow": "shadow", "chrome_line": "line" },
        "label": { "font": "ui", "case": "none", "tracking": 0 }
      },
      "light": { "...": "..." }
    },
    "galaxy": { "kind": "palette", "schemes": ["dark"], "stars": true, "dark": { "...": "..." } }
  },
  "aliases": { "nebula": "mist", "aurora": "mist", "dawn": "orrery", "console-next": "graphite" }
}
```

Giá trị `frame.type`, `z`, `size` ở trên là **chỗ điền thang đo**; bản đầu của script chỉ điền được phần có trong CSS (`--text-2xs` 11px/14px ở `tokens.css:3-4`, radius `:6-10`, dur / ease `:12-22`). Phần còn lại lấy từ `style.css` (`@theme`) và inventory `ui-inventory/00-SUMMARY.md` mục 1 (rail 264, tab strip 36, pane head 34, row 32); chưa kiểm đủ `style.css` 2 095 dòng, WP-04.1 làm nốt.

**Nhóm vai trò** (mỗi theme x scheme phải có đủ; thiếu thì script báo lỗi, không đoán):

| Nhóm | Khoá |
|---|---|
| Nền | `canvas`, `bg-a`, `bg-b`, `bg-c`, `bg-image` (`none` hoặc 3 glow), `side`, `surface`, `raised`, `control`, `material`, `material-pop`, `glass-edge` |
| Ink | `ink`, `ink-muted`, `ink-faint`, `ink-disabled`, `line`, `line-strong`, `hover`, `fill`, `fill-strong` |
| Accent | `accent`, `accent-ink`, `accent-hi`, `on-accent`, `accent-soft`, `focus`, `selection`, `line-accent` |
| Status 6 + soft | `working`, `waiting`, `idle`, `done`, `error`, `stale`, `working-soft`, `waiting-soft`, `error-soft`, `done-soft` |
| Phụ | `warning`, `warning-soft`, `favorite`, `peer`, `peer-soft` |
| Diff | `diff-add`, `diff-del`, `diff-mod` + `-soft` + `-well` (add / del / mod) |
| Agent | `agent-claude`, `agent-claude-ink`, `agent-codex`, `agent-shell-mark`, `agent-deepseek`, `agent-browser`, `agent-file` |
| Well (terminal, code) | `well`, `well-clear`, `well-ink`, `well-dim`, `well-selection`, `well-line` |
| ANSI + syntax | `ansi-0..15`, `syn-keyword/string/number/comment/type/func/var` |
| Category / model | `cat-1..8`, `model-1..8` (model xoay từ cat: `COLOR-SYSTEM.md` bảng vai trò) |
| Bóng | `shadow`, `shadow-control`, `shadow-pop`, `shadow-accent`, `scrim`, `drawer-scrim` |
| Shape theo theme (R3 C2) | Khối `shape` riêng mỗi theme: `radius` (window, card, control, inner), `space` (`gap_shell`, `pane_ring_w`), `density` (row, tab, pane_head), `edge` (`panel-edge`, `card-shadow`, `chrome-line`), `label` (`label-font`, `label-case`, `label-tracking`); màu shape trong scheme: `panel-bg`, `chrome-fill`, `tab-on-bg`, `tab-on-bar`, `tab-on-shadow`, `tab-rail`, `chip-fill`, `pane-ring`, `pane-bar`, `pane-head-tint`, `dim-inactive`, `seg-*`. Palette next không có khối `shape` thì lấy `frame` (khung next) |
| Sao | `sky`: `{ "enabled": true, "tiles": [...] }` chỉ galaxy |

### 1.5 Ánh xạ 15 theme cũ lên vai trò next

Nguyên tắc (chủ nhân chốt R3 C2, thay đề xuất cũ "chỉ áp màu"): **theme cũ áp cả màu và hình** lên khung next: bo góc, mật độ, khoảng cách, viền, bóng card, kiểu tab / pane ring, kiểu nhãn (Console giữ nhãn mono chữ hoa của v91). Component vẫn **không rẽ nhánh theo id theme** (`COLOR-SYSTEM.md`): mọi component đọc token `shape` của theme đang chọn, theme next đọc `frame`. Nguồn hình dáng: CSS classic (bảng hình dưới). Chi phí: QA 15 theme x các màn chính, bù bằng snapshot mỗi theme cũ (WP-04.14).

Bảng "token next lấy từ đâu" cho theme cũ `T`:

| Token next | Lấy từ biến cũ | Thiếu thì tính |
|---|---|---|
| `canvas` | `T.canvas` | |
| `bg-a/b/c`, `bg-image` | không có | `transparent`, `none` (giống `mono`, `palettes.css:35-40`) |
| `surface` (panel) | `T.surface` | |
| `side`, `material` (chrome: rail, header, tab strip) | `T.material` (= `T.raised`, `themes.css:20`); galaxy ghi đè `#000000` (`themes.css:1157`) | |
| `material-pop` (menu, popover, dialog) | `T.material-pop` (= `T.raised`, `themes.css:21`) | |
| `raised`, `control` | `T.raised`, `T.control` | |
| `glass-edge` | `T.line-strong` | |
| `ink`, `ink-muted`, `ink-faint` | cùng tên | |
| `ink-disabled`, `line`, `line-strong`, `fill`, `fill-strong` | khối dẫn xuất `themes.css:11-17` | ink 32%, ink 12%, ink 22%, ink-muted 14%, ink-muted 24% |
| `hover` | không có | `mix(ink, transparent, 6%)` (`tokens.css:50`) |
| `accent`, `accent-ink`, `on-accent`, `focus`, `selection` | cùng tên | |
| `accent-hi` | không có | sáng thêm 8% OKLCH L, giữ chroma (dùng cho nút primary, tĩnh) |
| `accent-soft` | `themes.css:22` 10% sáng, `:41` 16% tối | |
| status x6, `warning`, `favorite`, `peer`, `diff-*`, `agent-*`, `cat-*` | cùng tên | |
| `*-soft`, `diff-*-soft`, `peer-soft` | khối dẫn xuất `themes.css:23-48` | |
| `diff-*-well` | `T.ansi-2`, `T.ansi-1`, `T.ansi-4` (`themes.css:27, 28, 31`) | |
| `well`, `well-ink`, `well-selection` | cùng tên | |
| `well-clear` | `T.well` (glass reduced) | |
| `well-dim` | không có | `mix(well-ink 62%, well)`, chạy lại test 4.5:1 |
| `well-line` | `themes.css:20` | well-ink 10% |
| `ansi-*`, `syn-*`, `model-*` | cùng tên; thiếu `syn-var` = `well-ink` | |
| `shadow*`, `scrim` | khối Apple sáng / tối của `style.css` (ghi ở `themes.css:1-7`) | chưa kiểm số cụ thể, WP-04.1 chép |
| `grid`, `flow-dot`, `edge` | `themes.css:33-35` | mix với `surface` (khác next: mix với `canvas`; chọn `canvas` cho thống nhất khung next) |
| Màu shape (`panel-bg`, `panel-edge`, `chrome-line`, `chrome-fill`, `tab-on-*`, `tab-rail`, `chip-fill`, `pane-ring`, `pane-bar`, `pane-head-tint`, `dim-inactive`, `seg-*`) | khối classic của `T`: `style.css` `:root` / `.dark` (`:275-287` vùng shape) rồi ghi đè của khối `T` trong `themes.css` (vd. console `:1117-1144`) | thiếu thì giá trị khung next `tokens.css:170-199` |

Theme 1 scheme (monokai, dracula, material, one-dark, console, galaxy) giữ `schemes: ["dark"]`; nút đổi sáng / tối dùng `pair` (`themes.ts` `toggleTarget`), không `pair` thì về Orrery cùng scheme như hôm nay.

Bảng hình (khối `shape` của theme cũ `T`, R3 C2):

| Khoá `shape` | Lấy từ CSS classic | Ghi chú |
|---|---|---|
| `radius.card`, `radius.control`, `radius.inner` | `--radius-card`, `--radius-control`, `--radius-inner`: `style.css:95-97` (mặc định classic 12 / 8 / 6), ghi đè trong khối `T` của `themes.css` (vd. console `:1117` card 6px; orrery-dark `:923`, orrery-light `:1019`, galaxy `:1215` card 10px) | `radius.window` = `radius.card` khi classic không khai báo |
| `space.gap_shell` | `--ccm-gap-shell`: `style.css:287` (8px), ghi đè `themes.css` (console `:1144` 6px) | |
| `space.pane_ring_w` | `--ccm-pane-ring-w` (classic) | thiếu thì `frame.space.pane_ring_w` |
| `density.row`, `density.tab`, `density.pane_head` | chiều cao hàng / tab / pane head của classic (`style.css` `@theme` và class density) | WP-04.14 bước 1 đo từ CSS; chưa kiểm số cụ thể |
| `edge.*`, `label.*` | `--ccm-panel-edge`, `--ccm-card-shadow`, `--ccm-chrome-line`, `--ccm-label-font`, `--ccm-label-case`, `--ccm-label-tracking`: `style.css:275-287`, ghi đè trong khối `T` | Console: `label.case = uppercase`, font mono |

Bảng màu và bảng hình là **đặc tả cho script** (`tokens-export.mjs --legacy-on-next`), không viết tay 15 khối. Test: mọi theme x scheme qua mục 1.7; hình dáng: snapshot mỗi theme cũ (WP-04.14).

### 1.6 Palette `random` và `custom`

Port sang Rust `ui-base::theme`, 4 file: `color.rs` (hex / RGB / OKLCH / HSV, gamut, `contrast`, `over`, `fit_contrast`), `mau.rs` (`mauGenerate`, `mau_checks`, `mau_vars`, PRNG `mauRng`), `custom.rs` (`build_custom_scheme`, parse / serialize `CUSTOM_THEME_VERSION = 1`, `CUSTOM_RECENT_MAX = 8`), `random.rs` (`RandomPaletteState` v1, `RANDOM_PINS_MAX = 6`, launch / reshuffle / hold / pin).

- Hàm cần port, đã kiểm có trong code: `customTheme.ts` `rgbToOklch :85`, `toGamut :115`, `oklchToRgb :128`, `luminance :135`, `contrast :140`, `over :147`, `fitContrast :153`, `buildCustomScheme :252`, `buildCustomTheme :329`, `parseCustomTheme :354`; `mau.ts` `mauOklchToHex :118`, `mauRng :150`, `mauAllowedHues :165`, `mauChecks :218`, `mauGenerate :240`, `mauVars :265`.
- Số học: JS dùng `f64`, Rust dùng `f64`; `Math.cbrt` / `Math.pow` có thể lệch 1 ulp so với `f64::cbrt` / `powf`. Chốt: test golden cho phép lệch ±1 mỗi kênh hex, **và** mọi kiểm contrast chạy lại ở Rust trên giá trị Rust. Không cần seed cho ra đúng hex như web, vì palette đã sinh được lưu cả `css` lẫn `upcomingCss` (`index.html:88`), native đọc lại map đó, chỉ sinh mới khi chủ nhân bấm "Trộn lại".
- Đầu ra: `HashMap<VarKey, Hex>` 15 khoá (`custom`) hoặc `mauVars` (`random`) chồng lên bộ `mist` cùng scheme, rồi **tính lại** các token dẫn xuất theo mục 1.7 (`accent-soft`, `*-soft`, `well-line`...), vì web để CSS tự `color-mix` còn native không có CSS.
- Lưu: khoá `ccm.next.custom`, `ccm.next.randomPalette` nằm trong prefs store (P1); giữ nguyên JSON để bản Tauri và native đọc chung.
- Test golden: xuất từ vitest `customTheme.test.ts` (9 296 byte) và `mau.test.ts` (6 979 byte): bộ seed cố định (0, 1, 42, 0xffffffff, 100 seed ngẫu nhiên) x 2 scheme, ghi `{ seed, scheme, tokens }` ra `ui-base/tests/golden/mau.json`; test Rust đọc cùng file.

### 1.7 Test contrast (port `themes.test.ts`)

`ui-base::theme::contrast_report(tokens) -> Vec<Check>` dùng đúng bảng của `mau.ts:206-232` làm gốc, mở rộng cho theme cũ theo `COLOR-SYSTEM.md` quy tắc 9:

- Text 4.5:1 trên `canvas`, `side`, `surface`, `raised`: `ink`, `ink-muted`, `ink-faint`, `accent-ink`, `working`, `waiting`, `idle`, `done`, `error`, `diff-add`, `diff-del`.
- Chữ trên `*-soft` (soft chồng lên `surface`): 4.5:1.
- `on-accent` trên `accent`: 4.5:1. `ink` trên `control`: 4.5:1.
- Glyph 3:1 trên `surface`: `accent`, `agent-claude`, `agent-codex`, `agent-shell-mark`.
- Well 4.5:1: `well-ink`, `well-dim`, `ansi-1..6`, `ansi-9..14`, `syn-*`.

Test chạy trên **mọi theme x scheme của `themes.json`** (24 tập đã resolve: mist, graphite, mono, orrery mỗi cái 2 scheme + galaxy 1 scheme = 9, cộng 15 theme cũ) và trên 100 seed random. "24 tập resolved" là **đơn vị test contrast / ảnh swatch**, khác "22 theme chọn được + 4 alias" (đơn vị đếm theme của SPEC-09 mục 1.1, G2); spec khác nhắc số theme thì dùng 22 + 4, không dùng 23 hay 24 (R2B-17). Theme cũ nào trượt khi áp lên khung next thì **chỉnh trong `themes.src.json`**, không nới ngưỡng (`themes.ts` comment: giá trị đã chỉnh để qua 4.5:1 trên surface và raised; khung next dùng thêm `side` và `well-dim` nên có khả năng trượt vài ô).

### 1.8 Sinh Rust và Swift

| Đầu ra | File sinh | Nội dung |
|---|---|---|
| Rust | `apps/core/crates/ui-base/src/theme/generated.rs` | `struct Tokens { canvas: Rgba, ... }` (trường sinh từ schema), `struct Shape { radius, space, density, edge, label }`, `static THEMES: [ThemeDef; N]`, `fn tokens(id, scheme) -> &'static Tokens`, `fn shape(id) -> &'static Shape` (palette next trả `frame`), `Rgba(u32)` const |
| Rust (adapter) | `apps/win/src/ui/theme.rs` (viết tay) | `Tokens` sang `gpui::Rgba` / `Hsla`, sang `gpui_component::theme::ThemeColor` (tên trường chưa kiểm ở rev pin); đặt `cx.set_global(ActiveTheme)` |
| Swift | `apps/mac/Sources/OrreryUI/Theme/TokensDTO.swift` | `struct TokensDTO` (record UniFFI) sinh bởi UniFFI; `Tokens+Color.swift` sinh thêm: `extension TokensDTO { var canvasColor: Color }` |
| Swift (env) | `ThemeStore.swift` (viết tay) | `@Observable ThemeStore`, `Environment(\.tokens)` |

Chọn **không dùng Asset Catalog** cho mọi theme (22 + custom / random sinh lúc chạy): Asset Catalog chỉ có biến thể sáng / tối của 1 bộ; custom và random sinh lúc chạy; mỗi lần đổi theme phải đi qua Rust (resolve + dẫn xuất) nên Swift nhận `TokensDTO` qua UniFFI (`theme_resolve(id, scheme, custom) -> TokensDTO`), dựng `Color(.sRGB, red:green:blue:opacity:)`. Ngoại lệ dùng Asset Catalog: `AccentColor` và icon app (hệ thống đọc trước khi chạy code).

Đổi theme: Rust `ThemeStore::set(id, scheme)` đẩy `Arc<Tokens>`; GPUI `cx.notify()` toàn window; SwiftUI đổi `ThemeStore.tokens` và `Environment` kích hoạt vẽ lại. Mục tiêu đo ở G2: đổi theme < 100 ms, không nháy trắng (chưa đo).

Scheme theo OS: bản web đọc `prefers-color-scheme` khi chưa lưu (`themes.ts` `defaultTheme`, `startTheme`). Native: Windows `UISettings` (`UIColorType.Background`), macOS `NSApp.effectiveAppearance`; logic chọn id vẫn là `start_theme()` thuần trong `ui-base::theme` (port `startTheme`, `toggleTarget`, `variantFor`) có golden từ `themes.test.ts:140-195`.

## 2. Font

### 2.1 Danh sách (đã kiểm `core/lib/fonts.ts:23-51`, `scripts/gen-fonts.mjs:12-32`, `package.json:35-53`)

**19 họ bundle**: 10 code + 9 UI.

| Loại | Họ (family trong `fonts.ts`) | Trục / kiểu |
|---|---|---|
| Code | Cascadia Code Variable, JetBrains Mono Variable, Google Sans Code Variable, Fira Code Variable, Source Code Pro Variable, Roboto Mono Variable, Geist Mono Variable, Inconsolata Variable | variable `wght` |
| Code | IBM Plex Mono (400, 500, 600), Ubuntu Mono (400, 700) | static |
| UI | Google Sans Flex Variable, Inter Variable, Roboto Variable, IBM Plex Sans Variable, Source Sans 3 Variable, Manrope Variable, Noto Sans Variable, Open Sans Variable | variable `wght` |
| UI | Be Vietnam Pro (400, 500, 600, 700) | static |
| Hệ thống (không bundle) | System (SF Pro / Segoe UI Variable), Consolas (win), Menlo (mac), Courier New | `source: 'system'` |

Chỉ đứng thẳng (upright), không italic (`gen-fonts.mjs` đầu file). Giấy phép OFL, text ở `apps/web/public/fonts-LICENSES.txt` (11,6 KB), phải đi kèm app (màn About / Licenses).

Stack hệ thống hôm nay: sans `-apple-system, BlinkMacSystemFont, 'SF Pro Text', 'Segoe UI Variable Text', 'Segoe UI', system-ui` và mono `ui-monospace, 'SF Mono', 'Cascadia Mono', Menlo, Consolas, monospace` (`fonts.ts:20-21`). Terminal thêm Nerd Font người dùng cài (`fonts.ts:76`).

### 2.2 Định dạng và nguồn

- woff2 không nạp được vào DirectWrite (GPUI Windows) lẫn CoreText: native cần **TTF** (hoặc OTF). Variable font TTF dùng được, nhưng chọn weight qua trục `wght` ở GPUI chưa kiểm (xem 2.5).
- Nguồn: fontsource chỉ có woff2/woff, nên lấy **TTF gốc upstream** (Google Fonts, repo của từng hãng), ghim hash trong `assets/fonts/fonts.lock.json` (url, sha256, phiên bản, giấy phép). Không giải nén lại woff2 đã subset: GSUB / GPOS thường bị cắt, ligature của code font hỏng.
- Subset: `pyftsubset` (fonttools) với `unicodes` = hợp 3 `unicode-range` đang có trong `fonts.css` (latin `U+0000-00FF,U+0131,U+0152-0153,...`; latin-ext `U+0100-02BA,...`; vietnamese `U+0102-0103,U+0110-0111,U+0128-0129,U+0168-0169,U+01A0-01A1,U+01AF-01B0,U+0300-0301,...,U+1EA0-1EF9,U+20AB`). **Native gộp 3 subset thành 1 file mỗi họ** (không cần `unicode-range`). Giữ feature `kern, liga, calt, ccmp, locl, mark, mkmk, tnum, zero, ss01..ss09` (code font cần `calt`/`liga`; tiếng Việt cần `ccmp`, `mark`, `mkmk` để dấu xếp đúng).
- Script: mở rộng `scripts/gen-fonts.mjs` (hoặc `scripts/gen-fonts-native.mjs` gọi `pyftsubset`) sinh `assets/fonts/<id>.ttf` + `assets/fonts/manifest.json` (`id`, `family`, `kind`, `file`, `weights`, `variable`, `license`). `manifest.json` thay `FONTS` trong `gen-fonts.mjs` và `CODE_FONTS` / `UI_FONTS` trong `fonts.ts` làm nguồn: id giữ nguyên (`inter`, `jetbrains-mono`...) để pref đã lưu đọc được.

### 2.3 Dung lượng (ước lượng, chưa đo TTF)

- Đã đo: woff2 hiện bundle (3 subset, 19 họ, đứng thẳng) = **1 964 KB** (`du` trên `node_modules/@fontsource*`).
- Ước lượng TTF subset: woff2 nén brotli khoảng 2,5 đến 3 lần nhỏ hơn TTF cùng nội dung, nên **~5 đến 6 MB** cho 19 họ (variable lớn hơn static). Chốt đo thật ở WP-04.4; ngưỡng chấp nhận: ≤ 8 MB trong installer.
- Chi phí RAM: chỉ nạp font **đang chọn** (UI + code, thường 2 file, ~0,5 MB) cộng font dự phòng; họ khác nạp lúc người dùng chọn trong Settings.

### 2.4 Nạp font

| | Windows (GPUI) | macOS |
|---|---|---|
| Cách | `cx.text_system().add_fonts(vec![Cow::Borrowed(bytes)])` (theo API giao trong nhiệm vụ; chưa kiểm chữ ký ở rev pin) | `ATSApplicationFontsPath = Fonts` trong `Info.plist` (đăng ký cả thư mục `Resources/Fonts`, phạm vi process); font chọn riêng đăng ký lại bằng `CTFontManagerRegisterFontsForURL(url, .process, nil)` khi chọn lúc chạy |
| Nguồn byte | `include_bytes!` cho font mặc định (system fallback nhỏ); còn lại đọc từ thư mục `fonts/` cạnh exe, nạp lười | `Orrery.app/Contents/Resources/Fonts/*.ttf` |
| Đăng ký | một lần cho họ đang chọn; đổi font thì nạp họ mới rồi `cx.notify()` | `CTFontManagerRegisterFontsForURL` rồi cập nhật `Font.custom(family, size:)` |
| Fallback | `font_fallbacks` của GPUI (chưa kiểm) = Segoe UI Variable Text, Segoe UI, Segoe UI Emoji; mono: Cascadia Mono, Consolas | SF / `Font.system` mặc định; mono: SF Mono, Menlo |

### 2.5 Chọn font, fallback, rủi ro

- Pref: `ccm.font.ui`, `ccm.font.code` (id) và cỡ code `CODE_SIZE_MIN 10`, `CODE_SIZE_MAX 24`, mặc định 13 (`fonts.ts:53-58`), clamp bằng hàm `clampCodeSize` (port sang `core-vm::fonts`). Tên key pref chưa kiểm trong store settings (file `features/settings/stores/settings.ts` không có ở đường dẫn dự kiến); ghi vào WP-04.4.
- Danh sách theo nền tảng: `visibleFonts(kind, platform)` (`fonts.ts:82`), Consolas chỉ Win, Menlo chỉ mac. `isInstalled` (`fonts.ts:91`) đo bằng canvas; native hỏi hệ điều hành: Windows `IDWriteFontCollection::FindFamilyName`, macOS `CTFontManagerCopyAvailableFontFamilyNames`. Hàm `HostUi::font_installed(family) -> bool` đã thêm ở SPEC-01 mục 4.1 (R1A-31).
- Terminal Windows: vẽ glyph từng ô, thiếu glyph (Nerd Font private-use) phải thử danh sách `NERD_FONTS` (`fonts.ts:76`) rồi mới tới font hệ thống: trách nhiệm `SPEC-03`, token ở đây chỉ cấp stack.
- Rủi ro R-font-1: **weight của variable font**. DirectWrite chọn instance theo `wght` được; GPUI có truyền `FontWeight` thành trục hay không **chưa kiểm**; CoreText + SwiftUI `.weight()` trên font variable tuỳ font (cần tên PostScript đúng). Phương án dự phòng định sẵn: sinh **static instance** 400 / 500 / 600 / 700 bằng `fonttools varLib.instancer`, mỗi họ ~4 file, tăng dung lượng ~2x. Spike nhỏ ở WP-04.4 chạy cả 19 họ, in ảnh so với web.
- Rủi ro R-font-2: GPUI phải render đúng tiếng Việt xếp dấu (Be Vietnam Pro, Inter) qua DirectWrite shaping: kiểm cùng spike IME S3.

## 3. Motion

### 3.1 Token (đã kiểm `tokens.css:12-22, 214-251`)

| Token | Full | Reduced | Off |
|---|---|---|---|
| `instant`, `press` | 80 ms | 0 | 0 |
| `fast` | 150 ms | 100 ms | 0 |
| `base` | 220 ms | 120 ms | 0 |
| `slow` | 320 ms | 150 ms | 0 |
| `signal` | 450 ms | 0 | 0 |
| `motion-shift` / `motion-scale` | 8 px / 0,98 | 0 px / 1 | 0 px / 1 |
| `stagger` | 28 ms (theo `ui-inventory/07-motion.md` A0; chưa kiểm trong `style.css`) | 0 | 0 |

Easing: `standard cubic-bezier(0.2, 0, 0, 1)`, `enter (0.22, 1, 0.36, 1)`, `exit (0.4, 0, 1, 1)` (`tokens.css:18-20`). Bản classic còn `--ease-spring` (overshoot); **native không port** (next không dùng).

### 3.2 Cài đặt Full / Reduced / Off theo OS

- Pref `ccm.next.motion` (`uiGeneration.ts` `NEXT_KEYS.motion`), giá trị `full | reduced | off`. Mặc định khi chưa đặt: `effectiveMotion(null, prefersReduced)` (`uiGeneration.ts:34-36`) = `reduced` nếu OS yêu cầu giảm chuyển động, ngược lại `full`. Port nguyên hàm sang `core-vm::motion::effective(stored, os_reduced)`.
- Đọc OS: Windows `UISettings.AnimationsEnabled` (hoặc `SystemParametersInfo(SPI_GETCLIENTAREAANIMATION)`), macOS `NSWorkspace.shared.accessibilityDisplayShouldReduceMotion` (thông báo `accessibilityDisplayOptionsDidChangeNotification`). Native có **reactive** (web `reducedMotion()` đọc `matchMedia` mỗi lần gọi, không reactive: `motion.ts:3-9`).
- `core-vm::motion::MotionPrefs { mode, os_reduced }`, hàm `dur(token) -> Duration`, `shift()`, `scale()`; bảng ở mục 3.1 là hằng trong code, test so với `themes.json` `frame.motion`.

### 3.3 Quy tắc (từ `COLOR-SYSTEM.md`, `docs/visual-style.md`, `07-motion.md`)

1. Chỉ animate `transform` và `opacity` (và màu nền / viền khi reduced). **Không** animate layout (width, height, position), không blur.
2. Vào chậm hơn ra: enter dùng `enter`, exit dùng `exit` và ngắn hơn (list: vào 220 ms, ra 150 ms: `motion.ts:48, 56`).
3. Max loop: `ccm-breathe` chỉ 3 vòng rồi dừng (07-motion A2). Mọi animation lặp vô hạn phải có điều kiện dừng; không vòng lặp nào chạy khi không có thứ đang chờ.
4. Dừng khi cửa sổ ẩn hoặc thu nhỏ: web đặt `data-paused` (`tokens.css:245-251`). Native: không yêu cầu frame mới khi `window.is_hidden`; GPUI chỉ vẽ khi có thay đổi nên chỉ cần **không khởi tạo animation mới** và huỷ animation đang chạy (cách GPUI báo cửa sổ bị che: chưa kiểm). Mục tiêu C15: CPU khi ẩn < 1% một nhân.
5. Reduced = bỏ dịch chuyển, giữ fade ngắn; Off = tức thời, kể cả spinner chuyển thành chấm tĩnh + chữ.
6. Spinner (`animate-spin` ở `CompactView.vue:183,209`, `DeviceConnectBar.vue:161-183`, `DeviceEmulators.vue:61,96` không có `motion-reduce`, theo 07-motion A1) là lỗi cũ; native: widget `Spinner` tự đọc `MotionPrefs`.

### 3.4 Cài đặt ở GPUI và SwiftUI

| | GPUI | SwiftUI |
|---|---|---|
| API | `AnimationExt::with_animation(id, Animation::new(dur).with_easing(f), \|el, t\| el.opacity(t))` (chưa kiểm ở rev pin) | `withAnimation(.timingCurve(0.22, 1, 0.36, 1, duration: 0.22))`, `.transition(.opacity.combined(with: .offset(y: -6)))` |
| Easing tuỳ biến | GPUI chỉ có hàm dựng sẵn; dùng `core-vm::motion::cubic_bezier(x1, y1, x2, y2) -> impl Fn(f32) -> f32` (Newton, 8 vòng) | `UnitCurve.bezier` hoặc `.timingCurve` |
| Reduced / Off | `MotionPrefs::dur()` trả 0 thì bỏ `with_animation` hoàn toàn | `Transaction.animation = nil` qua `.transaction { }`; `@Environment(\.accessibilityReduceMotion)` chỉ là **mặc định** cho `ThemeStore.motion`, app setting thắng |
| Lặp có giới hạn | `Animation::repeat()` + đếm lần ở model (3 vòng) | `phaseAnimator` hoặc `keyframeAnimator` với `repeatCount` |
| Stagger | `delay = i * 28 ms` cộng vào `Animation` theo chỉ số, max 450 ms (`bootNodeDelay` `motion.ts:86` đang `cap = 450`) | `.animation(.default.delay(...))` |
| ZoomHud (R1C S8) | chip "Zoom N%" hiện 1 200 ms sau Ctrl+wheel / Ctrl+Plus / Ctrl+Minus (`apps/web/src/app/components/ZoomHud.vue:15`), fade `fast`; widget `Kit::ZoomHud`, P3 | cùng hành vi; đọc `core-vm::zoom` |

### 3.5 Thay lottie (C4)

Bản web dùng `lottie-web` ở đúng 3 chỗ (`rg -l lottie`: `LottieArt.vue:49-59`, assets `apps/web/src/assets/art/07-radar-scan.json` 2,7 KB, `08-check-pop.json` 1,4 KB, `09-notification-bell.json` 2,0 KB):

| Chỗ dùng | Hôm nay | Thay bằng |
|---|---|---|
| `UsageView.vue:114` `radar-scan` loop, `size-10` | vòng radar quay khi quét usage | widget `Spinner` (cung 270 độ quay 1,2 s `linear`, `transform: rotate`), dừng khi quét xong; Off/Reduced: chấm tĩnh + chữ "Đang quét" |
| `SettingsMenu.vue:300` `notification-bell` (khi `ringing`) | chuông rung | icon chuông lắc 3 nhịp ±12 độ trong `signal` 450 ms, **1 lần**, bỏ khi Reduced / Off |
| `FavoritesList.vue:430, 434` `check-pop` | dấu tick nảy | icon tick: scale 0,6 đến 1 + fade `base` 220 ms, 1 lần |

Xoá `LottieArt.vue`, 3 file JSON và dependency `lottie-web` ở P12. Minh hoạ SVG tĩnh (`assets/art/*.svg`, 11 file `01` đến `14`) vẫn cần: GPUI `svg()` chỉ vẽ mặt nạ 1 màu (chưa kiểm), nên nhóm này đi theo `core-vm::art`: rasterize bằng `resvg` lúc chạy, thay màu theo theme (cam agent-claude, ink), cache theo (tên, scheme, accent, kích thước); SwiftUI dùng cùng bitmap qua UniFFI hoặc `Image(nsImage:)` từ PDF/SVG tự chuyển. Chi tiết art để `SPEC-08`.

### 3.6 Nền sao Galaxy tĩnh

Giữ: `galaxy` (chỉ tối), `ccm.stars` bật / tắt, `ccm.starsPanels` (sao xuyên qua panel và terminal well). **Bỏ**: twinkle, sao băng, `ccm.starsFx` (3 giá trị off / twinkle / meteors). Lớp "twinkle" (7 sao lớn, tile 380x340, `palettes.css:349-357`) vẽ **tĩnh** ở độ mờ cố định 0,6 (giá trị chọn giữa 1 và 0,04 của keyframe; chủ nhân duyệt, Q3).

- Vẽ 1 lần mỗi (tile, scale factor): tile A 280x260 (7 chấm), tile B 120x110 (5 chấm), tile C 380x340 (7 chấm) thành RGBA ~0,3 MB (A, 1x) đến ~1,2 MB (2x). Chấm bán kính 0,5 đến 0,7 px có alpha 0,4 đến 0,85 và màu trắng / xanh nhạt `rgb(190 210 255)` / vàng nhạt `rgb(255 238 200)`, đúng số ở `palettes.css:332-343`.
- Hiển thị: lát (tile) bằng N quad `paint_image` ở lớp nền cửa sổ, dưới mọi panel. 4K (3840x2160) cần ~126 quad cho A, mỗi lớp khác tương đương: không cần texture cỡ cửa sổ (sẽ 33 MB ở 4K). Resize chỉ tính lại số quad. SwiftUI: `Canvas` vẽ tile `CGImage` đã cache, `.drawingGroup()` không dùng; hoặc `NSColor(patternImage:)` cho `NSView` nền.
- `starsPanels` bật: panel và `well` đặt nền alpha 0 (web: `--ccm-panel-bg: canvas`, `--ccm-well: canvas`, `palettes.css:1281-1289` kiểu "fixed attachment"); native vẽ nền cửa sổ chung nên sao tự thẳng hàng. Terminal renderer phải hỗ trợ ô nền mặc định alpha 0 (ghi `SPEC-03`).
- Dừng khi ẩn: không có animation nên không cần; cửa sổ ẩn không vẽ lại. Tắt sao: bỏ lớp, `well` về màu đặc.

## 4. i18n

### 4.1 Hiện trạng (đã kiểm)

- vue-i18n `createI18n({ legacy: false, fallbackLocale: 'en', messages: { en, vi } })` (`i18n/index.ts:20-25`); mặc định `vi` ngoài test (`:7`); khoá `ccm.locale` (`:11`).
- **8 452 khoá mỗi locale** (`rg -c "" i18n/__snapshots__/keys.{en,vi}.txt` = 8 452 và 8 452); snapshot `keys.snapshot.test.ts` so khoá đã sort.
- 129 file message non-`vi` (`en.ts` 1 448 dòng + module `features/*/i18n/*.ts` gộp bằng import ở đầu `en.ts:1-40+`), 149 file dưới các thư mục `i18n`. Cây lồng nhau, khoá phẳng `a.b.c` (`leaves()` trong `keys.snapshot.test.ts:6-8`).
- Cú pháp dùng: `{name}` (3 206 dòng), plural `|` (238 dòng), literal ký tự đặc biệt qua `{'@'}` (7 file; quy ước ở `messages.test.ts:16-17`), linked message `@:` **0**, rich text: 14 file `.vue` dùng `v-html` và 1 file dùng `i18n-t` (chưa kiểm nguồn HTML từng chỗ; 8 dòng message có `<tag>` đều là placeholder văn bản như `<tên>`, không phải HTML).
- Plural 2 dạng `singular | plural` hoặc 3 dạng `zero | one | many` (vd `devices-v113.ts:4`: "No devices | 1 device. ... | {n} devices. ..."; `context-v72.ts:24`: `'{n} line | {n} lines'`). Vi: hai dạng giống nhau (`context-v72.ts:84`).
- Test sẵn: parity khoá (snapshot), biên dịch từng message (`messages.test.ts:14-27`), cấm U+00B7 và U+2014 (`noDots.test.ts:11`).

### 4.2 Pipeline

```
en.ts / vi.ts + features/*/i18n/*.ts
      | scripts/i18n-export.mjs   (vite-node, flatten như leaves())
      v
apps/core/crates/ui-base/i18n/{en,vi}.json   (phẳng: "a.b.c": "chuỗi")
apps/core/crates/ui-base/i18n/extra/{en,vi}.json   (khoá host.*, mục 4.6)
      | include_str! + serde_json
      v
ui-base::i18n::Catalog { en, vi }   (HashMap<Box<str>, Message>, Message đã parse sẵn)
      |-- GPUI: t!("key", name = value)
      '-- Swift: UniFFI i18n_t(key, args) bọc bằng L10n.t(...)
```

- Parse message 1 lần lúc nạp (không parse mỗi lần gọi): `Message { forms: Vec<Vec<Part>> }`, `Part = Text | Arg(name) | Literal`. Cú pháp hỗ trợ: `{name}`, `{'x'}` literal, `|` tách dạng. Không hỗ trợ linked `@:` (0 chỗ dùng); script **fail** nếu gặp cú pháp ngoài bộ này, để không mất lặng.
- Chọn dạng plural theo thuật toán mặc định của vue-i18n v9 (cần xác nhận trên phiên bản đang ghim bằng golden): 2 dạng thì `n = 0 -> dạng 2`, `n = 1 -> dạng 1`, `n > 1 -> dạng 2`; 3 dạng thì `0 -> 1`, `1 -> 2`, `>= 2 -> 3`. Tham số `n` hoặc `count`; nếu message không có `{n}` mà có plural thì lấy từ tham số `plural`. Golden: xuất `t(key, args, plural)` với plural 0, 1, 2, 5 cho **mọi** khoá có `|` ra `ui-base/tests/golden/i18n-plural.json`.
- Fallback: thiếu ở `vi` thì thử `en`, rồi trả về chính khoá (và ghi log 1 lần); debug build: panic cho test.
- Đổi locale lúc chạy: `Catalog::set_locale`, GPUI đẩy global rồi `notify`; Swift `@Observable L10n.locale`, view đọc `L10n.t` nên tự vẽ lại.
- Ngày giờ / số: chưa kiểm web có dùng `n()` / `d()` của vue-i18n hay `Intl` trực tiếp; nếu có thì cần `core-vm::format` (số, thời lượng "2h 5m": các khoá `dur.hm` đã nằm trong message). Q4.

### 4.3 So sánh 2 phương án cho Swift

| Tiêu chí | A. Swift gọi Rust qua UniFFI | B. Sinh String Catalog `.xcstrings` |
|---|---|---|
| Nguồn | 1 nguồn, cùng parser, cùng plural với Rust / GPUI | 2 formatter (Rust cho chuỗi sinh ở `core-vm`, Swift cho UI): dễ lệch |
| Tương thích cú pháp | `{name}` giữ nguyên | đổi `{name}` sang `%1$@`, phải ghi thứ tự đối số; plural `|` đổi sang CLDR variations (vi chỉ có `other`) |
| Công cụ Apple | không dùng `Text(LocalizedStringKey)`; cần wrapper | `Text("key")` tự tra, có hỗ trợ Xcode |
| Chi phí mỗi lần gọi | qua FFI (~µs, chưa đo); giải: cache `[String: String]` theo locale phía Swift cho khoá không có tham số | không |
| 8 452 khoá | JSON ~1 MB | `.xcstrings` rất lớn, trình soạn Xcode chậm với hàng nghìn khoá (chưa đo) |
| Test | 1 test parity + golden | thêm test chuyển đổi 2 chiều |
| Chuỗi cho hệ điều hành (`Info.plist`) | cần sinh thêm | tự nhiên |

**Chọn A.** Lý do chính: 1 nguồn và test duy nhất; tránh hỏng plural / interpolation do chuyển cú pháp. Bù đắp: sinh `InfoPlist.strings` cho `en.lproj` và `vi.lproj` từ 5 đến 8 khoá `host.plist.*` (usage description camera, microphone, Apple Events, ...), và hộp thoại update dùng chuỗi Catalog (mac giữ updater tự viết, không Sparkle, R3 C18). SwiftUI dùng `Text(verbatim: L10n.t("..."))`; truy cập `accessibilityLabel` cũng qua `L10n`.

### 4.4 Test

1. **Parity khoá**: `ui-base` test đọc `en.json` và `vi.json`, tập khoá bằng nhau và bằng 8 452 (cập nhật cùng snapshot). Khoá thêm mới phải có ở cả hai.
2. **Message biên dịch**: mọi message qua parser Rust không lỗi (thay `messages.test.ts`).
3. **Placeholder khớp**: tập `{name}` của `vi` bằng của `en` cho từng khoá (kiểm hôm nay chưa có test này; có khả năng phát hiện lỗi dịch thật).
4. **Không còn chuỗi cứng**: `scripts/lint-ui-strings.mjs` quét `apps/win/src/**/*.rs` và `apps/mac/Sources/**/*.swift`. Rust: cấm literal trong `label(`, `.child("`, `Tooltip::new("`, `text("` chứa chữ cái; chỉ nhận `t!("khoá")`. Swift: cấm `Text("`, `Button("`, `Label("`, `.help("`, `.accessibilityLabel("`, `Toggle("`, `.navigationTitle("` với literal (chỉ `L10n.t`). Allowlist file `lint-ui-strings.allow` (tên riêng như "Orrery", tên font, `Native Full` v.v. theo GLOSSARY mục 4). Test thứ hai: mọi `t!("...")` và `L10n.t("...")` tìm được bằng regex phải có trong `keys.json` (bắt lỗi gõ sai khoá mà không bắt buộc sinh 8 452 hằng, giữ thời gian biên dịch thấp).
5. **GLOSSARY**: port `noDots.test.ts` (U+00B7 và U+2014 cấm ở cả en lẫn vi) sang Rust; thêm bước `node ~/.claude/jin/scripts/glossary.mjs check <vi.json> --all` (script đã có theo `GLOSSARY.md`) liệt kê từ đã bỏ theo bảng GLOSSARY, chạy khi `npm run qa` thấy `i18n/*.ts` đổi. Quy tắc UI: không dùng U+00B7 làm dấu ngăn, dùng `,` `;` `/` `-` (GLOSSARY mục chung, ghi nhận 20/11).
6. **Golden plural** như 4.2.
7. **Mọi khoá có chủ** (X25, R1C S10): `ui-base/i18n/owners.json` (viết tay, exporter không biết WP; test `ui-base/tests/i18n_owners.rs` kiểm đủ) ánh xạ 198 namespace gốc sang WP / dòng parity của SPEC-08a / SPEC-08b (ví dụ `zoom` sang `Kit::ZoomHud` WP-04.8, `sensitive` sang SET của SPEC-08b, `hooksMgr`, `memDoctor`, `libVulns`, `libUpdates`, `stringsTable`, `deviceRec`, `peer*` sang nhóm P9 / P10). Test: namespace không có chủ thì fail, để không sinh khoá thừa hoặc sót màn.
8. **Không rò khoá ra UI** (R1B-19): E2E `i18n-no-raw-keys` (SPEC-09) duyệt cây phần tử mọi màn đại diện x 2 locale, fail khi text khớp mẫu khoá (`^[a-z][\w-]*(\.[\w-]+)+$`) hoặc còn `{`; đổi locale nóng không khởi động lại.

### 4.5 Rich text

Chưa có thiết kế: 14 file `v-html` (`remote/.../ConnectInstallStep.vue`, `ConnectPairStep.vue`, `ConnectQrStep.vue`, `RemotePairPanel.vue`, `PhoneSettings.vue`, `RemoteInstallCard.vue`, `devices/DeviceQrPopover.vue`, `git/DiffView.vue`, `SplitDiff.vue`, `HunkPopup.vue`, `update/UpdateDialog.vue`, `files/FilePane.vue`, `core/ArtImage.vue`, `agent-tools/NotesPanel.vue`) và 1 `i18n-t`. WP-04.6 đi từng chỗ: phần lớn là highlight diff / SVG / link trong 1 câu. Đề xuất: message có mốc `{link:text}` / `{b:text}` (`Part::Span(kind, text)`), UI dựng `StyledText` (GPUI) / `AttributedString` (Swift). Chỉ mở khi audit xác nhận có message người dùng-dịch chứa HTML thật.

### 4.6 Chuỗi hệ thống: menu, tray, notification

Hiện có: `apps/shell/src/strings.rs` (95 dòng, `struct Strings` 24 trường: tray 9, `hidden_notice`, link 3, `port_in_use`, `start_failed`, `tokens_lost`, menu 3, move 4; hằng `EN` và `VI`) và `apps/shell/src/desk_text.rs` (353 dòng; `SECTIONS` 9 mục ở `:10`, `EN :22`, `VI :31`, `desk_text(locale) :40`). Chúng chạy trước khi UI có, nên không đọc được từ web.

Kế hoạch: đưa vào catalog dưới `host.*` (`ui-base/i18n/extra/{en,vi}.json`; khoá có hậu tố nền tảng khi khác nhau, ví dụ `host.tray.login.mac` = "Open at login", `host.tray.login.win` = "Start with Windows", thay `cfg!(target_os)` ở `strings.rs`). `host-core` gọi `ui_base::i18n::Catalog` (cần nạp được **không có UI**: `Catalog::load()` dùng `include_str!`, không phụ thuộc GPUI). Vì Catalog nằm ở crate lá `ui-base` nên `host-core` không phải phụ thuộc `core-vm` (sửa chỗ phá ranh giới R1A-02 a), và có sẵn từ P1 / P2 chứ không chờ `core-vm`. `strings.rs` và `desk_text.rs` xoá ở P12; WP-04.7 (sau khi `ui-base` có Catalog) trỏ chúng sang `Catalog`. Locale đọc từ Rust (đã có: R0 mục 4). Nội dung notification do agent sinh (câu hỏi đang chờ, 120 ký tự, che bí mật: `CLAUDE.md` ngoại lệ 8) **không** nằm trong catalog.

## 5. Bộ widget nền

Tên chung `Kit::<Widget>`: Rust `apps/win/src/ui/kit/<widget>.rs`; Swift `apps/mac/Sources/OrreryUI/Kit/<Widget>.swift`. API logic (props, sự kiện, state) khai báo trong `core-vm::kit::<widget>` khi có logic thuần (chọn dòng, phân trang, tính hình học) để test chung; phần vẽ riêng từng nền tảng.

Ghi chú về nguồn GPUI: theo R0 mục 7, `gpui-component` có button, input, select, switch, checkbox, radio, slider, tabs, tooltip, dialog, sheet, popover, menu, notification, dock + tab kéo, list và table ảo hoá, code editor, form, theme; **chưa xác nhận** tree, markdown, chart, terminal. Mọi ô "gpui-component" bên dưới là giả định từ R0, **spike kiểm từng widget trong WP-04.8 ở rev pin** trước khi dựa vào.

Tên file Vue hôm nay (đã kiểm): `core/components/{AppSelect,EmptyState,ToggleSwitch,PanelHeader,PanelSplitter,ToastHost,StatusIcon,StatusBadge,InfoHint,KeyHint,Pager}.vue`, `core/components/ui/{ContextMenu,SegmentedControl,FontPicker,ThemePicker}.vue`, `features/next/components/ui/{Chip,ColorPicker,ContextGaugeMini,GlassMenu,GlassTooltip,PaneHeader,SegmentedControl}.vue`, `features/next/components/ui/focus.ts`. Không có file `GlassDialog` hay `Dialog` chung: 44 `*Dialog.vue` tự dựng scaffold (`ui-inventory/00-SUMMARY.md` mục 2: lặp 55 lần, focus trap tay 25 file).

| Widget | Dùng ở | GPUI | SwiftUI | Trạng thái | A11y (role, nhãn, phím) |
|---|---|---|---|---|---|
| Button (primary, secondary, ghost, danger, icon) | khắp nơi | gpui-component Button + style Mist | `Button` + `ButtonStyle` tự viết | default, hover, pressed, focus-visible, disabled, loading | role button; nhãn bắt buộc cho icon-only; Space / Enter |
| Input, SearchInput | form, Settings, filter, palette | gpui-component Input; SearchInput = Input + icon + clear | `TextField`; search = `TextField` tuỳ biến (không dùng `.searchable` để giữ kiểu) | focus, error, disabled, IME composing | textbox; Esc xoá; IME (spike S3) |
| Textarea (prompt) | Prompt picker, chat, notes | tự viết trên Input nhiều dòng của gpui-component (chưa kiểm hỗ trợ); đường lùi: editor | `NSTextView` bọc `NSViewRepresentable` (cần dán ảnh, history, IME) | focus, tự cao, max cao | textbox đa dòng; Mod+Enter gửi |
| Select, Combobox | `AppSelect.vue`, Settings, chọn model / account | gpui-component Select; Combobox có ô lọc | `Picker(.menu)` cho đơn giản; combobox tìm kiếm = `Popover` + list tự viết | mở, chọn bằng phím, không có kết quả | combobox + listbox; ↑ ↓ Enter Esc, gõ để nhảy |
| Switch, Checkbox, Radio, Slider | Settings 10 trang | gpui-component | `Toggle(.switch)`, `Toggle(.checkbox)`, `Picker(.radioGroup)`, `Slider` | on, off, mixed, disabled | role switch / checkbox / radio / slider; Space; ← → cho slider |
| Segmented | `SegmentedControl.vue` x2 | tự viết (thumb trượt Mist) | tự viết (không dùng `Picker(.segmented)` vì thumb và token seg) | chọn, disabled từng mục | tablist hoặc radiogroup tuỳ ngữ cảnh; ← → |
| Tabs, TabStrip kéo | Workspace tab, view tab | gpui-component Tabs + dock tab kéo | tự viết (`.draggable` / `.dropDestination`) | active, attention, dragging, overflow | tablist / tab; Mod+1..9; kéo bằng chuột, không có đường phím cho kéo thì phím Mod+Shift+PgUp/PgDn (`wsMoveTab`) |
| Chip, Badge | `Chip.vue`, `StatusBadge.vue` | tự viết | tự viết | 8 tone (`Chip.vue:TONE`) | status = icon + chữ + màu, không chỉ màu |
| Tooltip có phím tắt | `GlassTooltip.vue`, `KeyHint.vue` | gpui-component Tooltip + `Kbd` | tự viết (`.help` không hiện phím tắt, trễ cố định) | delay 400 ms, tắt khi focus ra | `aria-describedby` tương đương; hiển thị khi focus bàn phím |
| Dialog sm/md/lg/xl/full | 44 `*Dialog.vue`, Settings | gpui-component Dialog + 5 cỡ token | `.sheet` + `presentationSizing` (macOS 15) hoặc `NSPanel` | mở, đóng, busy, nguy hiểm | modal; trap Tab; Esc đóng; trả focus |
| Sheet | `SessionToolsSheet`, `AddSourceSheet`, `InstallSheet` | gpui-component Sheet (cạnh phải) | `.inspector` hoặc overlay tự viết | mở, đóng | như Dialog |
| Popover | `HeaderStatusPopover`, `ConsolePopover`, `DeviceQrPopover` | gpui-component Popover | `.popover` | mở, đóng khi click ngoài | không modal; Esc đóng, trả focus |
| Menu, ContextMenu (submenu, checkbox, radio, kbd) | `ContextMenu.vue`, `GlassMenu.vue` (role menu / menuitem / aria-checked, `GlassMenu.vue:101-118`) | gpui-component PopupMenu | `Menu` / `.contextMenu` (kiểu hệ thống, chấp nhận) cho menu thường; menu có kbd tự vẽ qua `NSMenu` | hover, disabled, checked | menu / menuitem(checkbox, radio); ↑ ↓ ← → Enter Esc, ký tự đầu |
| Command surface | palette Ctrl+K, quick open, prompts | tự viết trên Dialog + List ảo hoá | tự viết (overlay + `List`) | tiền tố `> @ # : ;` (`palette.ts:8`), nhóm, preview | combobox + listbox; ↑ ↓ Enter, Tab đổi scope |
| Toast | `ToastHost.vue` (max 3 theo R0) | gpui-component Notification (hoặc tự viết) | overlay tự viết | enter / exit, nút hành động | live region polite; `AccessibilityNotification.Announcement` |
| Banner | cảnh báo trên đầu view | tự viết | tự viết | info, warning, error, dismiss | role status / alert |
| Empty, Loading, Error | `EmptyState.vue`, skeleton, `ArtImage` | tự viết | tự viết | shimmer chỉ khi Full | nhãn loại trạng thái |
| ListRow | rail, monitor, explorer | tự viết | tự viết | hover, selected (`accent-soft` + `accent-ink`), focus | option / row; chọn bằng phím |
| Tree ảo hoá | `ExplorerTree.vue`, `JsonTree.vue`, `DiskTree.vue`, `LogRefsTree.vue` | gpui-component có Tree? chưa xác nhận: nếu không, tự viết trên List ảo hoá | `NSOutlineView` bọc (>10k dòng) | mở / đóng, chọn, kéo | tree / treeitem; ← → mở đóng, ↑ ↓ |
| PaneHeader | `PaneHeader.vue` (34 px) | tự viết | tự viết | focus ring, idle dim | toolbar |
| Splitter | `PanelSplitter.vue` | gpui-component Resizable / dock | `HSplitView` hoặc tự viết (min / max từng pane) | kéo, đôi click reset | separator có `aria-valuenow`; phím ← → |
| GroupFrame | `GroupFrames.vue` | tự viết | tự viết | | group |
| ColorPicker | `ColorPicker.vue` (Settings → custom theme) | tự viết (HSV pad, OKLCH, hex) dùng `ui-base::theme::color` | tự viết `Canvas`; không dùng `ColorPicker` hệ thống (thiếu OKLCH, contrast) | | slider x3 + textbox hex |
| KeyCapture | rebind phím | tự viết (xem mục 6.4) | tự viết `NSEvent` monitor | đang ghi, xung đột, bị chặn (`reservedReason`) | live region báo kết quả |
| Stepper wizard | `ConnectStepper.vue`, `PhoneConnectWizard.vue` | tự viết | tự viết | | list có `aria-current=step` |
| Accordion | Settings, git | gpui-component Accordion | `DisclosureGroup` | | button `aria-expanded` |
| QR | `DeviceQrPopover`, `ConnectQrStep` | `core-vm::qr::matrix(text)` (crate `qrcode`) rồi vẽ ô | cùng ma trận, `Canvas` | | nhãn "mã QR ghép nối" + chuỗi ghép nối bằng chữ |
| ImageCompare | `git/ImageCompare.vue` | tự viết (clip 2 ảnh, thanh kéo), giải mã `image` crate | tự viết | chế độ slider, onion, diff | slider có giá trị |
| Markdown view | `ChatMarkdown.vue`, markdown trong `FilePane` | `core-vm::markdown` (pulldown-cmark) ra block, vẽ tự viết | cùng AST, `AttributedString` + block view | | heading levels, link |
| Chart nhỏ (bar, line, sparkline, gauge, heatmap) | `UsageDailyChart`, `HeatmapChart`, `TimelineChart`, `ContextGauge`, `ContextGaugeMini` | `core-vm::chart` trả hình học (trục, tick, rect), GPUI `canvas()` vẽ | cùng hình học, `Canvas` (không dùng Swift Charts) | | mỗi chart có bảng chữ thay thế (nhãn + giá trị) |
| ZoomHud | `app/components/ZoomHud.vue` | tự viết (chip nổi, mục 3.4) | tự viết overlay | hiện 1 200 ms rồi ẩn | live region polite "Zoom N%" |
| Code editor (X19, P6) | `files/components/CodeEditor.vue` (CodeMirror), `FilePane.vue` | gpui-component code editor nếu đủ (undo, find / replace regex, fold, keymap) ở pin; span màu lấy từ `core-syntax` (tree-sitter Rust, 2 nền tảng dùng chung grammar), không dùng highlighter riêng của gpui-component nếu lệch | TextKit 2 tự viết bằng Swift (R3 C9, spike S7), span màu từ `core-syntax` qua FFI | focus, dirty, read-only, IME composing, file lớn (> 400 000 ký tự không tô màu) | role editor / textbox đa dòng; phím theo `core-vm::editor::keys`; IME (S3) |
| Minimap (X19, P6) | `ccm.minimap`, minimap của CodeMirror | tự viết: `canvas()` vẽ dòng thu nhỏ từ span `core-syntax`, hình học (tỉ lệ, viewport) từ `core-vm::editor::minimap` | cùng hình học, `Canvas` | bật / tắt theo pref, kéo viewport | ẩn với trình đọc màn hình (trang trí), phím không cần |
| Code view ảo chỉ đọc (X19, P6, P7) | viewer file lớn, diff, blame, log | cùng engine editor ở chế độ read-only + ảo hoá hàng (chỉ shape hàng đang hiện); dùng cho diff inline / split | cùng engine, `NSTableView` ảo hoá hoặc TextKit 2 viewport | read-only, chọn, copy, nhảy dòng | role document; ↑ ↓ PgUp PgDn |

Quy tắc API:
- Mọi widget nhận chuỗi **đã dịch** (`SharedString` / `String`), không nhận khoá, để `lint-ui-strings` bắt được literal.
- Mọi widget nhận `Tokens` từ môi trường, không đọc hằng màu.
- Hover / pressed / focus-visible dùng token `hover`, `fill`, `focus`; không dùng opacity truyền nghĩa (`COLOR-SYSTEM.md` quy tắc 6).
- `data-testid` tương đương: mỗi widget có `id: &'static str` theo quy ước `<feature>.<phần>.<khoá>` của SPEC-09 và đăng ký vào cây E2E bridge.
- **Không cuộn ngang** (hard rule CLAUDE.md, R1A-29): chữ dài cắt ellipsis (có tooltip chữ đầy đủ) hoặc xuống dòng; container của Kit không bao giờ bật cuộn ngang trừ widget vốn cuộn ngang (code editor, code view, terminal, bảng có cột cố định). E2E (SPEC-09) đọc offset cuộn ngang qua bridge = 0 ở mọi view và ở cỡ cửa sổ tối thiểu.

## 6. Focus, bàn phím, a11y

### 6.1 Mô hình focus

Hiện có: `features/next/components/ui/focus.ts` (`focusables`, `wrapIndex`, `trapTab`, `captureFocus`; `focus.ts:1-45`), mỗi dialog gọi tay (25 file theo inventory). Native gom vào `core-vm::focus`:

- `FocusScope { id, kind: Root | Roving { orientation, wrap } | Trap | Popover, return_to: Option<FocusTarget> }`; `FocusStack` push / pop; `close(scope) -> Option<FocusTarget>` trả focus (thay `captureFocus`).
- Roving: `wrap_index(at, step, count)` y hệt `focus.ts:14-18` (`at < 0` thì đầu / cuối), dùng cho tablist, toolbar, menu, list, tree, lưới pane.
- Trap: dialog và sheet; Tab ở cuối vòng về đầu (thay `trapTab`). Popover: Esc hoặc click ngoài đóng, trả focus cho neo.
- GPUI: `FocusHandle` + `track_focus` + `on_action`; trap dựng từ focus handle của dialog (gpui-component Dialog có sẵn hay không: chưa kiểm). SwiftUI: `@FocusState`, `.focusSection()`, sheet của hệ thống tự trap.
- **Rủi ro mac R-focus**: Tab giữa control chỉ hoạt động khi bật "Keyboard navigation" của hệ thống (Full Keyboard Access, mặc định tắt). Web hôm nay Tab luôn đi qua được. Phương án: control của Kit dùng `.focusable(true, interactions: .activate)` (macOS 14+) để nằm trong vòng focus; chưa kiểm có vượt qua cài đặt hệ thống không. Spike nhỏ trong WP-04.11; nếu không được thì ghi rõ chủ nhân phải bật cài đặt hoặc app tự dựng vòng Tab (đắt).

### 6.2 Registry phím tắt (port `features/shortcuts`)

Hiện có (đã kiểm): `keys.ts` 132 dòng (`MOD_ORDER = ['Ctrl','Alt','Shift','Mod']` `:1`, `NAMED` bảng phím, `parseChord :82`, `chordId :94` = `mods:code`, `chordFromEvent :116`); `defaults.ts` 99 dòng, `defaultWorkspaceShortcuts(mac)` trả danh sách theo nền tảng (79 dòng `id:` trong file, mac và win); `shortcuts.ts` 115 dòng (`SHORTCUTS` 17 mục toàn cục `:15-31`, `viewShortcuts`); `bindings.ts` 225 dòng (`COMMANDS` 24 id `:11-36`, `REBINDABLE` = 24 + `palette` `:38`, `reservedReason :100`, `findConflict :134`, `validateBinding :160`, khoá lưu `ccm.shortcuts` `:42`).

Rust `core-vm::shortcuts`:

```rust
pub enum Mod { Ctrl, Alt, Shift, Cmd }
pub struct Chord { pub mods: u8, pub code: Code }
pub enum KeyDisplay { Single(Chord), Range { mods: u8, from: Code, to: Code }, Pair(Chord, Chord), Text(&'static str) }
pub struct CommandDef {
    pub id: &'static str,
    pub group: Group,
    pub mac: KeyDisplay,
    pub win: KeyDisplay,
    pub action: Option<Action>,
    pub rebindable: bool,
    pub menu: Option<MenuSlot>,
}
pub struct Registry { defs: &'static [CommandDef], overrides: HashMap<String, Vec<String>> }
impl Registry {
    pub fn effective(&self, id: &str, mac: bool) -> KeyDisplay;
    pub fn validate(&self, id: &str, keys: &[String], mac: bool) -> SetResult;
    pub fn set(&mut self, id: &str, keys: &[String], mac: bool) -> SetResult;
    pub fn reset(&mut self, id: &str);
    pub fn match_event(&self, ev: &KeyEvent, mac: bool) -> Option<&CommandDef>;
}
```

- Token `Mod` trong dữ liệu cũ = Cmd trên mac, Ctrl trên Windows; `Ctrl` là Control thật. Giữ nghĩa này khi nhập JSON (`defaults.ts` đã tách theo `mac`).
- Mục hiển thị (`['Mod','1','…','9']`, `['←↑↓→']`, `['[',']']`) không phải chord đơn (`parseChord` trả null): cho thành `KeyDisplay::Range / Text`, **không rebindable**, đúng hành vi hiện tại.
- Chord khoá theo **mã phím vật lý** (`KeyboardEvent.code`: `KeyT`, `BracketLeft`...: `keys.ts:61-75`). macOS: map `NSEvent.keyCode` sang `Code` bằng bảng trong Rust (`kVK_*`), Windows: scan code. GPUI `Keystroke` có `key` sau layout (chưa kiểm có mã vật lý); nếu không, chord không đúng trên layout không phải US (`[`, `]`, `\`, `;`): phải xin Zed upstream hoặc đọc scan code ở lớp `HostUi`. Ghi rủi ro R-key.
- `reserved_reason` (`bindings.ts:100-132`) port nguyên: chặn chord không phím bổ trợ, chord 1 phím bổ trợ Ctrl / Alt không tên (terminal cần), chord hệ thống (Alt+Tab, Cmd+Q, Cmd+H...). Test golden: xuất `validateBinding` cho toàn bộ tổ hợp (mod 0..15 x 60 mã phím x mac / win) từ vitest sang JSON.
- Lưu: `ccm.shortcuts` JSON `{ id: keys[] }` trong prefs store (P1), giữ shape để bản Tauri đọc chung.
- Windows: sinh `Vec<KeyBinding>` của GPUI từ `Registry` và nạp lại khi đổi (`cx.bind_keys` / xoá keymap cũ: chưa kiểm API xoá). Phím chạy tới terminal: chord đã `terminal`-reserved không bao giờ bind.
- Phím kích hoạt theo ngữ cảnh (palette, find, dialog) là `KeyContext`: khai báo trong `CommandDef.context` để cùng chord ở 2 ngữ cảnh khác nhau không đụng nhau (web xử lý trong `useShortcuts.ts` 68 dòng; chưa đọc kỹ).

### 6.3 Map sang menu mac đầy đủ (C10)

`core-vm::menu::MenuSpec` (cây `Menu { title_key, items }`, `Item { command_id, title_key, state: Enabled|Disabled, check: Option<bool>, shortcut: from Registry }`, `Separator`, `Submenu`), dựng từ `CommandDef.menu: Option<MenuSlot { menu, order }>`. Mọi command có phím tắt bắt buộc có `menu` (test: duyệt `Registry`, command có `effective != none` mà thiếu `menu` thì fail, trừ danh sách ngoại lệ ghi rõ, ví dụ `wsTab` Mod+1..9 gộp 1 mục "Chuyển tab").

Dựng menu: **AppKit `NSMenu`** từ `MenuSpec` (do `SPEC-06` làm), không dùng SwiftUI `Commands`, vì `KeyEquivalent` của SwiftUI không có phím F (F4, F7, F11, F12 nằm trong defaults `defaults.ts:49-52` và `wsOutline`, `wsUsages`, `wsBookmark`), không đổi tiêu đề / trạng thái check theo model gọn được, và cần Ctrl+Tab (`wsMru`). `NSMenuItem.keyEquivalent` dùng ký tự `NSF4FunctionKey`... và `keyEquivalentModifierMask`.

Đụng độ phím giữa menu và terminal (SwiftTerm): `performKeyEquivalent` của menu thắng. Quy tắc: command có chord chỉ Control (không ⌘) và rơi vào vùng terminal (`reservedReason` = `terminal`) **không đặt trong menu**; các chord ⌃⌥ + chữ hiện có (`wsAsked` Ctrl+Alt+Q, `wsTermSearch` Ctrl+Alt+F, ...) đặt trong menu và chấp nhận terminal không nhận chuỗi đó (ghi lại như thay đổi hành vi so với web, nơi `keydown` chạy trước terminal). Chủ nhân duyệt, Q5.

Windows: không menu bar (titlebar hệ thống, C9); palette Ctrl+K phủ mọi lệnh; tray menu theo `host.tray.*` (`SPEC-05`).

### 6.4 KeyCapture

`features/shortcuts` có cờ `recording` (`bindings.ts:62`) để chặn mọi chord toàn cục khi đang ghi. Native: `KeyCapture` widget bật `Registry::recording = true`, nhận `KeyEvent`, tự `validate`, hiện `ReservedReason` hoặc `conflict with <id>` bằng chữ (khoá i18n), Esc huỷ, Backspace xoá. mac: `NSEvent.addLocalMonitorForEvents(.keyDown, .flagsChanged)`; Windows: handler thô ở cửa sổ (không qua keymap GPUI).

### 6.5 VoiceOver và Narrator mức cơ bản (C11)

- mac: SwiftUI cho role / nhãn cơ bản; widget tự vẽ (`Canvas`: chart, QR, sao) bắt buộc `.accessibilityLabel`, `.accessibilityValue`, `.accessibilityHidden` hợp lý; chart có mô tả chữ (bảng giá trị). Báo trạng thái (toast, kết quả copy): `AccessibilityNotification.Announcement(...).post()`. Terminal SwiftTerm: mức a11y theo thư viện (chưa kiểm).
- Windows: khả năng của GPUI về UI Automation / AccessKit **chưa kiểm**; mục tiêu tối thiểu: titlebar và menu hệ thống đọc được, mọi trạng thái có chữ (status = icon + chữ + màu là luật cứng của repo), focus ring thấy rõ (token `focus`, 2 px), không chỉ-màu, hỗ trợ cỡ chữ OS. Nếu GPUI không xuất cây a11y thì ghi thành giới hạn đã biết cho chủ nhân, không hứa Narrator đọc nội dung vẽ.
- High Contrast của Windows: chưa nằm trong C11; đề xuất đặt `mono` palette khi phát hiện (Q6).
- Mọi thứ khác (cỡ chữ UI, `ccm.zoom`): `core-vm::zoom` (đã có logic Rust ở shell theo R0 mục 4: zoom nằm Rust).

## 6A. Bổ sung từ Orca (O4, O5, O6)

Nguồn ý tưởng: Orca (MIT), `STYLEGUIDE` và `ux-rules.md` trong `.planning/research/orca/`; plan `.planning/PLAN-orca-ui.md`. Không lấy code. Giữ nguyên các theme hiện có; phong cách đơn sắc chỉ áp cho chrome, mật độ, elevation.

- O4 pane card: pane là card viền mảnh trên khung shell chung, seam 1px giữa các nhóm pane, tab dạng pill. Token `--pane-*` sinh từ `Shape` của theme, component không rẽ nhánh theo id theme (WP-04.15). SPEC-05 / 06 đọc token này khi dựng layout pane.
- O5 elevation: đúng 3 mức, `hairline` (viền 1px), `raised` (shadow nhỏ), `floating` (popover, dialog, menu). Tint hover / selected / accent sinh bằng `color-mix` từ token vai trò có sẵn, không thêm hex. Áp cho mọi theme đang giữ (7 palette next + 15 theme cũ). Ràng buộc cũ vẫn giữ: không gradient, không blur.
- O6 phản hồi theo thời gian: dưới 100ms không hiện gì; dưới 1s chỉ disable nút; 1 đến 3s spinner; trên 3s nhãn theo bước; hoãn 200ms trước khi hiện chỉ báo; giữ nguyên bề rộng khi đổi trạng thái. Helper `core-vm::feedback` dùng chung cho Win và mac (WP-04.16), QA và lint ở SPEC-09 (WP-09.18).

## 7. Gói việc WP-04.x

Quy tắc chung: không comment trong code; cỡ theo thang chung ở `EXECUTION.md` (S ≤ 2 ngày, M 3 đến 6, L > 6; R3-15). Cột "máy": `win` / `mac` chỉ máy đó build được; `any` = Rust / script dùng chung. WP có 2 nửa (cột bước ghi "Nửa win" / "Nửa mac") giao 2 agent cùng id, mỗi agent chỉ làm nửa của máy mình; WP đóng khi cả 2 nửa xong (R3-04). Cột "xong khi" tách **Agent:** (lệnh agent tự chạy: `cargo test --locked -j 4 -p <crate>`, `node scripts/tokens-export.mjs --check`, `npm test -w @ccm/web -- <file>`; build debug / QA, `cargo test` ở `apps/win`, `xcodebuild test`, E2E nhóm của WP: agent tự chạy, R3 C31, trong giới hạn 90% CPU / RAM) và **Cổng:** (chạy bằng `node scripts/gate.mjs G<n> --os <win|mac>`, SPEC-09, Z7). Câu `themes`, `legacyShape` đã chốt (R3 C1, C2); Q3, Q7 làm theo đề xuất mặc định, đổi khi có trả lời (R3-22). Crate `ui-base`: WP nào chạy trước (04.1 / 04.2 / 04.6 hoặc SPEC-02 WP-02.14 / 02.15) tạo khung `Cargo.toml` + `lib.rs`, WP sau chỉ thêm module.

| id | phase | máy | tên | file chạm | bước | test | xong khi (agent / cổng) | phụ thuộc | size |
|---|---|---|---|---|---|---|---|---|---|
| WP-04.1 | P2 | any | Xuất token | `scripts/tokens-export.mjs`, `scripts/tokens-verify.mjs`, `packages/mist-tokens/dist/themes.json`, `packages/mist-tokens/dist/themes.schema.json`, `packages/mist-tokens/package.json` | 1. Parser CSS + evaluator `color-mix`. 2. 9 tập palette x scheme. 3. 15 theme cũ theo bảng màu mục 1.5 (`--legacy-on-next`); khối `shape` do WP-04.14 thêm (R3 C2). 4. Điền `frame` từ `style.css`. 5. `tokens-verify.mjs --cdp` so với `getComputedStyle` qua CDP trên bản web dev | `node scripts/tokens-verify.mjs --cdp` (script, không so tay): mọi token mọi theme khớp ±1/255; `--check` trong `npm run qa`; `themes.test.ts` vẫn xanh | **Agent:** `node scripts/tokens-export.mjs --check` xanh; `npm test -w @ccm/web -- themes.test.ts` xanh; 22 id + 4 alias (R3 C1), 100% khoá có giá trị; `tokens-verify.mjs --cdp` xanh (cần `npm run dev`, R3 C31). **Cổng:** G2 contrast (WP-04.2) pass toàn bộ | không | M |
| WP-04.2 | P2 | any | `ui-base::theme` (chủ duy nhất của theme runtime; SPEC-02 B7 trỏ về đây) | `apps/core/crates/ui-base/src/theme/{color,mau,custom,random,resolve,contrast,start}.rs`, `apps/core/crates/ui-base/tests/golden/{mau,custom,themes}.json` | Port `customTheme.ts` + `mau.ts` + `randomPalette.ts` + `startTheme` / `toggleTarget` / `variantFor`; nạp `themes.json`; dẫn xuất soft / fill; báo cáo contrast | Golden từ vitest (mục 1.6); `contrast_report` pass 24 tập + 100 seed random; `start_theme` golden `themes.test.ts:140-195` | **Agent:** `cargo test --locked -j 4 -p ui-base theme` xanh, không `f64` lệch quá ±1 kênh. **Cổng:** G2 | WP-04.1 | L |
| WP-04.3 | P3 | any | Sinh Rust, Swift + adapter | `ui-base/src/theme/generated.rs`, `apps/win/src/ui/theme.rs`, `apps/mac/Sources/OrreryUI/Theme/*`, `ffi-swift` (`theme_resolve`) | Chung: codegen `generated.rs` từ schema. Nửa win: adapter sang `gpui_component::theme`. Nửa mac: `ThemeStore` + `Environment`, `theme_resolve` qua `ffi-swift` | `#[gpui::test]` đổi theme không panic; XCTest `ThemeStore` đổi và đọc đúng hex; ảnh mẫu mọi tập đã resolve (24 tập) x bảng swatch (`ui-compare`) | **Agent:** `cargo test --locked -j 4 -p ui-base` xanh; nửa win `cargo test -j 4` ở `apps/win`; nửa mac `xcodebuild test` (R3 C31). **Cổng:** G3 màn "thử theme" liệt kê đủ id theo danh sách chốt ở mục 0 (đọc từ `themes.json`) + custom + random trên cả 2 nền tảng | WP-04.1, WP-04.2, WP-05.3, WP-06.0 | M |
| WP-04.4 | P3 | any | Font | `scripts/gen-fonts-native.mjs`, `assets/fonts/{manifest.json,fonts.lock.json,*.ttf}`, `core-vm::fonts`, `apps/win/src/ui/fonts.rs`, thư mục `Fonts` trong resource của app target `apps/mac/App/` và `Info-Orrery.plist` / `Info-Preview.plist` (sinh từ `project.yml`, SPEC-06 mục 1.2) | Chung: tải TTF upstream theo hash (mặc định Q7: TTF upstream ghim hash); `pyftsubset` gộp 3 subset; manifest; spike variable weight cả 19 họ. Nửa win: nạp GPUI, chọn UI / code font. Nửa mac: nạp CoreText, plist. `font_installed` trong `HostUi` (SPEC-01) | Ảnh "Aa Ă Â Ê Ô Ơ Ư Đ ạ ả ấ ầ ẩ ẫ ậ" x 19 họ x 4 weight; đo dung lượng; chữ Việt xếp dấu đúng | **Agent:** `node scripts/gen-fonts-native.mjs --check` xanh, tổng ≤ 8 MB; R-font-1 có kết luận (variable hoặc static) ghi `.code_index/`. **Cổng:** G3 ảnh chữ Việt chủ nhân duyệt khi xong (R3 C32), 19 họ chọn được trên 2 nền tảng | WP-05.3, WP-06.0 | M |
| WP-04.5 | P3 | any | Motion + sao + Spinner | `core-vm::motion`, `apps/win/src/ui/{motion,backdrop}.rs`, `apps/mac/Sources/OrreryUI/{Motion,Backdrop}.swift`, `Kit::Spinner` | Chung: `MotionPrefs`, `cubic_bezier`. Nửa win / Nửa mac: 3 thay thế lottie, backdrop sao tile (mặc định Q3: sao tĩnh, bỏ `ccm.starsFx`) | `effective()` golden; bảng token = `themes.json` `frame.motion`; đo CPU 1 phút khi ẩn < 1% (`budget.mjs --cpu-hidden 60`) | **Agent:** `cargo test --locked -j 4 -p core-vm motion` xanh. **Cổng:** G3 chế độ Off không còn chuyển động nào (kể cả spinner); sao đúng ảnh `galaxy` web; CPU ẩn < 1% | WP-04.3 | S |
| WP-04.6 | P2 | any | i18n lõi | `scripts/i18n-export.mjs`, `apps/core/crates/ui-base/i18n/*.json`, `ui-base/src/i18n/{parse,plural,catalog}.rs`, `ui-base/tests/golden/i18n-plural.json`, `scripts/lint-ui-strings.mjs` | Flatten; parser; plural; golden; lint; audit 14 `v-html`; macro `t!` | Parity 8 452 x 2; placeholder khớp; plural 0 / 1 / 2 / 5 cho mọi khoá có `|`; không U+00B7, U+2014; `glossary.mjs check` | **Agent:** `cargo test --locked -j 4 -p ui-base i18n` xanh; `node scripts/i18n-export.mjs --check` xanh; Rust trả đúng mọi message so với vue-i18n trên golden; rich text có phương án cho từng chỗ (14 `v-html`). **Cổng:** G2 | không | L |
| WP-04.7 | P3 | any | i18n Swift + host strings | `ffi-swift` (`i18n_t`), `apps/mac/Sources/OrreryUI/L10n.swift`, `InfoPlist.strings`, `ui-base/i18n/extra/*.json`, `apps/shell/src/{strings,desk_text}.rs` | Chung: chuyển `strings.rs` / `desk_text.rs` sang `Catalog` (P1 chỉ trỏ, xoá ở P12). Nửa mac: wrapper cache `L10n.swift`; sinh `InfoPlist.strings` | `cargo test` shell vẫn xanh; tray tiếng Việt / Anh; XCTest `L10n` đổi locale | **Agent:** `cargo test --locked -j 4` ở `apps/shell` + `-p ui-base` xanh; không còn chuỗi tay trong `strings.rs`, `desk_text.rs`; nửa mac `xcodebuild test` (R3 C31). **Cổng:** G3 tray / menu 2 locale | WP-04.6, WP-01.11, WP-02.0f | S |
| WP-04.8 | P3 | win | Kit Windows, nhóm 1 (nguyên tử + overlay) | `apps/win/src/ui/kit/{button,input,select,toggle,segmented,chip,tooltip,dialog,sheet,popover,menu,toast,banner,empty}.rs` | Spike audit gpui-component từng widget (ghi `.code_index/native-win.md`); style Mist; focus scope (04.11); id E2E | `#[gpui::test]` từng widget (state, phím); snapshot native (`ui-compare`) sau khi chủ nhân duyệt ảnh đầu, không so pixel với web (X13) | **Agent:** `cargo test -j 4` ở `apps/win` xanh; bảng mục 5 dòng 1 đến 15 có trạng thái "dùng được" hoặc "tự viết xong". **Cổng:** G3 snapshot chủ nhân duyệt từng màn khi xong (R3 C32) | WP-04.3, WP-04.6 | L |
| WP-04.9 | P3 | win | Kit Windows, nhóm 2 (danh sách, cây, command, đồ thị) | `apps/win/src/ui/kit/{list,tree,command,splitter,tabstrip,colorpicker,keycapture,stepper,accordion,qr,imagecompare,markdown,chart}.rs`, `core-vm::{qr,markdown,chart}` | 1. List ảo hoá (dùng cho Tree, Command). 2. Hình học chart, QR, markdown ở `core-vm` (thuần, golden). 3. Widget vẽ bằng `canvas()` khi gpui-component thiếu (mục 8). 4. Id E2E | List 100k dòng cuộn 60 fps (đo); chart hình học golden; QR khớp `qrcode` npm trên 20 chuỗi | **Agent:** `cargo test --locked -j 4 -p core-vm` + `cargo test -j 4` ở `apps/win` xanh; các dòng còn lại mục 5 có trạng thái. **Cổng:** G3 snapshot chủ nhân duyệt từng màn khi xong (R3 C32) | WP-04.8 | L |
| WP-04.10 | P3 | mac | Kit macOS | `apps/mac/Sources/OrreryUI/Kit/*.swift` (cùng danh sách mục 5) | 1. Control hệ thống theo mục 5. 2. AppKit cho Textarea, Tree, TabStrip drag, Command. 3. Cùng id + props với Kit Windows. 4. Nhãn VoiceOver từng widget | XCTest + snapshot (`swift-snapshot-testing`); VoiceOver duyệt tay từng widget | **Agent:** `xcodebuild test` (R3 C31); parity với Kit Windows (cùng id, cùng props) trên checklist mục 5. **Cổng:** G3 snapshot chủ nhân duyệt từng màn khi xong (R3 C32); VoiceOver tay | WP-04.3, WP-04.6, WP-04.7 | L |
| WP-04.11 | P3 | any | Registry phím + focus | `core-vm::{shortcuts,focus,menu}`, golden `shortcuts.json`, `apps/win/src/ui/keymap.rs`, `apps/mac/Sources/AppShell/Menu/MenuSpec.swift` (phối hợp SPEC-06), `Kit::KeyCapture` | Chung: port `defaults.ts`, `bindings.ts`, `keys.ts`; `FocusStack`. Nửa win: keymap adapter, spike R-key (mã phím vật lý ở GPUI). Nửa mac: `MenuSpec` -> `NSMenu`, spike R-focus (Tab trên mac) | Golden `validateBinding` toàn tổ hợp; test "command có phím thì có menu"; XCTest tạo `NSMenu` từ `MenuSpec` | **Agent:** `cargo test --locked -j 4 -p core-vm shortcuts` xanh; nửa win / mac test app (R3 C31). **Cổng:** G3 25 `REBINDABLE` đổi phím được, lưu `ccm.shortcuts`, bản Tauri đọc lại đúng | WP-02.5, WP-02.7 | M |
| WP-04.12 | P3 | any | A11y cơ bản + QA bàn phím | Nhãn / role cho toàn bộ Kit (`apps/win/src/ui/kit/*`, `apps/mac/Sources/OrreryUI/Kit/*`); checklist `.planning/native-ui/qa/a11y.md`; kịch bản `e2e/a11y/keyboard-only` | Duyệt bảng cột "A11y" mục 5. Nửa mac: VoiceOver. Nửa win: kiểm Narrator mức GPUI cho phép, báo giới hạn | Kịch bản chỉ dùng bàn phím (mở palette, đổi tab, mở dialog, đóng, trả focus) trên cả 2 nền tảng, qua E2E bridge | **Agent:** kịch bản `e2e/a11y/keyboard-only` xanh trên máy đang chạy (R3 C31). **Cổng:** G3 checklist C11 đạt (bàn phím đủ, VoiceOver đủ cho Kit mac; Narrator ghi rõ phạm vi), chủ nhân ký trong file cổng | WP-04.8, WP-04.9, WP-04.10, WP-04.11 | M |
| WP-04.13 | P6 | any | Code editor, minimap, code view ảo chỉ đọc (X19). **Chủ duy nhất** của crate `core-syntax`; không chờ SPEC-02 WP-02.21 (WP-02.21 dùng `core-syntax` của WP này, Z6) | `apps/core/crates/core-syntax/*` (mới: tree-sitter, bảng grammar ~30 ngôn ngữ theo SPEC-08a EDT-006, ngưỡng không tô màu theo FPN-011), `apps/win/src/ui/kit/{code_editor,minimap,code_view}.rs`, `apps/mac/Sources/OrreryUI/Kit/{CodeEditor,Minimap,CodeView}.swift`, `ffi-swift` (`syntax_spans`) | Chung: `core-syntax::highlight(lang, text, range) -> Vec<Span>` tăng dần theo edit. Nửa win: gpui-component editor nếu đủ ở pin (audit trong 04.8), thiếu thì tự viết trên engine text. Nửa mac: TextKit 2 tự viết bằng Swift (R3 C9, S7 chỉ đo TextKit 2). Widget minimap nhận danh sách hàng đã tính sẵn (`MinimapRow`) làm input; hình học do `core-vm::editor::minimap` (WP-02.21) cung cấp khi ghép màn ở SPEC-08a, widget không gọi `core-vm`. Code view read-only ảo hoá hàng dùng chung cho viewer và diff | Golden span màu (`core-syntax` chạy trên file mẫu 30 ngôn ngữ, so với span xuất từ highlighter web cho các token chính); file 20k dòng mở < 300 ms, gõ < 16 ms (ngưỡng S7) trên cả 2 nền tảng; IME `ime.replay` trong editor | **Agent:** `cargo test --locked -j 4 -p core-syntax` xanh (golden 30 ngôn ngữ); nửa win / mac test app (R3 C31). **Cổng:** G6 EDT-001, EDT-006, FPN-011 của SPEC-08a có widget nền dùng được trên 2 nền tảng; số đo mở / gõ đạt | WP-04.8, WP-04.10, WP-06.S7 | L |

| WP-04.14 | P3 | win, mac | Shape theo theme cho 15 theme cũ (R3 C2) | `scripts/tokens-export.mjs` (bảng hình mục 1.5), `packages/mist-tokens/dist/{themes.json,themes.schema.json}`, `apps/core/crates/ui-base/src/theme/{shape,resolve}.rs`, `ui-base/src/theme/generated.rs`, `apps/win/src/ui/theme.rs`, `apps/mac/Sources/OrreryUI/Theme/{ThemeStore,Shape}.swift`, `apps/win/tests/theme_shape.rs`, `apps/mac/Tests/OrreryUITests/ThemeShapeSnapshotTests.swift` | Chung: 1. Script đọc khối shape classic (`style.css:95-97`, `:275-287`, ghi đè trong `themes.css` mỗi theme) ra khối `shape` của 15 theme cũ; palette next lấy `frame`. 2. Schema thêm `shape` bắt buộc cho `kind: legacy`. 3. `ui-base::theme::shape(id)` + `Shape` vào `generated.rs`. Nửa win: adapter đọc `Shape` vào global theme GPUI; Kit (04.8, 04.9) lấy bo góc / mật độ / khoảng cách / viền / nhãn từ `Shape`. Nửa mac: `Environment(\.shape)` từ `ThemeStore`; Kit 04.10 đọc từ đó | `tokens-verify.mjs --cdp` so `shape` với `getComputedStyle` trên bản web classic (`data-ui=classic`, `data-theme=<T>`) cho 15 theme; L0 `ui-base` `legacy_theme_has_shape`, `next_palette_uses_frame`; quét không có so sánh id theme trong code UI; snapshot mỗi theme cũ (15) x màn mẫu (card Monitor, tab strip, pane head, chip, dialog) x scheme có, trên cả 2 nền tảng | **Agent:** `node scripts/tokens-export.mjs --check` xanh; `cargo test --locked -j 4 -p ui-base theme` xanh; nửa win `cargo test -j 4` ở `apps/win` (gồm `theme_shape`) xanh; nửa mac `xcodebuild test` (gồm `ThemeShapeSnapshotTests`) xanh; build debug + ảnh snapshot ghi được. **Cổng:** G3 chủ nhân duyệt ảnh 15 theme cũ trên 2 nền tảng (R3 C32), từ đó snapshot là chuẩn | WP-04.1, WP-04.3, WP-04.8, WP-04.10 | M |
| WP-04.15 | P4 | any | Elevation 3 mức + tint từ token + token pane card / pill tab / seam (O4, O5; ý tưởng từ Orca, MIT) | `scripts/tokens-export.mjs`, `packages/mist-tokens/dist/{themes.json,themes.schema.json}`, `apps/core/crates/ui-base/src/theme/{elevation,pane,generated}.rs`, `apps/win/src/ui/theme.rs`, `apps/mac/Sources/OrreryUI/Theme/{Elevation,PaneChrome}.swift` | 1. Thêm token `elevation.{hairline,raised,floating}` (viền 1px, shadow nhỏ, floating) và `tint.{hover,selected,accent}` sinh bằng `color-mix` từ token có sẵn, không thêm hex mới. 2. Áp cho mọi theme đang giữ (7 palette next + 15 theme cũ), không so sánh id theme trong component. 3. Token pane card (viền mảnh, bo góc theo `Shape`), seam 1px giữa các nhóm pane, tab dạng pill (chiều cao, padding, trạng thái active / hover). 4. Kit 04.8 / 04.9 / 04.10 chỉ đọc token, không tự vẽ shadow | `tokens-verify.mjs` kiểm mọi theme có đủ 3 elevation + 3 tint; L0 `ui-base` `elevation_levels_exactly_three`, `tint_derives_from_tokens`; snapshot pane card + pill tab + seam trên 7 palette next x sáng / tối, cả 2 nền tảng; contrast text trên tint đạt ngưỡng `themes.test` | **Agent tự kiểm:** `node scripts/tokens-export.mjs --check` xanh; `cargo test --locked -j 4 -p ui-base theme` xanh; quét không có hex mới ngoài bảng token; snapshot nhóm WP xanh<br>**Cổng kiểm:** chủ nhân duyệt ảnh native pane card + pill tab ở theme `galaxy`, `orrery-light`, `orrery-dark` và 2 theme cũ; tính vào G4 | WP-04.1, WP-04.2, WP-04.3, WP-04.14 | M |
| WP-04.16 | P4 | any | Quy tắc phản hồi theo thời gian (O6) thành helper Kit + lint | `apps/core/crates/core-vm/src/feedback.rs` (mới), `apps/win/src/ui/kit/feedback.rs`, `apps/mac/Sources/OrreryUI/Kit/Feedback.swift`, `scripts/lint-feedback.mjs` (mới) | 1. `core-vm::feedback::phase(elapsed_ms)` trả `None` (dưới 100ms, không hiện gì), `DisableOnly` (dưới 1s), `Spinner` (1 đến 3s), `StepLabel` (trên 3s, nhãn theo bước). 2. Hoãn 200ms trước khi hiện bất kỳ chỉ báo nào; nút giữ nguyên bề rộng khi đổi sang trạng thái chờ. 3. Kit nút / dialog / list dùng helper, không tự đặt timer. 4. Lint cấm spinner chặn cả màn và `setTimeout` kiểu tự chế trong feature | unit `feedback_phase_boundaries` (99, 100, 999, 1000, 3000, 3001 ms), `feedback_defer_200ms`; snapshot nút ở 3 trạng thái giữ nguyên bề rộng | **Agent tự kiểm:** `cargo test --locked -j 4 -p core-vm feedback` xanh; `node scripts/lint-feedback.mjs` sạch; snapshot nút xanh<br>**Cổng kiểm:** tính vào checklist QA G4 (WP-09.18) | WP-04.2, WP-04.8, WP-04.10 | S |
Thứ tự gợi ý: 04.1, 04.2, 04.6 song song (P2); sau đó 04.3, 04.4, 04.5, 04.7; 04.8 và 04.10 song song; 04.9, 04.11; cuối cùng 04.12; 04.14 sau 04.8 và 04.10; 04.13 trước P6. Cổng: G2 cần 04.1, 04.2, 04.6 (token 22 theme + 4 alias, i18n 8 452 x 2; `ui-base` có Catalog + theme); G3 cần 04.3 đến 04.5, 04.7, 04.8, 04.10 (bộ widget nền), 04.11, 04.14 (shape 15 theme cũ).

## 8. Rủi ro

| Rủi ro | Mức | Giảm |
|---|---|---|
| Theme cũ trên khung next chưa có tiền lệ, nhiều theme trượt contrast ở `side` / `well-dim` | TB | script báo từng ô; chỉnh trong `themes.src.json`; chủ nhân duyệt ảnh 15 theme trước khi khoá |
| Hình dáng theo theme (R3 C2) làm component lỡ rẽ nhánh theo id theme, hoặc 1 nền tảng quên đọc `shape` | TB | Component chỉ đọc `Shape` qua `Environment` / global theme; test quét không có so sánh id theme trong `apps/win/src/ui`, `apps/mac/Sources`; snapshot mỗi theme cũ trên cả 2 nền tảng (WP-04.14) |
| Variable font weight ở GPUI hoặc SwiftUI sai | Cao | spike 04.4; phương án static instance định sẵn (+ ~2x dung lượng) |
| Mã phím vật lý không có ở GPUI, chord lệch trên layout không US | TB | đọc scan code ở `HostUi`, hoặc vá upstream; cùng spike IME S3 |
| Tab không đi qua control trên mac khi Full Keyboard Access tắt | TB | `focusable(interactions:)`; nếu không được, báo giới hạn |
| gpui-component thiếu tree / markdown / chart | TB | tự viết trên List ảo hoá và `canvas()`; hình học chung từ `core-vm` |
| Plural / rich text khác vue-i18n ở rìa | TB | golden mọi khoá có `|`; script fail khi gặp cú pháp lạ |
| GPUI không có cây a11y cho Narrator | TB | ghi giới hạn đã biết; đảm bảo luật status = icon + chữ + màu |
| Hai Kit (GPUI, SwiftUI) lệch nhau theo thời gian | Cao | API logic ở `core-vm::kit`; id + props chung; checklist parity cùng E2E bridge |
| Khối lượng 1 187 dòng token theme cũ chuyển thủ công sinh lỗi | TB | không viết tay; script + verify CDP |
| 2 code editor (gpui-component, TextKit 2) lệch hành vi như 2 terminal | Cao | Highlight dùng chung `core-syntax`; logic editor thuần (find, keys, outline, autosave) ở `core-vm::editor`; golden chung (R1A-17, X19) |
| Chuỗi tray / menu cần i18n trước khi có `core-vm` | TB | Catalog ở `ui-base` (crate lá, P1 / P2) |

## 9. Câu hỏi mở cho chủ nhân

- ~~**Q1**~~ Đã chốt (R3 C1, X26): 22 theme thật (7 palette + 15 cũ) + 4 tên cũ trỏ về.
- ~~**Q2**~~ Đã chốt (R3 C2): áp cả màu và hình; nhóm `shape` theo theme, WP-04.14, snapshot mỗi theme cũ.
- **Q3** Sao tĩnh: lớp "twinkle" 7 sao lớn vẽ tĩnh độ mờ 0,6, bỏ hẳn `ccm.starsFx`: đồng ý?
- **Q4** Định dạng số, ngày, thời gian tương đối trong web đang dùng `Intl` hay vue-i18n `n()` / `d()`? (chưa kiểm) Cần biết để chọn `core-vm::format`.
- **Q5** Chord ⌃⌥ + chữ trên mac nằm trong menu thì terminal không nhận chuỗi đó: chấp nhận?
- **Q6** Windows High Contrast: tự chọn palette `mono` hay ngoài phạm vi C11?
- **Q7** Chạy font từ TTF upstream (ghim hash) thay vì fontsource: chấp nhận thêm bước tải và kiểm giấy phép từng họ (OFL, cần giữ `fonts-LICENSES.txt`)?
- **Q8** Sau P12, JSON (`themes.src.json`, `i18n/*.json`) là nguồn viết tay, TS bị xoá: chủ nhân có muốn công cụ soạn (script thêm khoá, `glossary.mjs add`) trước khi flip không?

## Lịch sử sửa

- R1, 09/12/2026: áp X2 (token theme, tính màu, i18n Catalog sang crate lá `ui-base`; `host-core` gọi Catalog không qua `core-vm`), X13 (Kit test không so pixel với web), X17 (đường dẫn Swift theo SPEC-06 mục 1.2), X19 (widget code editor, minimap, code view ảo chỉ đọc, crate `core-syntax`, WP-04.13), X25 (ZoomHud, bảng chủ namespace i18n), X26 (danh sách id theme chốt, 22 + 4 alias, Settings 10 trang, Q1 chờ chủ nhân); R1A-02, R1A-17, R1A-29 (không cuộn ngang), R1A-31 (`font_installed` ở SPEC-01), R1A-36; R1B-19 (test đếm theo danh sách, `i18n-no-raw-keys`); R1C S8, S10.
- R2, 09/12/2026: áp R2B-17 (mục 1.7 phân biệt 24 tập resolved với 22 theme + 4 alias), R2A-24 (phần SPEC-04: không còn "23 theme" ngoài phần câu hỏi Q1). Y1 đến Y18 khác không chạm file này.
- R3, 09/12/2026: áp Z2 (cột "xong khi" tách Agent / Cổng), Z3 (WP-04.2 chủ duy nhất `ui-base::theme`; WP-04.13 chủ duy nhất `core-syntax`), Z4 (mục 7 đổi từ danh sách sang bảng WP cột chuẩn, có phase / máy; WP 2 nửa ghi "Nửa win" / "Nửa mac", giao 2 agent cùng id), Z6 (vòng WP-02.21 ↔ WP-04.13: 04.13 bỏ phụ thuộc 02.21, widget minimap nhận `MinimapRow` làm input), Z9 (04.1 so CDP bằng `tokens-verify.mjs --cdp`, làm theo mặc định câu `themes`, `legacyShape`; 04.9, 04.10 thêm bước; mọi phụ thuộc là id WP: 04.3, 04.4 trỏ WP-05.3, 06.0; 04.7 trỏ WP-01.11, 02.0f; 04.11 trỏ WP-02.5, 02.7; 04.13 trỏ WP-06.S7), R3-15 (thang cỡ chung ở `EXECUTION.md`).
- Áp trả lời R3, 09/12/2026: `reviews/ANSWERS-R3.md` C1 (22 + 4 alias, Q1 đóng), C2 (15 theme cũ áp cả màu + hình: mục 0, 1.4 nhóm `shape` + ví dụ schema, 1.5 nguyên tắc + bảng hình nguồn CSS classic, 1.8 `Shape`, WP-04.14 mới + snapshot mỗi theme cũ, rủi ro, Q2 đóng), C3 + C9 (P12 không sinh CSS cho treemap / preview; editor mac TextKit 2), C31 (agent tự build debug / QA + E2E nhóm WP), C32 (ảnh duyệt từng màn khi xong).
