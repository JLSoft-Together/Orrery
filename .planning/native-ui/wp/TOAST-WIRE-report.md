# TOAST-WIRE report

Ngày 2026-12-16. Đóng treo 1 đến 3 của `NATIVE-TOASTS-report.md`.

## Làm gì

- Façade: `toast_dismiss`, `toast_hold`, `toast_act`, `notice_action(core, id) -> bool` (id phải là link `agent-monitor://` hợp lệ, đi qua `links::handle` nên menu toast vào `menu_toast::activate`). Win `app/toasts_core.rs` và ffi-swift `handle.rs` (3 hàm toast + `notice_action` mới) gọi qua façade, không còn đụng `services`.
- Sink mặc định `ToastHub::on_action` (`services/actions.rs`, đăng ký ở `Services::start`): toast Break `break-off` ghi `ccm.breakReminder = "0"`, `break-done` không đổi gì (UI tự đóng). Toast `ci` (Open) và `bug-report` (mở Settings about) xử lý ngay trong `ToastHub::act`. Action id lạ hoặc không có trên toast bị bỏ.
- Nút thông báo OS: win `Notification.actions` (tối đa `ACTIONS_MAX` = 5, chỉ nhận link hợp lệ của `host_core::links::parse`) -> `toast_xml` vẽ `<action activationType="protocol">` thay nút Open mặc định; bấm = Windows mở handler `agent-monitor://` (đã có) -> instance đầu `links::handle`. Mac: gọi `CoreHandle.notice_action(id)` từ Swift (chưa làm phía Swift).
- layer-rules: bỏ `core_vm::` khỏi `bug_report/nudge.rs` (toast dựng ở `services/toast.rs::bug_report_input`) và `facade.rs` (`ToastHub::dismiss_close`); thêm 5 tên vào `FACADE` (`support/rules.rs`: `toast_dismiss/hold/act`, `notice_action`, `inbox_send_text`) vì shell phải đi qua façade, không nới rule `core_vm::`.

## Kiểm

- `cargo test --locked -j 2 -p host-core -p layer-rules --no-fail-fast`: host-core lib 1066 pass (+3 `services::actions`), layer-rules 11 + 3 xanh. clippy host-core + ffi-swift `-D warnings` sạch. ffi-swift xanh (bridge.rs thêm 2 assert `notice_action`). `apps/shell` test xanh. `apps/win` `cargo test -j 2`: lib 424 pass + mọi bộ khác xanh (thêm `host_actions_replace_the_default_open_button_and_are_escaped`). `index-check` ok 89 file.

## Treo

- Mac: Swift chưa gọi `notice_action` khi bấm nút `CoreNotice` (cần Swift + sinh lại xcframework).
- Win: chưa kiểm bấm nút thật trên máy Windows (protocol `agent-monitor://` cần đã đăng ký bởi bản cài).
- Không có Esc đóng toast (treo 4) và test `AppModel` mac (treo 5) giữ nguyên.
- Chưa commit.
