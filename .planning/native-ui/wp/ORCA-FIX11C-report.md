# ORCA-FIX11C report: DONE (4 muc, con 3 lech nho)

## Doi (file:line gan dung)
1. Cay Files
   - Chu trang thai git ben phai hang (10/600, mau theo trang thai, chu M/A/D/R/U/!/T, cach mep 8 + pad hang 8 = 16 nhu Orca): `features/files/render.rs` (tree_rows_el), `features/files/marks.rs` (moi, `GitMarks`, `mark_color` qua `theme::readable`). Thu muc hien chu cua con nang nhat (Conflicted > Deleted > Modified > Renamed/Added > Untracked).
   - Nguon: `FindSource::marks` (default rong) `vm/find.rs`; that `vm/find_host.rs` (ProcessGitSource status + top_level), mau `vm/find_sample.rs`. Nap nen o `explore.rs::load_marks` (sau is_repo va sau moi lan `tree_sync::synced`, bo ket qua cu bang `marks_run`).
   - Icon theo loai file + folder mo: `features/files/kind.rs`; icon moi `FileCode/FileText/FileImage/FileData/FolderOpen` (`ui/icons.rs` chi them, 5 svg trong `assets/icons/`). Dung ca o hang ket qua tim.
   - Hover hang dang chon sang hon (`look.rs::selected_hover`).
   - Ket qua tim: file 28 (`FIND_HIT_H`), match 20 (`FIND_LINE_H`) theo `CombinedSearchResults.tsx` (file 28 / match 20 / hang ten 24). Mixed height nen doi `uniform_list` sang `gpui::list` (`ExplorePane.search_list/todo_list`, `sync_lists` giu vi tri cuon). `FIND_FILE_H` 24 chua dung (chua co nhom "ten file" nhu Orca).
2. Markdown preview (`md_view.rs`, token `parts::MdPreview`): o bang pad 14/8, chu 0.95em, hang dau 0.85em dam, ke luoi doc, soc hang chan; bang rong (min 120/cot) va code block cuon ngang TRONG khoi (chung `ScrollHandle` moi khoi, `Doc.tables`); code block pad 18/14, bo 8, nen `fill`, line 1.55; quote pad 13/6.5, vach 3, bo phai 6, nen 3%. `ui/kit/markdown.rs` (chat) khong dung toi.
3. Editor 14/19: `ui/kit/code_editor.rs` dung `parts::Editor::{TEXT,ROW}`. Cot so dong: `kit::gutter_width(total)` (44 toi 9999 dong, rong hon khi chu so 14px khong vua), dung o viewer (`code_line_sized`, `code_text_left_for` cho chon chu) va editor.
4. Header hep: o tim co `flex_shrink(1)`, min 140, cao 26 (vua dong 32 tru pad 3+3), nut cay / wrap `flex_none`. Padding tren viewer da la 6 (`code_panel py SM`), editor them `pt(6)` va chinh toa do chuot / IME.

## Test
- `bash ../../.jin/logs/wc.sh <log> test --locked -j 2 --test files_fix11c`: 9 pass (moi). Do khi bo sua: header hep do (flex_shrink 0 thi do, da thu); cac test chu trang thai / hang 28-20 / bang cuon / pad code / editor 19 dung selector hoac hanh vi chua ton tai truoc sua nen do.
- Chay lai xanh: files_orca7 7, files_view8 11, files_select14 7, files_select14_md 6, files_select14_tree 5, find_win6 18, kit_code_view_op11b 2, fix10b_forms 6, code_editor 6, kit_atoms 14; `--lib features::files` 46 pass (co unit test marks + kind). Khong co test chat rieng (tests chat khong ton tai theo `ls tests`), `markdown.rs` khong sua.
- Clippy: `clippy --locked -j 2 --all-targets -- -D warnings` exit 0 (ca crate, luc chay).

## Anh (`.jin/shots-fix11c/`, da xem)
`win-files-marks--neutral-{dark,light}` (moi), `win-files-markdown-wide--neutral-{dark,light}` (moi), `win-files-markdown`, `win-files-search`, `win-files-json`, `win-quickopen`, `shell-files`. Them 2 canh vao `tests/scene_support/{tools,files_view}.rs` + `apps/e2e-native/scenarios/shots/scenes.json`. Bang rong cuon trong khoi, chu M/A/D/U dung mau, quote/code dung kich thuoc.

## Con lech
- Tieu de bang chua IN HOA + tracking (Orca 600 uppercase): doi chu hoa se lech offset chon chu (layout dua tren text goc).
- Thanh cuoon editor 14 chua ve (viewer khong co thumb nao; chi them token `Editor::SCROLLBAR`, chua dung).
- Light theme: M (amber da toi) trong gan do voi D; can token mau rieng neu muon tach.
- `git status` chay lai moi lan tree sync (da bo ket qua cu, chua chong tai process).
- Bang cuon ngang bang wheel ngang / shift, chua co thumb.
- Quick open: khong doi (ngoai muc 1-4).

## Ngoai pham vi
Luc chay lib co loi compile tu `features/workspace/**` (FIX11A), da cho va chay lai.

## Index de xuat
- `win-files.md`: `features/files/marks.rs` (GitMarks, chu trang thai), `kind.rs` (icon loai file), search dung `gpui::list` (28/20), md bang/code cuon ngang (`Doc.tables`), `kit::gutter_width`.
- `win-find.md`: `FindSource::marks`.

## Commit
feat(win): Files git status marks, file type icons, 28/20 search rows, Orca markdown table/code/quote with in-block scroll, 14/19 editor, narrow header
