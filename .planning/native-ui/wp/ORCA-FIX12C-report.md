# ORCA-FIX12C report: DONE (6/7 mục xong, mục 2 và 3 không cần đổi code, tracking mục 4 không làm được)

## Đã đổi
1. Toast xếp chồng gập như sonner (Orca `ui/sonner.tsx:51-63`: position bottom-right, width 26rem, offset; sonner 2.0.8 mặc định visibleToasts 3, gap 14, scale 1 - 0.05 x thứ tự, expand khi rê chuột).
   - `src/app/toasts.rs`: toast mới nhất (dưới cùng) là front, các toast cũ là ghost: absolute, nâng 14 px x thứ tự (`peek_lift`), co 5% x thứ tự (`peek_scale`) quanh tâm đáy, nội dung opacity 0, không `on_hover` hold. Rê chuột vào stack thì mở xoè ra (mọi card đủ chiều cao, gap 14), rời thì gập lại. Trạng thái xoè là global `StackExpanded` (không thêm field vào `Root`), reset khi còn dưới 2 toast. `toast_layer` bọc card trong `div#app-toasts` (relative, occlude); card bỏ `occlude` riêng.
   - Token: `Toast::{PEEK, PEEK_SCALE}` ở `ui/tokens/parts.rs`.
2. Esc ở trang Phím tắt: không đổi code. Trang Phím tắt trong Cài đặt là danh sách chỉ đọc, không có chế độ ghi phím (`KeyCapture` kit không được trang nào dùng); Esc đã thoát Cài đặt bằng 1 lần. Orca (`settings/navigation/use-settings-keyboard-navigation.ts:73-95`) thì NGƯỢC lại: Esc ở trang shortcuts phải bấm 2 lần (toast "Press ESC again to exit settings"); Esc trong recorder (`shortcuts/ShortcutRecorderButton.tsx:106-111`) huỷ ghi bằng 1 lần, kit `KeyCapture` đã đúng. Chốt 1 lần theo brief, có test khoá. Brief ghi "hiện cần 2" không khớp code: nếu chủ nhân muốn y Orca (2 lần) thì báo con.
3. Vị trí dialog: không đổi code. Orca `ui/dialog.tsx:201` căn giữa (top 50%, translate -50%); `ui/command.tsx:114` (palette) `top-[20%]`; `worktree-jump/worktree-jump-palette-surface.tsx:89` và `browser-pane/history/BrowserHistoryDialog.tsx:170` dùng `top-[min(10%,4rem)]`. App đã đúng 2 loại đầu (`app/root_view.rs:61`). Lệch còn lại: palette Jump (Orca 900 px, min(10%, 64 px)) đang ở 20%, cần sửa `app/root_view.rs` + `features/palette` (ngoài phạm vi).
4. Markdown tiêu đề bảng IN HOA: `features/files/md_inline.rs` `shown_upper` (đổi từng ký tự, giữ nguyên nếu chữ hoa khác độ dài byte / khác số ký tự, nên offset byte của layout = offset text gốc) + `inline_cased`; `md_view.rs` truyền `row.first`. Text chọn / copy (`MdDoc.items`, `selection_text`) vẫn là bản gốc. Orca `assets/markdown-preview.css:735-740`: th weight 600, 0.85em, uppercase, letter-spacing 0.03em. Weight 600 + 0.85em đã có từ trước. Tracking 0.03em KHÔNG làm được: gpui-pre 0.3.16 không có `letter_spacing`.
5. Thanh cuộn editor 14: file mới `ui/kit/editor_scrollbar.rs` (toán thuần `thumb` / `offset_after_drag` / `offset_after_page` + `CodeEditor::scrollbar` / `drag_scrollbar`), nối vào `code_editor.rs` (field `sb_drag`, `scroll` / `area` thành `pub(super)`, render `.children(bar)`, kéo thumb ở `on_move`, nhả ở 2 `on_mouse_up*`). Chỉ vẽ khi nội dung cao hơn khung; thumb min 20 px (`Editor::SB_MIN`); bấm track thì cuộn 1 trang; màu thumb theo Monaco (xám 121 / 100 alpha 0.4, hover 0.7; Orca `assets/main.css:1651-1674` `.scrollbar-editor`). Chỉ thanh dọc; viewer chỉ đọc (`code_view`) chưa có thumb (ngoài mục).
6. Màu git M / D: token `FileMark::{MODIFIED,DELETED}_{LIGHT,DARK}` + `FileMark::modified/deleted(dark)` (`ui/tokens/parts_doc.rs`), lấy đúng hex Orca `assets/main.css:719-723` (sáng: M #895503, D #ad0707) và `:759-763` (tối: M #e2c08d, D #c74e39); `features/files/marks.rs::mark_color` dùng, vẫn qua `readable` min 3.0.
7. `git status` của Files không chạy chồng: `MarksGate` (`features/files/marks.rs`, `request` / `finish`), `explore.rs::load_marks` + `spawn_marks`: đang chạy thì gộp yêu cầu, xong chạy lại đúng 1 lần; kết quả của root cũ bị bỏ. Thêm `marks_running()`.
- Sửa kèm (cùng trang Phím tắt, trong `features/settings/**`): hàng phím tắt bị co theo nội dung và lệch cao do `uniform_list` đo hàng đầu có tiêu đề nhóm. Nay tiêu đề nhóm là 1 hàng riêng (`Flat::Head` / `Flat::Item`), mọi hàng cao 44, `w_full`. `pages.rs`, thêm selector `set-key-N`.

## Test số thật
- `tests/fix12c.rs` mới: 8 test đạt (toast gập + xoè + gập lại, 1 toast không gập + reset khi rỗng, Esc 1 lần ở trang Phím tắt, màu M/D khác hue ≥ 20 độ và tương phản ≥ 3 ở 2 theme, git status gộp: 6 yêu cầu thành đúng 3 lần gọi `marks` (1 đầu + 1 chạy + 1 chạy lại), scrollbar 14 rộng / tỉ lệ / kéo 100 px thì cuộn theo, file ngắn không có thanh, hàng phím tắt cùng cao 44 cùng rộng). Bỏ dòng sửa thì đỏ: gộp status (sẽ là 7 lần), toast gập (width 416 ≠ 395), scrollbar (`ce-sb` không có), hàng phím tắt (rộng theo nội dung, cao lệch).
- Unit mới: `editor_scrollbar` 4, `md_inline::shown_upper_keeps_every_byte_offset`, `md_rows::the_table_header_keeps_its_own_case_for_select_and_copy`.
- Chạy lại xanh: `--lib features::files` 48, `--lib ui::kit` 184, `--lib features::settings` 24; 19 suite (`window_orca_frame`, `ui_toasts`, `inbox_p49`, `settings_page_op11`, `settings_orca8`, `settings_frame`, `settings_access9`, `files_fix11c`, `files_orca7`, `files_view8`, `files_select14`, `files_select14_md`, `orca_parity`, `orca_parity_parts`, `fix_1217`, `kit_orca_layers`, `kit_overlays`, `motion_wiring`, `fix12c`) 136 đạt; 11 suite (`code_editor`, `kit_atoms`, `files_view8_*`, `files_select14_tree`, `find_win6`, `kit_code_view_op11b`, `fix10b_forms`, `ui_round6`) đạt.
- `tests/window_orca_frame.rs::toasts_are_416_wide...`: sửa 2 dòng (rê chuột vào toast trước khi đo, vì mặc định toast gập; hành vi do brief yêu cầu).
- `tests/arch.rs`: `every_ui_key_in_source_exists_in_both_locales` đỏ do `changes.compact` thiếu khoá (`features/changes/render.rs`, FIX12A), không phải của gói này; `features_use_kit_and_tokens_only` đã xanh sau khi đưa `rgb(` vào token.
- Clippy `--locked -j 2 --all-targets -- -D warnings`: exit 0 (cả crate, lúc chạy).

## Ảnh (`.jin/shots-fix12c/`, đã xem)
`win-toast-stack`, `win-editor-scroll`, `win-settings-shortcuts`, `win-files-markdown`, `win-files-marks`, cả `--neutral-dark` và `--neutral-light`, locale vi. Đã xem: toast stack dark (2 viền ghost nhô trên card front), editor dark (thumb xám 14 bên phải), markdown light (KIND / LIMIT in hoa), marks light (M nâu, D đỏ, A / U xanh, tách rõ), shortcuts light (hàng đều). Chưa xem kỹ: các ảnh dark còn lại của marks / markdown / shortcuts, ảnh toast light, editor light.
Cảnh mới: `win-toast-stack`, `win-settings-shortcuts`, `win-editor-scroll` (`tests/scene_support/fix12c.rs`, `mod.rs`, `scenes.json`).

## Còn lại / lệch
- Mục 2: xem trên, cần chủ nhân chốt 1 hay 2 lần ở trang Phím tắt (Orca là 2).
- Mục 3: palette Jump 10% / 4rem cần sửa `app/root_view.rs` + palette (ngoài phạm vi).
- Mục 4: không có letter-spacing 0.03em (gpui không hỗ trợ).
- Toast: vùng nhô của ghost nằm ngoài hit box của stack nên rê vào phần nhô chưa xoè (sonner xoè); ghost không chặn chuột. Toast có nút hành động mà bị ghost thì phải xoè mới bấm được (Esc không đóng toast có hành động như cũ).
- Scrollbar editor: chỉ dọc, không có "cuộn quá dòng cuối" của Monaco, chưa có thanh cuộn ngang; viewer chỉ đọc chưa có thumb.
- Chưa bấm tay bằng chuột thật; kéo thumb mới test bằng sự kiện giả lập.

## Đề xuất `.code_index`
- `win-shell.md`: "Toast: `app/toasts.rs` card(i, before) + `stack_expanded` (global), gập khi ≥ 2 toast, xoè khi rê vào `#app-toasts`; token `Toast::PEEK`."
- `win-files.md`: "`marks.rs::MarksGate` gộp git status; `md_inline::shown_upper` + `inline_cased` cho tiêu đề bảng; màu M/D qua `FileMark::modified/deleted`."
- `win-kit.md`: "`ui/kit/editor_scrollbar.rs` thanh cuộn dọc editor 14 (thumb / kéo / bấm trang)."
- `win-settings.md`: "Trang Phím tắt dùng `Flat::{Head,Item}` để `uniform_list` đều 44."
- `_meta.md`: "FIX12C 18/12: toast gập, scrollbar editor, MarksGate, tiêu đề bảng in hoa, màu M/D theo Orca."

## Commit message đề xuất
feat(win): stacked toasts that fan out on hover, editor scrollbar, coalesced Files git status, uppercase markdown table headers, Orca M/D colors, even shortcut rows

## File đã sửa
- `apps/win/src/app/toasts.rs`
- `apps/win/src/ui/kit/editor_scrollbar.rs` (mới), `ui/kit/code_editor.rs`, `ui/kit/mod.rs`
- `apps/win/src/ui/tokens/parts.rs`, `ui/tokens/parts_doc.rs`
- `apps/win/src/features/files/{marks,explore,md_inline,md_view,md_rows}.rs`
- `apps/win/src/features/settings/pages.rs`
- `apps/win/tests/fix12c.rs` (mới), `tests/window_orca_frame.rs`, `tests/scene_support/{fix12c.rs (mới),mod.rs}`
- `apps/e2e-native/scenarios/shots/scenes.json`
- `.jin/shots-fix12c/*` (ảnh), `.planning/native-ui/wp/ORCA-FIX12C-report.md`
