# ORCA-FIX10B: report

Trạng thái: DONE 6 mục (#5, #8, #9, #11, #13, #14 của OP10). Ghi chú: một số chỗ này nhiều ô nhập trong dialog đã bọc `field_box` (khung) từ trước, chỉ ô tên stash là trần.

## Đã đổi (`apps/win/`)
| Mục | File:dòng | Nội dung |
|---|---|---|
| #8 ô nhập | `src/features/changes/view.rs:88` | ô tên stash `.framed(FieldSize::Lg)` (viền, bo, cao 36) |
| #9 palette | `src/features/palette/render.rs` `tabs_el`, `list_el` | chip riêng theo `parts::Palette` (h24, chữ 11, bo 6, đệm 6), chip đang chọn nền `menu_hover`; trống căn giữa py24, chữ 14 |
| #11 diff 19 | `src/ui/kit/diff_line.rs`, `diffview.rs` (`text_left`, `row_height`), `split_diff.rs`, `split_select.rs`, `src/features/changes/render_diff.rs`, `text_sel.rs` | `Size::CODE_ROW` (18) thành `CodeView::ROW` (19) cho mọi dòng diff, chọn chữ, nút hunk, cuộn mép; `Size::CODE_ROW` còn cho editor / log chạy (ngoài phạm vi) |
| #13 Files trống | `src/features/files/states.rs` | `blocked_panel`, `not_ready_panel`, `denied_panel` dùng `kit::empty_state` (vòng 48) + nút cũ |
| #14 chip TODO | `src/features/files/explore_render.rs` `todo_panel`, `explore.rs` (`todo_more`) | 1 hàng: "Tất cả" + 1 thẻ (đang chọn hoặc TODO) + nút `...` mở menu các thẻ còn lại; nút quét lại chuyển xuống dòng trạng thái; selector `files-todo-chips`, `files-todo-more`, `files-side-col` |
| #5 Quỹ đạo | `src/features/orbit/render.rs` `toolbar` | Board: cột 3 hàng (ô tìm + provider + chế độ xem / chip trạng thái / nhóm theo + mật độ), mỗi hàng `flex_wrap`; List giữ bố cục cũ; selector `orbit-toolbar`, `orbit-chips` |
| i18n | `i18n/en.json`, `vi.json` | thêm `files.todo.more` |

Test đã sửa kỳ vọng 18 thành 19: `tests/diff_orca.rs` (đổi tên `diff_lines_are_19_tall...`), `tests/kit_code_view_op11b.rs`, unit `diffview::text_left_counts_gutters_lead_and_sign` (116 thành 117). `tests/orca_parity_parts.rs`: dòng `diff.line` nay đo dòng diff thật (không đo token); bỏ dòng `diff.line` khỏi `DEVIATIONS` (`tests/orca_parity_support/mod.rs`). `tests/diff_splitsel.rs`, `diff_splitsel_kit/mod.rs` dùng `CodeView::ROW`.

## Test mới
`tests/fix10b_forms.rs` (6 test, đo bounds thật, bỏ dòng sửa thì đỏ): stash input 36 (2 theme), chip palette cao 24 và nằm trong khung, trống palette căn giữa + py24, Files binary / too-large / denied có vòng 48, chip TODO 1 hàng ở cột hẹp không bị nút `...` cắt, Quỹ đạo Board chip 1 hàng ở 1280 và không tràn ở 600.

## Lệnh và kết quả (chạy trong `apps/win`)
| Lệnh | Kết quả |
|---|---|
| `bash ../../.jin/logs/wc.sh f10b14 test --locked -j 2 --test fix10b_forms` | exit 0, 6 đạt |
| `wc.sh f10b9 test --locked -j 2 --no-fail-fast --test diff_orca --test diff_inline --test diff_split --test diff_splitsel --test diff_select --test kit_code_view_op11b --test orca_parity --test orca_parity_parts --test palette_orca8 --test palette_win --test files_view8 --test files_orca7 --test files_select14 --test board_p45 --test i18n_keys --lib` | 1220 đạt, 1 đỏ (unit `text_left`, đã sửa kỳ vọng) |
| `wc.sh f10b15 ...` cùng bộ + `fix10b_forms` + `scene_shots`, sau mọi sửa | 18 bộ, 1227 đạt, 0 đỏ |
| `wc.sh f10b12 clippy --locked -j 2 --all-targets -- -D warnings` | exit 0, sạch |
| shots: `ORRERY_SCENES_ONLY` dùng tên đầy đủ `<cảnh>--<theme>--vi--1280`, `test --locked -j 2 --features qa-shot --test scene_shots -- --ignored record_scene_shots` | 14 ảnh, 0 lỗi |

## Ảnh
`.jin/shots-fix10b/`: win-diff-inline, win-diff-split, dialog-palette, win-changes-stash, win-files-binary, win-files-todo, orbit-board, 2 theme. Đã xem: dialog-palette (dark), orbit-board (dark), win-files-binary (dark), win-changes-stash (light), win-files-todo (light, sau khi chuyển nút quét lại; bản đầu cắt chữ "TODO 3"). Chưa xem kỹ: 2 ảnh diff, các ảnh còn lại của theme kia. Palette trống chưa có cảnh ảnh (chỉ test).

## Còn lại
- Không có cảnh ảnh cho palette trống và dialog chip menu `...` của TODO (chỉ test bounds).
- Log graph, code_editor, log chạy còn `Size::CODE_ROW` 18 (OP11B `code_editor.rs` chưa 14/19).
- Menu `...` của TODO là popover tự vẽ (`deferred`), đóng khi bấm ngoài, chưa có điều hướng bàn phím như `kit::Menu`.

## Đề xuất `.code_index`
- `win-files.md`: TODO tab 1 hàng (All + 1 thẻ + menu `...`), refresh nằm ở dòng trạng thái; trạng thái trống dùng `kit::empty_state` (vòng 48).
- `win-kit.md`: dòng diff dùng `CodeView::ROW` 19 (`diff_line`, `diffview`, `split_*`); chip palette tự vẽ theo `parts::Palette`.
- `_meta.md`: "FIX10B 18/12: ô stash framed, chip palette, diff 19, Files empty ring, chip TODO 1 hàng, toolbar Quỹ đạo Board 3 hàng; test `fix10b_forms`".

## Commit message đề xuất
fix(win): framed stash input, palette scope chips, 19px diff rows, ringed Files empty states, single-row TODO chips, wrapping Board toolbar in Orbit
