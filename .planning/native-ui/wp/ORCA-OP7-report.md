# ORCA-OP7 report: PARTIAL (hang, header, toolbar, quick open, scale markdown xong; chua doi co chu code, chua chup anh)

## Da doi
- `features/files/look.rs` (moi): `tree_row` (h26, bo 6, px8, gap4, chu 12, chon `extra.file_selected` + vien `line`, hover `hover`), `row_pad_left` (giu TREE_INDENT 10), `tree_toolbar` (h28 px8, ten project 12/500), `editor_head` (h32, px14, py3, nen `editor_surface`, vach duoi `line` 72%), `head_path` (mono 12 muted), `heading_scale` / `heading_weight` (Orca: 1.85 / 1.4 / 1.15 / 1 / 0.92, h1 dam 700).
- `render.rs`: hang cay dung `tree_row`, icon + chevron 12; header thanh editor-head (nut cay, duong dan mono, tim, wrap); vung xem co nen `editor_surface`. `explore_render.rs`: them thanh cong cu tren tab. `md_view.rs`: heading theo scale Orca, line-height 1.7 (than) / 1.3 (heading).
- Quick open: `ui/kit/quick_look.rs` (moi, hang so), `quickopen/render.rs`: rong 660 (max 90% cua so), bo 10, o go cao 36, hang 28 (px12 gap8 icon14 chu14, bo 6, chon `palette_selected`), chan trang: dem trai, phim `Enter` Open / `Esc` Close / `↑↓` Move ben phai, vach tren 60%. `ui/kit/mod.rs`: 1 dong `pub mod quick_look;`.
- i18n en + vi: them `quick.foot.open|close|move` (khong sap xep lai).

## Test that
- `tests/files_orca7.rs` 7 test. DO truoc khi sua: hang 28 (can 26), header 24 (can 32), quick open 560 (can 660), toolbar chua co, scale h1 1.6: 7/7 do. Xanh sau: 7/7 (bounds that, sai so 0.5px, 2 theme neutral).
- Xanh: arch (5), files_view8 (11), files_view8_core, files_view8_hostile, files_view8_watch, files_select14 (7), files_select14_md (6), files_select14_tree, find_win6 (18), kit_atoms (14). `clippy --all-targets -D warnings` sach.

## Con lech Orca
- Co chu / dong cua code viewer: Orca 14px, dong ~19 (Monaco); Orrery 12px / 18 (`Size::CODE_ROW` dung chung voi diff, select, code_editor, test cu). Chua doi.
- Chu trang thai git ben phai hang cay (10/600), icon theo loai file, hang ket qua tim 24 / 28 / 20 (chua dung `Files::FIND_*`), hover hang dang chon, vach cuon editor 14, minimap, padding tren editor 6: chua lam.
- Markdown: bang, code block, quote chua doi theo `markdown-preview.css`; `ui/kit/markdown.rs` (dung cho chat) khong doi.
- Quick open: shadow lop Palette, hang ky hieu (#symbol), nhom recent chua theo Orca (chi giu the "recent").

## CHUA KIEM
- Chua chup anh (`.jin/shots-op7/` rong): CHUA NHIN. Test chay tren cua so test 1920 rong.
- Header co the day nut tim / wrap ra ngoai khi cua so hep (h co dinh 32, input cao ~29).

## Ngoai pham vi
- Luc chay, `features/launch` va `features/settings` cua agent khac tam hong compile; da cho va chay lai.

## Index (de xuat)
`win-files.md`: `features/files/look.rs` (hang 26, toolbar 28, header 32, scale md); `win-find.md`: quick open dung `ui/kit/quick_look.rs`.

## Commit
feat(win): Orca 26px Files rows, 28px toolbar, 32px editor header, markdown heading scale and 660px quick open
