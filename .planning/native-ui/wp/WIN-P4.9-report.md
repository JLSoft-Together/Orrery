# WIN-P4.9 report: Inbox + toast + notification host (Win GPUI)

Trạng thái: PARTIAL

## Bảng mã spec (audit sau khi làm)

| Mã | Trạng thái | Ghi chú |
|---|---|---|
| INB-001 | Có một phần | Inbox là trang đầy đủ (không phải popover 400 px neo chip); phím Ctrl+Shift+I (đã có), palette. Chip + popover thiếu (chờ WorkspaceTabBar) |
| INB-002 | Có | `model::build` xếp theo nhóm, dismiss theo stamp, hide_snoozed. Chưa dùng `core-vm::derive::inbox` (model win riêng, có sẵn từ SKELETON) |
| INB-003 | Có | Thêm nút Snooze 15 phút (mới), Dismiss, Xem thay đổi, Review. Thiếu "N nữa" của ghi chú MCP |
| INB-004 | Có (mới) | `nav.rs` + `keys.rs`: J/K/Up/Down, Enter mở, E dismiss, S snooze, Esc (bỏ chọn rồi đóng; đóng toast trên cùng trước khi rời trang); chọn đi tiếp thẻ kế khi dismiss/snooze. Chưa có gợi ý phím hiện sau phím đầu |
| INB-005 | Có | OpenSession / ViewDiff đã có từ trước |
| INB-006 | Có một phần (mới) | Nút 1-9 đã có; ô nhập cho câu hỏi không có menu (max 500, `clean_answer_text`, gửi một lần). Chưa có lỗi changed / gone / busy từng loại (AnswerState chỉ Unavailable / Refused) |
| INB-007 | Thiếu | `PaneInput::insert` là paste không kèm Enter; submit cần sửa `term/pane_input.rs` (ngoài phạm vi). Ô nhập gọi `insert`, Dev input trả Unavailable |
| INB-008, INB-009 | Thiếu | menu_queue / menu_sig thuộc core-vm::menu_queue, chưa nối ở Win trong gói này |
| INB-010 | Có (mới) | `Command::NextAsked` (Ctrl+Alt+Q, gỡ khỏi NO_OP): mở Inbox, chọn thẻ Permission/Question kế tiếp, xoay vòng |
| TST-001 | Có | Core queue lo timer/hold; win cắt max 3 hiện (MAX_VISIBLE, mới), Esc đóng toast trên cùng (mới, chỉ ngoài Workspace để không cướp Esc của terminal) |
| TST-002 | Có một phần | icon+text+màu theo kind, nút đóng, action; thiếu meta/art/hint phím/aria-live |
| TST-003, TST-004 | Có (qua core) | Payload `ccm:toasts` từ core, act/dismiss/hold qua ToastPort |
| NTF-001..003, NTF-005..009 | Có sẵn | `notify_hub`, `os_hub`, test os_toast (badge, flash, mask, 120 ký tự, deep link) |
| NTF-011, NTF-012 | Thiếu | Ô gõ chữ trên toast Windows (userInput qua deep link) chưa làm; cần host OS ngoài phạm vi |

## Edge case

- 0 item: empty_state có sẵn; step() trả None, phím không làm gì (test).
- 500 item: test `five_hundred_cards_navigate_to_both_ends` (clamp hai đầu).
- Toast dồn dập: 6 toast -> chỉ 3 cuối hiện (test), Esc đóng cái mới nhất.
- App ẩn / thu nhỏ: `observe` chỉ bắn khi app không active (có sẵn); không đổi.
- Click toast mở đúng pane: link `agent-monitor://` có sẵn, test os_toast.
- Đã đọc / chưa đọc: dismiss theo stamp + prune state khi thẻ biến mất (draft, selected, editing).

## Đã đổi

- Mới: `features/inbox/nav.rs` (pure: phím, step, draft, send_text, first_waiting), `features/inbox/keys.rs` (key handler, snooze, text row), `tests/inbox_p49.rs` (5 gpui test).
- Sửa: `inbox/{model,view,mod}.rs`, `app/{toasts,root,root_ops,commands,keymap_cmd}.rs` (tối thiểu: focus inbox khi mở, Close, NextAsked, Esc toast), `tests/arch.rs` (nạp `i18n/p4/`, `p5/` vào kiểm key), `i18n/p4/{en,vi}.json` (inbox.snooze, inbox.reply, inbox.send).

## Test

- `cargo test --locked -j 8 --no-fail-fast`: lib 699 pass; inbox_p49 5/5 pass; nav unit 6 test. Fail không của gói: ui_round3::file_link_opens_files_viewer_at_line, window_frame::startup_options_restore_saved_bounds_only_when_asked, arch::features_use_kit_and_tokens_only (gpui::px ở features/launch/layouts_view.rs:211, gói Launch).
- `cargo clippy --locked -j 8 --all-targets -- -D warnings`: file của gói sạch (đã sửa 1 lỗi test nav.rs); còn 1 lỗi duy nhất ở `app/root_launch.rs:37` (collapsible if, gói Launch) chặn exit 0.

## Nhìn

CHƯA NHÌN: không chạy app debug / snapshot trong phiên này (tránh đụng app đang chạy, build chung target với gói khác).

## Hot file

`app/root.rs`, `app/root_ops.rs`, `app/commands.rs`, `app/keymap_cmd.rs`, `tests/arch.rs` (đều sửa vài dòng).

## Vòng 1 review

- MED1: ô trả lời dùng `kit::TextInput` (IME, Ctrl+V, caret) trong `field_box`, không icon; một entity mỗi thẻ text (`sync_fields`), `InputEvent::Changed` đổ vào `set_draft`. Bỏ `type_text`/`backspace` tự viết.
- MED2: click thẻ khác đặt `editing = None` và trả focus về view; click chính ô giữ editing.
- MED3: `snooze_at`/`dismiss_at` tính thẻ kế bằng `nav::next_selection(old, gone, visible_ids() sau refresh)`, bỏ thẻ đã biến mất (kể cả cùng session). Test pure.
- MED4: `send_text` chạy `input.insert` bằng `background_spawn`, giữ guard Sending (`begin_text`/`finish_text`), Sent thì xoá ô.
- MED5: Esc theo thứ tự: ô đang gõ, bỏ chọn, toast thông tin, rời Inbox. `close_top_toast` chỉ đóng toast không có action (`esc_closable`); toast chờ trả lời giữ nguyên. Root Esc chỉ chạy khi field chưa stop_propagation (Inbox luôn stop). Test gpui.
- LOW: draft cap 500 theo UTF-16 (`set_draft`); draft gắn question: id thẻ chứa question id nên đổi câu hỏi thì draft bị prune; hết snooze refresh bằng timer một lần tại `snoozed_until`; NextAsked cuộn tới thẻ (`ScrollHandle`), 0 thẻ chờ thì quay lại trang cũ và hiện toast note `inbox.noneAsked`.
- Môi trường: ổ F đầy (0 byte) làm build lỗi, đã xoá incremental cache của test crate trong `apps/win/target/debug/incremental` (~15 GB), chỉ là cache.
