# win-kit: design system GPUI (`apps/win/src/ui/kit`, `ui/tokens.rs`, `ui/theme.rs`, `ui/syntax`)

Feature chỉ ghép kit + token (`apps/win/tests/arch.rs` chặn `px(` / màu / font thô, `.child("…")`, import chéo feature, comment, file > 400 dòng, khoá i18n thiếu en / vi). Tên khớp kit mac (`mac-kit.md`). App: `win.md`.

## Token

- `Space` (XXS 2 … X4L 24, `TREE_INDENT` 10), `Radius` (TAG 6, CONTROL 8, CARD 12, DIALOG 18), `Size` (ROW 32, CONTROL 28, PANE_HEAD 34, `SIDE` 220 / `SIDE_MIN` 160 cho cột trái có thể kéo, `GUTTER` 44, `CODE_ROW` 18, `SETTINGS_W/H` 680 x 480, `SETTINGS_NAV`, `KEYS_W`, `COMMENT_W`, `TIMELINE_H` 10, `STRIP_W`, `STATUS_W`, `DETAIL_W` 420, `MENU_W` …), `Type`.
- `ThemeId` = chỉ số vào `ui_base::theme::generated::VARIANTS` (28 khoá; `ThemeId::ALL`, `CORE` 3 theme cũ, `parse` nhận cả alias, `display_name`, `theme_label`). `Theme::load(id)` đọc `Tokens` typed + giữ `tokens: Arc<Tokens>` và `shape`; `ui/theme_component.rs::component_colors/apply` đổ sang `gpui_kit::component::theme::ThemeColor` khi có global `Theme` của gpui-component (test `#[gpui::test]` đổi 28 theme không panic). `Theme` (galaxy đen thuần) + `SyntaxColors` từ token `syn-*` (`readable` kéo lightness tới contrast ≥ 3.2 trên surface, test 3 theme), `contrast_ratio`, `mix`.

## Widget

| Nhóm | API (`crate::ui::kit::*`) |
|---|---|
| Chữ, icon | `text`, `body`, `caption`, `heading`, `mono`, `truncate`, `strong`, `icon`, `icon_lg`, `text_width`, `tag_width`; `Tone` |
| Nút | `button` (Primary / Secondary / Ghost / Danger; viền chỉ có ở Secondary, cùng div với nền + bo góc), `icon_button`, `toggle_button` (bật = nền `fill_strong`), `chip`, `filter_chip`, `tone_chip`, `kbd`, `segmented` + `segment` (khung có padding 2, segment bo `Radius::TAG` riêng, không còn `overflow_hidden` cắt góc vuông), `button_row` |
| Trạng thái | `status_icon`, `status_badge`, `status_label`, `attention_badge`, `count`, `tag`, `dot`, `meter` |
| Khung | `list_row`, `status_row` (chờ / lỗi tô nền màu status 0.12, chọn 0.24; vẫn có icon + chữ), `indent`, `fold_slot`, `menu_section`, `menu_item`, `panel`, `card`, `code_block`, `page_header`, `group_header`, `sidebar`, `chrome_bar`, `tab_strip`, `tab` (viền chỉ khi active), `pane_header`, `seam` + `seam_hit`, `drop_edge`, `rule`, `vrule`, `scrim`, `split_divider` |
| Chia cột | `resizable_split(SplitSpec { id, width, collapsed }, side, main, cx, on_width)`: cột trái mặc định `Size::SIDE`, min `SIDE_MIN`, max 45% (`clamp_side`), kéo qua `seam_hit` trên `split_divider` (payload `SideDrag(id)`), đúp click trả về mặc định (`on_width(None)`), `collapsed` ẩn cả cột + seam. `path_label(path, chars)` = tên file + thư mục mờ cắt giữa (`middle_ellipsis`, `split_path`, `path_chars`) |
| Code | `code_line(CodeLine { gutters, text, tone, marks, current, spans, wrap, selected })`: nền dòng + gutter tô từ mép tới mép (`row_fill`: gutter đậm hơn dòng, `ROW_TINT` 0.16 / `GUTTER_TINT` 0.28, chọn thêm `focus` 0.22), bo 0, không khe; `merge_highlights` gộp màu syntax + nền match tìm không chồng. `code_view(id, widest, wrap, &mut CodeScroll, cx, row)`: wrap = `list` (cao thay đổi), không wrap = `uniform_list` `Unconstrained` + `with_width_from_item(widest)` (cuộn ngang); `CodeScroll::{sync, scroll_to, visible}`, `widest_line` |
| Timeline | `timeline_strip(&[Segment], tall, cx)`: track bo `Radius::TAG`, đoạn tuyệt đối theo tỉ lệ (min 0.4%), màu `seg_color` (chạy = working, xong = done nhạt, lỗi = error) |
| Nổi | `context_menu(pos, content)` / `floating(pos, width, content)` (deferred + anchored, chặn mouse down lan ra ngoài; `menu_item` có pressed `fill_strong`), `banner(icon, status)` (nền tint status, viền), `sidebar_w(width)`, `popover`, `tip`, `dialog`, `field_group`, `option_card`, `radio`, `field_box`, `DragGhost` |
| Nhập, rỗng | `TextInput` (IME), `text_field`, `empty_state`, `shimmer` |

## Syntax (`ui/syntax`)

`Lang::detect(path)` (swift, kotlin, rust, ts, js, json, md, yaml, toml), `tokenize(lang, line, state) -> (Vec<Span>, LineState)`, `line_states(lang, lines)` chạy nền 1 lượt khi mở file / diff, render chỉ tokenize dòng đang thấy. Dòng > `MAX_LINE` 4096 byte bỏ qua. Không regex, không panic với UTF-8 bất kỳ (test 2 MB).

## Gallery QA

`orrery-win --page=gallery --theme=<id>` (build `--features qa-shot`, env `ORRERY_WIN_SHOT`) vẽ `window/gallery.rs::KitGallery`: mọi kiểu nút bật / tắt, icon / toggle, chip, segmented, tab, menu, dòng code cộng / trừ / chọn. Icon mới round 5: `account`, `orbit`, `chart`, `more`, `filter`, `trash`; round 6: `snooze`, `board`, `grid`, `layout`, `focus`, `expand`, `list` (token `RAIL_COMPACT` / `RAIL_ICONS`, `PEEK_W`, `BOARD_*`, `OVERVIEW_*`, `CMD_*`, `BANNER`). Hover / pressed không chụp được offscreen.

Font chọn được (UI / code): `apps/win/src/ui/fonts.rs` (`select`, `apply_prefs`, `installed`), xem `fonts.md`.

## Shape theo theme (WP-04.14 win)

`ui/shape.rs`: `Corner {Tag, Control, Card, Dialog}` + `radius(c, cx)` đọc `theme(cx).shape` (`radius_inner / control / card / window`), `row_h`, `tab_h`, `pane_head_h`, `gap_shell`, `pane_ring_w`, `label_text` (uppercase khi `label_upper`), `label` (mono khi `label_mono`), `parse_shadow(css)` + `card_shadow(cx)` (`Shape.card_shadow`; `None` thì `shadow(Raised)` dùng `theme.shadow` như cũ). Kit lấy bo góc qua `shape::radius` (surface, card, controls, button, form, dialog, status, segmented, list_row, banner, toggle, textarea, tooltip, tip, timeline, keycapture, markdown, accordion, qr, select...), mật độ `list_row` / `tab` / `pane_header`, nhãn `menu_section`, bóng `shadow(Raised)`. Còn dùng `Radius::*` const: `colorpicker`, `chart_small` (closure paint không có `cx`). `label_tracking_milli_em` chưa áp: GPUI 0.3.16 không có letter-spacing. Lưu ý: theme next (galaxy, orrery, mist...) dùng `FRAME_SHAPE` (card 18, control 12, inner 8, window 24) nên bo góc lớn hơn const `Radius::*` cũ (12 / 8 / 6 / 18); theme cũ khớp const. Test `tests/theme_shape.rs`; `Spinner` / motion: xem `motion.md`.

## WP-04.15 + 04.13 nửa win
- `ui/chrome.rs`: `Theme.elev` (`ui_base::theme::elevation::Chrome`, nạp cùng `Tokens` bằng `Chrome::of_map`, thay `Theme.shadow`). `box_shadow(ShadowSpec)` = dy / blur / spread / color; `level_shadow`, `ring`, `hairline`, `tints`, `pane(th) -> PaneStyle { geom: PaneChrome::of(shape), colors }`. Không rẽ nhánh id theme.
- `kit/surface.rs`: `shadow(Elevation)` và `panel` đọc `elev` (Raised không ring; Hairline và Floating ring 1px hairline). `kit/tab.rs` pill active = `tint_selected` + viền pane, hover = `tint_hover`. `kit/card.rs`, `kit/drag.rs` viền hairline. Bỏ nhánh `shape::card_shadow` ở Raised (hàm vẫn còn trong `ui/shape.rs`, không dùng ở kit).
- `ui/syntax/engine.rs::CodeSyntax::new(path, text)`: core-syntax `Highlighter` (tree) cho 32 ngôn ngữ, ngoài đó rơi về lexer cũ, quá `within_limit` thì plain (`is_limited()` hiện dòng `files.plain`). `line(ix, text)` chỉ tính cửa sổ `WINDOW_LINES` quanh dòng đang vẽ, cache; span byte UTF-8 tương đối dòng. `edit(start, old_len, repl)` cho editor. Scope -> `SyntaxColors` (`Var` -> `key` = `syn_var`, `Punct` -> `punct` = well ink).
- `kit/minimap.rs`: `Minimap` (`MinimapRow` + `visible` + `on_seek`, max 240 dải) gắn ở Files viewer (`CodeScroll::visible(wrap)`, `FilesView::seek`, dòng match tô `Match`).
- Editor: `kit/code_editor.rs` `CodeEditor` (uniform_list ảo, IME qua `EntityInputHandler`, `CodeSyntax::edit` tăng dần) trên `editor_state.rs` (selection, undo gom nhóm, IME marked; `ime.rs`, `tests.rs`), `editor_buf.rs` (Vec dòng LF, utf16), `editor_keys.rs` (phím thuần). Chưa gắn màn nào (Files vẫn chỉ đọc).
- Files viewer (`features/files`) dùng `CodeSyntax`; diff (`changes`) vẫn lexer cũ (đoạn diff không parse được). Chưa có editor đầy đủ.
