# WIN-03.10W-a report: terminal Windows vẽ GPUI

## Audit đầu (có / thiếu trước khi làm)

| Mục brief | Trước | Sau |
|---|---|---|
| Grid: nền gộp đoạn, run theo style, wide bỏ spacer | có (`paint.rs`, `rows.rs` từ SKELETON) | giữ, sửa nhỏ |
| Damage (chỉ vẽ lại dòng đổi) | không: hash lại mọi dòng hiện mỗi frame | `Term::damage()` + `reset_damage()` dưới khoá, chỉ hash lại dòng damage (`cache.rs::RowHashes`); cuộn / resize / theme = full |
| Cache dòng shaped | có, theo hash nội dung, bỏ khi > 4 x số dòng | `cache.rs::LineCache` LRU max 2000 dòng / pane (spec 3.2), không bỏ dưới 2 x số dòng hiện; map màu max 4096 |
| Font fallback CJK, emoji, Nerd | thiếu (chỉ Cascadia, Consolas, Noto Symbols) | `font.rs::chain`: font user > 7 Nerd Font (giống web `fonts.ts`) > Cascadia Mono > Consolas > Noto Symbols 1/2 (bundle) > Segoe UI Emoji > Segoe UI Symbol > MS Gothic > Microsoft YaHei UI > Malgun Gothic |
| Tắt ligature | thiếu | `calt` = 0, `liga` = 0 |
| Cell size | advance `m`, lineHeight 1.4 | advance `M`, lineHeight 1.25 (spec 3.3, web `TermPane.vue`), snap theo pixel thiết bị; đổi DPI đo lại |
| Con trỏ block / bar / underline | chỉ ô đặc alpha 0,8 / 0,35 | `element.rs`: DECSCUSR (block, bar, underline, hollow, ẩn), mặc định bar như web; block có chữ dưới con trỏ màu `cursor_text` |
| Nháy | thiếu | 530 ms chỉ khi pane focus, dừng sau 15 s không gõ (không timer khi đứng yên), gõ thì hiện lại ngay |
| Unfocused hollow | thiếu | mất focus: viền 1 px mọi kiểu con trỏ |
| ANSI 16 + 256 + truecolor | có (palette `ui-base`) | giữ |
| bold-bright | thiếu (palette để caller làm) | màu 0-7 + bold đổi sang 8-15 (xterm.js mặc định) |
| dim | có (alpha 0,6) | giữ |
| inverse | có | giữ |
| underline / undercurl | mọi kiểu vẽ 1 nét thẳng | undercurl = wavy, double = nét 2 px, màu SGR 58 nếu có (vào cả hash dòng) |
| strikethrough | thiếu | có |
| Selection | có | mất focus dùng `selection_inactive` |
| Dấu tổ hợp (NFD) | `force_width` chia theo số ký tự nên dòng có dấu bị co | `force_width` = 1 cell (GPUI tự giữ dấu tổ hợp), cell có zero-width hoặc wide thành seg riêng, wide không ép |
| Preedit IME | `force_width` cùng lỗi | 1 cell khi toàn ký tự hẹp, không ép khi có CJK; font terminal |

Tách theo file spec: `term/element.rs` (con trỏ, nháy), `term/paint.rs` (snapshot + paint + preedit), `term/cache.rs`, `term/font.rs`, `term/rows.rs` (plan dòng). `TerminalElement` vẫn là `canvas` trong `view.rs` (không viết lại phần đang chạy đúng; tên file `element.rs` chứa phần con trỏ).

## Đã đổi

- Mới: `apps/win/src/term/{font,cache,element}.rs`.
- Sửa: `term/rows.rs`, `term/paint.rs`, `term/view.rs` (nháy, `fixture` / `with_model` / `paint_stats` / `grid_bounds`, focus đọc lúc paint), `term/session.rs` (`bytes`, `from_model`), `term/mod.rs` (pub `cache`, `element`, `font`, `paint`, `rows` cho test).
- Test: `apps/win/tests/term_paint.rs`, `term_paint_gpui.rs`, `term_paint_shots.rs` (feature `qa-shot`, `#[ignore]`), `tests/term_support/mod.rs` (replay fixture của `term-core`, không chép fixture).
- Ảnh chuẩn: `apps/win/tests/golden/term/<case>--orrery-{dark,light}.png`, 60 ảnh, 1,7 MB.
- `.code_index/win.md`: dòng "Terminal vẽ".

## Test

- `cargo test --locked -j 8 --test term_paint --test term_paint_gpui --lib -- term`: xanh (unit term 50, parity 3, gpui 7).
- Parity 30 fixture `term-core` (`grid_parity_thirty_fixtures_text_matches_model`): chữ vẽ ra từng dòng = `row_text` của model và = `expect/<case>/screen.txt`; `grid_parity_styles_match_grid_json`: nền, B / I / S / U / D khớp `grid.json` (> 50 run).
- GPUI (`term_paint_gpui.rs`): frame đầu hash 24 dòng, frame đứng yên shape 0 dòng, thêm 1 dòng shape <= 2; cuộn 1 dòng chỉ shape 1 dòng mới; `?25l` không vẽ con trỏ; mất focus = 4 cạnh; 10 ô nền liền = 1 quad; đổi theme shape lại; 3 000 dòng 120 x 40 x 60 frame shape 0.
- Full suite `cargo test --locked -j 8 --no-fail-fast` (apps/win): exit 0, 49 binary test, 1 009 passed, 0 failed.
- Clippy `--all-targets -D warnings`: 0 lỗi ở `term/*` và `tests/term_paint*`; crate vẫn đỏ vì file ngoài gói (xem cuối report).

## Ảnh (NHÌN)

- Lệnh: `cargo test --locked -j 8 --features qa-shot --test term_paint_shots -- --ignored --nocapture` (mở 1 cửa sổ GPUI thật, `render_to_image` DirectX, cắt đúng grid + 8 px). `TERM_SHOT=<tên>` chụp 1 case.
- Đã xem: `sgr-styles` (bold, italic, underline, strike, inverse, dim, undercurl đỏ, con trỏ rỗng), `wide-cjk` (CJK 2 cột, wrap đúng), `vi-nfd` (dấu tổ hợp đúng chỗ), `emoji-zwj` (light).
- Kiểm bằng script 60 ảnh: nền đúng theme (dark 11,11,12; light 251,251,252), `color-256` 258 màu, `truecolor` 9 748 màu, không ảnh trống.
- Cổng G5: chủ nhân duyệt 60 ảnh.

## Hiệu năng

- Đứng yên: 0 dòng shape, chỉ hash lại dòng con trỏ (damage); 1 dòng mới: shape <= 2 dòng; cuộn: chỉ dòng mới vào.
- Test platform: frame đứng yên 120 x 40 khoảng 0,07 ms (text system test, không phải số app thật). S1 mục 2, 7 đo trên app: chưa đo lại (cần build app + bench spike), giữ số S1 (paint p95 1,1 ms, 6 pane 59,9 fps) làm mốc.
- Không clone grid: dưới khoá chỉ hash dòng damage + gom plan cho dòng thiếu cache, shape ngoài khoá.

## Lệch spec / còn treo

- Emoji ZWJ: gia đình 4 người, cờ cầu vồng, ngón tay + màu da vẽ thành nhiều glyph tràn sang ô kế (GPUI fallback DirectWrite tách cluster). Cần xem `gpui-pre` shape với fallback emoji, ngoài phạm vi gói.
- Mặc định con trỏ: `alacritty` không phân biệt "chưa đặt" với DECSCUSR 2 (block đứng yên), nên block đứng yên hiện thành bar (giống web).
- Nháy dừng sau 15 s không gõ (web nháy mãi): để không timer vẽ khi đứng yên (spec 3.2).
- Danh sách fallback nằm ở `apps/win/src/term/font.rs`, không ở `term-core::font` (spec 3.3) vì `term-core` ngoài phạm vi; mac dùng cùng thứ tự thì chuyển sang `term-core` sau.
- Damage: một session có 2 view cùng vẽ thì view sau có thể sót dòng (reset damage dùng chung); hiện mỗi session 1 view.
- Synchronized update DEC 2026: `alacritty` `Processor` tự giữ byte trong khối đồng bộ, renderer không cần làm thêm.
- `term_paint_shots` kết thúc bằng `process::exit` (quit GPUI trên thread test panic khi thoát).
- Clippy `-D warnings` của crate đang vỡ ở file không thuộc gói: `src/window/frame.rs:36` (`unnecessary_filter_map`) và `tests/board_p45.rs:275` (`Box::new(_)` of default). Allow 2 lint đó thì còn lỗi ở `src/features/orbit/{detail,edit}.rs` (agent khác đang sửa). File của gói này không có cảnh báo.

## Commit message đề xuất

`feat(win-term): GPUI terminal paint with damage-driven row hashing, LRU line cache (2000), font fallback (Nerd, emoji, CJK) with ligatures off, cursor shapes and blink, bold-bright, undercurl, strikethrough; 30-case grid parity tests and 60 golden shots (WP-03.10W-a)`

## Vòng 1 review (0 HIGH / 4 MED)

- MED1 `paint.rs`: `trust_damage` trả `Dirty::All` khi `display_offset != 0`. Test `paint::tests::damage_is_trusted_only_at_bottom_on_unshared_model`; test gpui `scrolled_view_rehashes_everything_when_history_is_full` xanh cả trước lẫn sau khi sửa, vì alacritty đã full damage ở ca này, nên không dùng được làm test tái hiện.
- MED2: `TermSession::shares_model()` (session remote dùng chung `feed.model`) thì `Dirty::All`. Test `two_views_on_one_shared_feed_both_see_new_rows`: khi tạm gỡ bản sửa thì đỏ (`hashed 1, shaped 0`, view 2 vẽ nội dung cũ), sửa vào thì xanh.
- MED3: `CursorPaint.blinking` lấy từ `CursorStyle`, `cursor_visible(focused, blinking, blink_on)`: con trỏ đứng yên không tắt theo nhịp nháy. Test `element::tests::steady_cursor_never_blinks_off`.
- MED4: Block luôn là Block. Mặc định bar nháy giống web làm bằng `session::bar_cursor_default` (`Config.default_cursor_style = Beam, blinking`, giữ `scrolling_history = scrollback + SLACK_LINES`), áp cho `TermFeed::new`, `bytes`, `spawn`. Test `steady_block_stays_block_and_default_is_blinking_bar` (mặc định = bar, `CSI 2 q` = block, `CSI 0 q` về bar); sửa test `element.rs`.
- LOW: chỉ nháy khi cửa sổ active; nháy hết idle thì đặt cờ `blink_done`, render sau dọn task; focus lại thì reset `last_input`, nháy lại. Quad con trỏ vẽ sau chữ, nên ô dưới block không còn vẽ chữ 2 lần. Bỏ trùng plan bằng `HashSet`.
- Ảnh chuẩn: sinh lại 60, đổi 0 (so pixel với bản trước; ảnh chụp lúc mất focus nên đều là viền rỗng).
- Test: full `cargo test --locked -j 8 --no-fail-fast` 1 016 pass, 0 fail; `cargo clippy --locked -j 8 --all-targets -- -D warnings` exit 0.
