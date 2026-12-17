# ORCA-OP11B nhật ký
Mục tiêu: 7 việc nhỏ kit / token / vm (dialog_sized, setting_row, token code viewer, thư mục prefs/cache theo Identity, TERM_SIZE 14, dọn token + RailEvent, token OP9).
Vùng file: apps/win/src/ui/**, vm/{prefs,cache}.rs, features/rail/{mod,view,keys}.rs (RailEvent), features/disk/map.rs, features/orbit/edit.rs, e2e/bridge.rs, test mới. Cấm: app/**, window/**, boot/**, host/**, term/**, features/settings/**, features/palette/**.
- 4 prefs/cache: folder_for/dir_for(Identity) + test (viết cùng lúc với hàm, không có lượt đỏ biên dịch riêng).
- 1 dialog_sized: test kit_dialog_op11b đỏ 403 != 420 (max_w 96% theo wrapper co nội dung), đổi max_w thành 100% -> xanh.
- 2 setting_row: label 14 medium / hint 12 / gap 4 (SettingRow token); select giữ nguyên: Orca settings select là size sm = h-8 = 32, không phải 28, đổi sẽ lệch toàn kit. Test kit_setting_row_op11b chỉ kiểm token + chiều cao (cỡ chữ không đo được trong gpui test).
- 3 code viewer: tokens parts::CodeView ROW 19 / TEXT 14; code_line_ext + CodeScroll::viewer() (files view); diff giữ CODE_ROW 18 (OP6 tests). Orca diff và editor dùng chung typography Monaco nên về sau cũng 14/19, chưa đổi vì ngoài yêu cầu. tests/files_select14_kit/mod.rs đổi CODE_ROW -> CodeView::ROW vì số Orca. features/files/{view,select}.rs đổi 1 dòng mỗi file.
- 5 TERM_SIZE 12.5 -> 14: test term_size_op11b đỏ (12.5 != 14) rồi sửa.
- 6 dọn: bỏ Size::TAB_MAX/TAB_STRIP/PALETTE_ROW/SETTINGS_W/SETTINGS_H (rg sạch); giữ PANE_HEAD/PALETTE_W/PALETTE_LIST/RAIL (còn dùng); RailEvent::Open* GIỮ vì app/root.rs (cấm) còn match; e2e/bridge dùng version(); kit export TabLook, divider_between.
- 7 token TREEMAP_FULL_H (440) + ORBIT_EDIT_W (352), test tokens trong term_size_op11b.
