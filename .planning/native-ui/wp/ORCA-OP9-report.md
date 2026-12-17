# ORCA-OP9 report

## Đã đổi
- `features/rail/head.rs`: bỏ hàng Cần bạn, Quỹ đạo ở đầu cây và Cài đặt ở chân (có ở app rail). Chân cây chỉ còn Help, thêm `min_h` = `BASE_LINE + NAV_PAD_Y*2` để chân vẫn 45px.
- `features/rail/view.rs`: bỏ `border_r_1` (vạch đôi với thẻ nội dung).
- `features/inbox/view.rs`: bỏ thẻ `panel` + đệm ngoài (đã nằm trong shell card), dùng `canvas_fill` như các trang khác; header `min_w_0` + `overflow_hidden`.
- 7 trang (inbox, orbit, usage, run, devices, disk, history): thêm `debug_selector` `page.<n>` và `page.<n>.head`.
- Test: `rail_orca4.rs` sửa 1 test (chỉ còn `rail-search`, bỏ ba id đã chuyển ra app rail; ngưỡng 32 / 8 / 45 giữ nguyên) và thêm 2 test; mới `tests/pages_op9.rs` (2 test).
- Số đo rail đổi đúng lý do bỏ 3 hàng: khoảng search tới nhãn nhóm từ 164 xuống khoảng 100. Không nới ngưỡng nào.

## Test thật
Đỏ trước cho rail (3 fail đúng chỗ). Sau sửa: `rail_orca4` 12/12, `rail_p47`, `rail_win15`, `rail_orca4_motion` xanh; 14 suite (arch, lib, inbox_p49/b, ui_round5-10, board_p45, compact_p46, perf_orbit, pages_op9) 1196 passed. `--test arch` xanh.

## Chưa kiểm / hạn chế
- `pages_op9` xanh ngay lần đầu (không có đỏ trước): trang đã nằm trong khung. Nó chỉ đo khung trang và head ở 375 (chế độ compact) và chiều cao head = `Size::PAGE_HEAD`. Phần tử bên trong head / body tràn ngang chưa đo được vì chưa có selector.
- Chip lọc máy ở header Inbox bị cắt khi hẹp (không cuộn); chưa có cách khác trong vùng file.
- Ảnh: CHƯA CHỤP (`scene_shots.rs` thuộc OP10).
- Orbit ở 375 chỉ kiểm trong compact; bố cục thường có `DETAIL_W` cố định.

## Cần thêm (ngoài vùng)
- `ui/tokens`: `Size::TREEMAP_H * 2.0` (`disk/map.rs`) và `Size::MENU_W * 1.6` (`orbit/edit.rs`) cần token riêng. Hết các số đo thô khác trong 9 thư mục.
- Devtools và Resources là sheet / tool, không phải trang: chỉ rà số đo, không đổi.
- `RailEvent::OpenInbox/OpenOrbit/OpenSettings` và `RailNav` giờ không còn nơi phát từ cây; để lại, dọn ở lượt sau.

## Commit message
refactor(win): drop app-rail duplicates and divider from the tree, flatten Inbox into the page frame, add page bounds tests
