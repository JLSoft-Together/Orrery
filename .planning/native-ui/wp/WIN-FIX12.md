# WIN-FIX12: gom lỗi nhỏ có sẵn của app Windows

1. `features/agent/turn.rs:170` gửi `ccm:git-push` thiếu `ref`, nên Push ở màn turn luôn bị từ chối. Mở đúng dialog Push có xem trước của Git Log (WIN-REFS13), không push thẳng. Gộp PSH-001: mở dialog đó từ Changes và màn PR.
2. Hộp xác nhận quá 300 giây (`host/bridge.rs` `DIALOG_WAIT`): core đã coi là huỷ mà hộp còn trên màn, bấm không tác dụng. Phải tự đóng và báo.
3. `core-vm/src/focus.rs` `trap_tab`: Dialog từ 3 điểm dừng thì Tab đứng im ở giữa. Sửa ở kit, bỏ cách vá riêng `cycle_tab` trong gitlog.
4. Màu chọn chữ ở theme tối gần màu nền dòng xoá (Inline + Split): đổi qua token theo COLOR-SYSTEM, đủ tương phản trên nền thêm / xoá / thường, chụp ảnh tối + sáng.
5. `desk:gh-ci-push` theo dõi CI theo tên ref, có thể nhầm commit chen vào: gửi hash đã push (core-desk, chỉ thêm trường tuỳ chọn).
- Model: sonnet. Mỗi mục test đỏ trước, có test bấm chuột / phím thật. Report: `WIN-FIX12-report.md`.

## Nhật ký
- 1218 mục 1: test đỏ `commit_and_push_on_the_turn_sheet_opens_the_git_log_push_dialog` (turn gửi git-push thẳng), sửa: turn mở Git Log + dialog Push chung (`wanted.rs`, `Root::open_log_push`), thêm nút Push ở panel Changes sạch; xanh.
- 1218 mục 2: test đỏ `a_confirm_dialog_older_than_the_core_deadline_closes_and_says_so` (core không nhận None), sửa: `app/dialog_wait.rs::within` + `host_pump::relay` huỷ hộp sau DIALOG_WAIT và báo toast; xanh.
- 1218 mục 3: test đỏ `dialog_tab_walks_every_stop_when_the_stops_are_not_tab_stops`, sửa: `core-vm focus::trap_step` + `OverlayModel::tab_step` + `tab_trap`, bỏ `tabbed` của gitlog; xanh.
- 1218 mục 4: test đỏ `selected_text_stays_legible_and_visible_on_plain_added_and_removed_rows` (orrery-light backdrop 1 = 1.26 < 1.3), sửa `select_color` dùng token selection chỉnh độ sáng đủ tương phản.
- 1218 mục 5: test đỏ `rejections_and_the_ci_hook_keep_their_shape` (thiếu `sha`), sửa: hook gửi `sha` đã push, `pushed_sha` ưu tiên sha; xanh 40 + 15 test.
