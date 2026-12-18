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
Chi tiết chrome / elevation / minimap / editor: `.code_index/archive/win-kit-wp0415.md`.
- Files viewer (`features/files`) dùng `CodeSyntax`; diff (`changes`) vẫn lexer cũ (đoạn diff không parse được). Chưa có editor đầy đủ.

`list_row.rs::row(name, label, selected, cx)` = `list_row` + id `kit.row.<name>` + `mark(..., "option")`, khớp `kitID("row", ...)` của mac. Segment id là `kit.segmented.<name>.<value>` (palette scope tab dùng `segmented`).

Orca OP8 / OP11B: `dialog_sized` / `DialogSize::apply` max_w 100% (96% co theo wrapper nên lệch 403 thay 420), max_h 92% giữ nguyên; `kit::setting_row` nhãn 14 / mô tả 12 (token `tokens/parts.rs::SettingRow`; select giữ h28); code viewer ROW 19 / TEXT 14 (`parts::CodeView`, dùng ở `ui/kit/code.rs::code_line_ext`, `code_view.rs::CodeScroll::viewer`), diff dùng `CodeView::ROW` 19 (FIX10B, xem dòng dưới); terminal mặc định 14 (`ui/fonts.rs::TERM_SIZE`). Test `kit_dialog_op11b.rs`, `kit_setting_row_op11b.rs`, `kit_code_view_op11b.rs`, `term_size_op11b.rs`.
- Orca FIX10B: dòng diff dùng `CodeView::ROW` 19 (`apps/win/src/ui/kit/diff_line.rs`, `diffview.rs`, `split_diff.rs`, `split_select.rs`). Chip palette tự vẽ theo `apps/win/src/ui/tokens/parts.rs::Palette`. Test `apps/win/tests/fix10b_forms.rs`, `kit_code_view_op11b.rs`.
- Orca FIX11B / FIX11C: `split_diff::connector_fill` (tint từ extra diff), `diff_line` vùng chọn ghi chú 38% + vạch 3px, tokens `CommitFile`, `NoteCard`, `MdPreview`, `Editor`; `kit::gutter_width(total)` cột số dòng chung viewer + editor (`ui/kit/code_editor.rs` 14/19).

- FIX12C: `ui/kit/editor_scrollbar.rs` thanh cuộn dọc editor 14 (`thumb`, `offset_after_drag`, `offset_after_page`, min `Editor::SB_MIN`), nối ở `code_editor.rs`.
