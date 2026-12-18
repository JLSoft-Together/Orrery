# ORCA-OP11B report

## Xong
1. `dialog_sized` / `DialogSize::apply`: `max_w` 96% thành 100% (96% tính theo wrapper co nội dung nên ra 403 thay 420). Test mới `kit_dialog_op11b` đỏ (403 != 420) rồi xanh cho Sm/Md/Lg/Xl. `max_h` 92% giữ nguyên (cần viewport, kit không có).
2. `kit::setting_row`: nhãn 14 medium, mô tả 12, gap 4 (token `parts::SettingRow`). Select KHÔNG đổi 28: Orca settings dùng size sm = h-8 = 32. Test `kit_setting_row_op11b` chỉ kiểm token + chiều cao, không đo được cỡ chữ.
3. Code viewer: token `parts::CodeView` ROW 19 / TEXT 14, dùng ở `code_line_ext`, `CodeScroll::viewer()` (files view), `files/select.rs`. Diff giữ `Size::CODE_ROW` 18 (Orca diff và editor cùng typography Monaco nên về lý thuyết cũng 14/19, chưa đổi). `code_editor.rs` chưa đổi. `tests/files_select14_kit/mod.rs` đổi CODE_ROW sang CodeView::ROW vì số Orca. Test `kit_code_view_op11b`.
4. `vm/prefs.rs` + `vm/cache.rs`: `folder_for` / `dir_for(base, Identity)`: Dev `orrery-win-dev`, Real `orrery-win`; unit test mỗi file. Biến env ORRERY_WIN_*_DIR vẫn thắng.
5. `TERM_SIZE` 12.5 thành 14 (test `term_size_op11b` đỏ rồi xanh).
6. Dọn: bỏ `Size::TAB_MAX, TAB_STRIP, PALETTE_ROW, SETTINGS_W, SETTINGS_H`; `e2e/bridge.rs` dùng `single::version()`; `kit` export `TabLook`, `divider_between`.
7. Token `Size::TREEMAP_FULL_H` (440) và `ORBIT_EDIT_W` (352) thay `* 2.0` / `* 1.6`.

## Bỏ
- `RailEvent::OpenInbox/OpenOrbit/OpenSettings`: `app/root.rs:101-107` (vùng cấm, OP11A) còn match; xoá sau khi root.rs bỏ 3 nhánh.
- `Size::PANE_HEAD`, `PALETTE_W`, `PALETTE_LIST`, `RAIL`: còn dùng (changes, gitlog, agent picker, restore / layouts, surface).

## Test
clippy `--all-targets -D warnings` sạch; `--lib` 1111 đạt; 21 bộ test (arch, kit_*, settings_*, files_*, launch_*, fix_1217, ui_round5, firstrun19, diff_*, 3 bộ mới) 154 đạt, 0 đỏ. Test 2 / 3 / 4 / 7 không có lượt đỏ riêng (hàm / token mới cùng lúc với test).

## CHƯA KIỂM
Không chụp ảnh; mắt nhìn dialog Xl, settings row, viewer 14px (độ rộng cột gutter 44 với chữ 14); hộp rộng/hẹp cửa sổ thật; thư mục `orrery-win-dev` thật.

## Commit message
feat(win): fix dialog nominal width, Orca setting row text, 14px/19px code viewer, 14px terminal fallback, split dev prefs/cache folder, tidy tokens
