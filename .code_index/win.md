# win: app Windows GPUI (`apps/win`, khung sớm)

Khung app native Windows theo wireframe Orca (`.planning/native-ui/wireframe-orca/index.html`), cây module theo SPEC-05 §1.2. Workspace Cargo riêng (`apps/win/Cargo.toml`, `Cargo.lock` riêng, `rust-toolchain.toml` = 1.100.1), cặp pin `gpui-kit =0.13.0` + `gpui-pre =0.3.16` (`apps/win/GPUI_PIN.md`). Chạy được trên mac (backend GPUI macOS) để dev / test / chụp. Report: `.planning/native-ui/wp/WIN-SKELETON-report.md`.

## Đường vào

| Việc | File |
|---|---|
| Vào app, cờ dòng lệnh | `apps/win/src/main.rs`, `apps/win/src/boot/args.rs::parse` (`--fixture`, `--core=addr`, `--theme`, `--locale`, `--open=a,b`, `--shell`, `--chat`, `--size`, `--no-cache`) |
| Mở cửa sổ, global (font, theme, i18n, phím) | `apps/win/src/window/main_win.rs::run`, `install_globals` |
| Chụp offscreen cho QA (feature `qa-shot`) | `apps/win/src/window/qa_shot.rs::schedule` (env `ORRERY_WIN_SHOT`, `ORRERY_WIN_SHOT_DELAY_MS`) |
| Root: rail + workspace + statusbar + palette, action | `apps/win/src/app/root.rs::Root`, `apps/win/src/app/keymap.rs::bindings`, `apps/win/src/app/commands.rs::catalog` |

## Tầng

| Tầng | File chính |
|---|---|
| Nguồn dữ liệu | `apps/win/src/vm/source.rs::SessionSource` (trait), `vm/dev_core.rs::DevCoreSource` (WS `/ws` của `orrery-core serve --dev`, backoff max 10s), `vm/fixture.rs::FixtureSource` (6 session giống wireframe + 2 màn ANSI) |
| DTO + reducer thuần | `vm/dto.rs` (serde tối thiểu theo `packages/shared/src/types.ts`, `parse_frame`, `apply_patch`), `vm/state.rs::MonitorState::apply`, `vm/status.rs::Status`, `vm/tree.rs::build` (máy > project > nhánh > session > subagent) |
| Store (Entity) | `vm/model.rs::VmModel` (gom batch 1 notify mỗi vòng, cache snapshot `vm/cache.rs`) |
| Kit + token | `apps/win/src/ui/tokens.rs`, `ui/theme.rs`, `ui/fonts.rs`, `ui/i18n.rs`, `ui/icons.rs`, `ui/kit/` |
| Feature | `features/rail/` (`rows.rs::flatten` thuần, `view.rs` uniform_list), `features/workspace/` (`layout.rs::Layout` thuần, `view.rs`, `pane.rs`, `chat.rs`), `features/palette/` (`filter.rs::rank`, `view.rs`), `features/statusbar/view.rs` |
| Terminal | `apps/win/src/term/session.rs::TermSession` (portable-pty + `term_core::TermModel`), `term/view.rs::TerminalView`, `term/paint.rs`, `term/rows.rs` (cache dòng theo hash, theo spike s1), `term/keys.rs`, `term/ime.rs` |

## Bộ kit (design system, tên theo SPEC-04 §5, khớp kit mac `apps/mac/Sources/OrreryUI/Kit/`)

| Nhóm | API (`crate::ui::kit::*`) |
|---|---|
| Token | `Space` (XXS 2 … X4L 24), `Radius` (TAG 6, CONTROL 8, CARD 12, DIALOG 18), `Size` (ROW 32, RAIL 264, TAB_STRIP 36, PANE_HEAD 34, STATUS_BAR 28, ICON 14 …), `Type` (XS 11.5, SM 12, BASE 13, MD 14, TERM 12.5) ở `ui/tokens.rs`; màu chỉ qua `Theme` (`ui/theme.rs`) |
| Chữ, icon | `text(s, size, Tone)`, `body`, `caption`, `heading`, `mono`, `truncate`, `icon(Icon, Tone)`, `icon_lg`; `Tone` = Primary, Secondary, Tertiary, Accent, Status |
| Nút, chip | `button(id, icon, label, ButtonKind::{Primary,Secondary,Ghost,Danger}, enabled)`, `icon_button`, `chip`, `kbd`, `segmented` + `segment` |
| Trạng thái | `status_icon`, `status_badge` (icon + chữ + màu), `status_label`, `attention_badge`, `count`, `tag`, `dot`, `meter` |
| Danh sách | `list_row(id, selected)`, `indent(depth)`, `fold_slot`, `menu_section` |
| Khung | `panel(Elevation::{Hairline,Raised,Floating})`, `shadow`, `sidebar`, `chrome_bar`, `tab_strip`, `tab`, `pane_header`, `crumb_sep`, `split_divider`, `rule`, `vrule`, `scrim`, `canvas_fill` |
| Nổi | `popover`, `menu_item`, `tip(text)` (tooltip) |
| Nhập | `text_field(value, placeholder, focused)` (hiển thị; phím do view nhận) |
| Trạng thái rỗng | `empty_state(icon, title, body)`, `shimmer(rows)` (khối tĩnh, không animation) |

## Bất biến

- Feature chỉ ghép kit + token: `apps/win/tests/arch.rs` chặn `px(`, màu thô, `font(`, chuỗi literal trong `.child("…")`, import chéo feature, comment, file > 400 dòng.
- Chuỗi UI qua `ui/i18n.rs::t` / `t_args` (Catalog `ui-base`, file `apps/win/i18n/{en,vi}.json`, cùng bộ khoá); ký tự `@` phải viết `{'@'}` (cú pháp vue-i18n).
- Theme: `orrery-light` / `orrery-dark` / `galaxy` resolve từ `ui-base` (token `packages/mist-tokens/dist/themes.json`); galaxy ép canvas / chrome / surface / well = `#000000`, không sao; test contrast ≥ 4.5.
- Trạng thái luôn icon + chữ (tooltip ở rail) + màu; mỗi `Status` có icon riêng (`vm/status.rs` test).
- `ctrl-k` không bind trong ngữ cảnh `Terminal` (`NoAction`), phím app dùng `ctrl-shift-*` / `cmd-*`.
- Không vòng lặp nền: UI chỉ vẽ khi có event (WS, PTY wake bounded(1)), idle CPU ~0; save cache 1 lần sau 10s khi dữ liệu đổi.
- Không comment trong code; "tại sao" ghi ở đây hoặc report.

## Liên kết

SPEC: `.planning/native-ui/SPEC-05-win-gpui.md`, `.planning/native-ui/SPEC-04-design-system.md`, `.planning/PLAN-orca-ui.md`. Spike: `spikes/native/s1-term-win/`. Crate dùng chung (path dep chỉ đọc): `apps/core/crates/ui-base`, `apps/core/crates/term-core` (`term-core.md`). Kit mac tương ứng: `mac.md`.
