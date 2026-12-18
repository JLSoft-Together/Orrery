# ORCA-FIX13B report: palette Jump, toast, editor

Trạng thái: DONE (3/3 mục), ảnh xem ở mục Ảnh.

## Đã đổi

1. Palette Jump rộng 900 (max 96% cửa sổ), top = min(10% cao, 64 px); palette lệnh / dự án giữ 660 và 20%.
   - `src/features/palette/layout.rs` (mới): `frame_width`, `top_offset` + 2 unit test.
   - `src/ui/tokens/parts.rs`: `Palette::{JUMP_W, JUMP_MAX_VW, JUMP_TOP, JUMP_TOP_MAX}` (chỉ thêm).
   - `PaletteView.wide` + `with_wide` (`view.rs`), `render.rs` dùng `frame_width`, `root_ops.rs` truyền `kind == Jump`, `root_view.rs` dùng `top_offset` (bỏ const `PALETTE_TOP`).
2. Toast: rê vào phần ghost nhô ra thì xoè. Ghost có `on_hover` riêng gọi `set_expanded`, vẫn không `occlude`, không hold timer. Ghost dùng element id riêng (`toast-ghost`) để state hover của card thật không bị lẫn (không sinh `hold:false` thừa khi xoè). `src/app/toasts.rs`.
3. Editor: thanh cuộn ngang khi dòng dài; thumb dọc cho viewer chỉ đọc.
   - `ui/kit/editor_scrollbar.rs` viết lại thành bộ dùng chung: `ScrollSrc` (Uniform / List), `SbState`, `bars()`, drag bằng listener cửa sổ (không cần state view), bấm track thì cuộn 1 trang, tự refresh khi bar hiện / ẩn sau layout.
   - `code_editor.rs`: bỏ `sb_drag` / `drag_scrollbar`, dùng `bars`; thêm `scroll_offset()`.
   - `code_view.rs`: `CodeScroll` có `sb`, `src(wrap)`; `code_view()` bọc list trong `div.relative` + bars (cả không wrap lẫn wrap, ngang chỉ khi không wrap).
   - Cảnh mới: `win-editor-hscroll`, `win-palette-jump` (`tests/scene_support/fix12c.rs`, `apps/e2e-native/scenarios/shots/scenes.json` chỉ thêm).

## Nguồn Orca

- `worktree-jump/worktree-jump-palette-surface.tsx:89` (w-[900px] max-w-[96vw] top-[min(10%,4rem)]).
- `ui/sonner.tsx:51-63` (sonner xoè khi rê vào toast, kể cả phần peek).
- Scrollbar editor / viewer: Monaco (dọc + ngang, cùng kiểu thumb xám FIX12C).

## Test (số thật)

- `tests/fix13b.rs` mới: 7 đạt (Jump 900 / top 64 / 50 / hẹp 672 / Commands vẫn 660 @160; ghost xoè khi rê phần nhô + thu lại + ghost không hold; editor thanh ngang + kéo 80 px thì x cuộn + thumb theo; file ngắn không có thanh ngang; viewer thumb dọc kéo 100 px; viewer wrap có thumb, không có thanh ngang; viewer dòng dài có thumb ngang).
- `--lib features::palette` 7 đạt.
- Hồi quy: `fix12c`, `window_orca_frame`, `ui_toasts`, `inbox_p49`, `orca_parity` cùng `fix13b` 38 đạt (6 suite); `code_editor`, `kit_code_view_op11b`, `files_fix11c`, `files_orca7`, `files_view8`, `files_select14`, `diff_orca`, `diff_inline`, `diff_split`, `palette_orca8`, `palette_win`, `ui_round10`, `fix10b_forms`, `settings_page_op11`, `kit_overlays` 104 đạt (15 suite).
- Bỏ dòng sửa thì đỏ: bỏ `with_wide` (width 660 ≠ 900), bỏ `on_hover` của ghost (không xoè), bỏ `bars` trong `code_view` (không có `ce-sb-thumb`).
- `clippy --all-targets -- -D warnings`: exit 0. (Một lỗi `too many arguments` của `track_el` đã sửa bằng struct `Bar`.)

## Ảnh

`.jin/shots-fix13b/` (orrery-dark, vi, 1280): `win-palette-jump`, `win-editor-hscroll`, `win-toast-stack`.

## Còn lại

- Viewer ở Changes / Git log (cũng qua `code_view`) giờ có thumb; không đo hàng diff song song với agent FIX13A.
- Thumb viewer chế độ wrap theo `ListState` (chiều cao ước lượng của gpui), thumb có thể nhảy nhẹ khi hàng đo xong.
- Toast: hit box ghost = vùng ghost, chưa có vùng đệm quanh ghost.

## Đề xuất `.code_index`

- `win-kit.md`: "`editor_scrollbar.rs`: `ScrollSrc` + `SbState` + `bars()` dùng chung CodeEditor và `code_view` (dọc + ngang)."
- `win-shell.md`: "Palette Jump: `features/palette/layout.rs` (900, top min(10%, 64)); toast ghost có on_hover xoè."
- `_meta.md`: "FIX13B 18/12: palette Jump 900, toast hover phần nhô, scrollbar ngang editor + thumb viewer."

## Commit message đề xuất

feat(win): wide Jump palette, toast fan-out on peek hover, horizontal editor scrollbar and read-only viewer thumb

## File

- `apps/win/src/app/{root_view,root_ops,toasts}.rs`
- `apps/win/src/features/palette/{layout,mod,view,render}.rs`
- `apps/win/src/ui/tokens/parts.rs`
- `apps/win/src/ui/kit/{editor_scrollbar,code_editor,code_view}.rs`
- `apps/win/tests/fix13b.rs`, `apps/win/tests/scene_support/fix12c.rs`
- `apps/e2e-native/scenarios/shots/scenes.json`
