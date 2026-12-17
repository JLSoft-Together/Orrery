# ORCA-OP9 - trang riêng Orrery dùng kit và số đo Orca

Mục tiêu: Quỹ đạo, Inbox, Usage, Disk, Devices, Devtools, Run, Resources, History dùng đúng kit / token Orca; không còn số đo riêng ngoài `ui/tokens.rs` / kit; không tràn ngang ở 375; trạng thái = icon + chữ + màu. Dọn cây trái: bỏ Cần bạn / Quỹ đạo / Cài đặt ở `rail/head.rs`, bỏ `border_r_1` ở `rail/view.rs`.
Vùng file: `apps/win/src/features/{orbit,inbox,usage,disk,devices,devtools,run,resources,history}/**`, `features/rail/{head,view}.rs`, test tương ứng và test mới. Cấm: workspace, agent, changes, gitlog, ui/kit, ui/{theme,tokens,fonts}, term, vm, boot, host, app, window.

## Nhật ký
- Đọc SPEC-12 OP9, report OP2/OP3, code rail + 9 trang. Quét số đo riêng: không còn px / màu thô, chỉ `Size::TREEMAP_H * 2.0`, `Size::MENU_W * 1.6`.
- Test rail đỏ trước: sửa `the_nav_rows...` (chỉ còn search + help), thêm `the_tree_leaves_inbox_orbit_and_settings_to_the_app_rail`, `the_tree_filter_sits_right_under_the_search_row`.
- Thêm debug_selector page.<n> / page.<n>.head cho 7 trang; Inbox bỏ thẻ panel + đệm ngoài (đã nằm trong thẻ shell), dùng canvas_fill như các trang khác; head Inbox min_w_0 + overflow_hidden.
- Viết tests/pages_op9.rs (375 + chiều cao head + nằm trong shell-card).
- Test rail đỏ đúng 3 chỗ (rail-inbox còn trong cây; khoảng cách search-group 164; rail-help cao 28 do tôi tự thêm vào danh sách 32, bỏ khỏi danh sách). Sửa head.rs (bỏ Inbox, Orbit ở đầu cây, bỏ Cài đặt ở chân), view.rs bỏ border_r_1.
- rail_orca4 12/12, rail_p47, rail_win15, rail_orca4_motion xanh; help có min_h 32 để chân cây vẫn 45. pages_op9 2/2 xanh ngay (không đỏ trước: trang đã nằm trong khung).
- 14 suite (arch, lib, inbox_p49/b, ui_round5-10, board_p45, compact_p46, perf_orbit, pages_op9): 1196 passed.
