# ORCA-OP6 report: PARTIAL (mau diff, hang 24, graph xong; chua chup anh, chua lam het chi tiet Orca)

## Da doi
- `ui/kit/diff_line.rs` (moi): `diff_fill` / `diff_word` / `diff_code_line` doc `theme.extra.diff_{add,del}_{bg,gutter,word}` (3 muc: nen dong, ranh so dong, nen chu doi), flatten len `surface`. Dong full width, bo 0, cao 18, khong khe. Dung cho inline (`diffview.rs`), 2 cot (`split_diff.rs`), meta row Changes, diff trong Git log. `MARK_TINT` bo.
- `features/changes/row.rs` (moi): hang file cao 24, gap 4, pl 8 pr 12, chu 12, hover `rail_hover`, chon `rail_selected`, bo 0; chu trang thai w16.
- `ui/kit/log_graph.rs`: lane 11, pad 11, 5 mau `graph_1..5`, HEAD r6.5 + cham 1.5, merge r4.5 / lo r2, nut r3.5, net 1.5. `graph_cell` them tham so `merge`.
- Test cu doi theo gia tri moi (khong ha nguong): `gitlog/model/tests.rs` (lane 11, width 22/44, 5 slot, cap mau trung 0 va 5).

## Test that
- `tests/diff_orca.rs` 4 test (mau neutral-light/dark dung hex Orca sai so 1.2%; muc tang dan + ink >= 4.5 tren moi theme `ThemeId::ALL`; dong 18x600 khong khe; hang so graph): xanh. `tests/diff_orca_rows.rs` 2 test (Changes 24, Git log 24): Changes DO truoc khi sua (28), xanh sau. Test mau viet SAU khi sua code (khong co ban do).
- Cac file test: diff_orca, diff_orca_rows, git_log, diff_inline, diff_split, diff_splitsel, diff_select: 56 pass. `--lib gitlog ui::kit features::changes`: 246 pass. clippy `--all-targets -D warnings` sach.
- `--test arch`: 2 do do file nguoi khac (`features/workspace/look.rs:28` rgb(, key `chat.user` thieu).

## Con lech Orca
- Hang file Changes chua doi thu tu (icon file dau, ten + thu muc muted 11, nut stage hien khi hover); nut stage / discard van hien san.
- Duong cong graph van la bezier 8 buoc, chua phai cung tron r5 + doan ngang cua Orca; chua co node boundary (incoming / outgoing).
- Hang file trong commit (py4 pl36, nen muted 20%, vach trai 1), the ghi chu 420, vung chon ghi chu ring 38%: chua lam.
- Ket noi gutter 2 cot van dung `diff_add/diff_del` toan phan.

## CHUA KIEM
- Chua chup anh (`.jin/shots-op6/` rong), CHUA NHIN. Chua chay `scene_shots`.

## Ngoai pham vi
- `ui/kit/mod.rs`: them `mod diff_line;` + 1 dong `pub use diff_line::{diff_code_line, diff_fill, diff_word};`. `code.rs` (OP7) khong dong den; `row_fill` cu con cho viewer file.

## Index
`win-git.md`: dong diff dung `diff_line.rs` (extra diff_*), hang Changes `row.rs`, graph 5 mau.

## Commit
feat(win): Orca diff tints from theme extras, 24px Changes rows and Orca git graph lanes, nodes and colours
