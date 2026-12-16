# WIN-FIX-1217 Sửa lỗi review cuối đợt win 17/12

- Nguồn: `WIN-1217-final-review.md` (12 mục: 1 HIGH, 6 MED, 5 LOW). Sửa hết HIGH + MED, LOW sửa được thì sửa.
- HIGH 1: nối 4 màn P5.10 (`root_launch.rs`: project switcher, layouts dialog, chọn agent, restore picker) vào app thật: Command / keymap (`wsProjects`, Ctrl+Alt+P mở switcher thay palette cũ), drop file mở chọn agent, khởi động sau lần tắt không sạch mở restore picker. Đối chiếu SPEC-08a dòng WP-08.P5.10 + mac.
- MED 2-5: session theo `SessionRef` (machine, id) ở `InboxEvent::OpenSession / ViewDiff`, rail pin (row mang machine, `toggle_pin_of`), `root_modes.rs:183 open_project` peer, board card / detail tra state theo (machine, id). Peer chưa mở được thì báo `remoteUnavailable` giống Orbit.
- MED 6: `close_overlay` trả focus về view của page đang mở (Inbox, Orbit, Workspace...).
- MED 7: toast `note_toast` có timeout (một timer `Task` lưu trên Root, mỗi toast mới thay timer cũ).
- LOW: 8 subscription dialog giữ trong slot của `Overlay::Dialog`; 9 element id có machine (`skey`); 10 rail filter / board_menu / inbox keys: `Option<Task>` một timer; 11 migrate pin key peer một lần khi load; 12 Esc trong Inbox ưu tiên thoát Inbox.
- Mỗi mục có test tái hiện (đỏ trước, xanh sau) khi logic test được.
- Phạm vi: `apps/win/src/**`, `apps/win/tests/**` (test mới `fix_1217.rs`), i18n `apps/win/i18n/p4|p5`.
- Cấm: Cargo.toml/lock, `ui/i18n.rs`, wp-status.json, PROGRESS.md, apps/core (trừ khi bắt buộc, ghi report).
- Lệnh: `cd apps/win; cargo test --locked -j 8 --no-fail-fast` + `cargo clippy --locked -j 8 --all-targets -- -D warnings`. Ổ F > 20 GB.
- Report: `WIN-FIX-1217-report.md`.

## Nhật ký
- 1 HIGH: Command::Projects mở switcher, Command::Layouts + palette cmd, drop file -> choose_agent (hoặc paste vào terminal), `offer_restore` khi khởi động (ccm:run-state + Prefs.last_layout lưu mỗi lần workspace đổi). Test fix_1217.
- 2 MED: InboxEvent mang SessionRef, đi qua open_session_ref / view_diff_ref; peer trùng id local -> toast remoteUnavailable.
- 3 MED: rail `ref_of` (machine theo hàng), pin dùng toggle_pin_of / set_pins_of / move_pin_of / is_pinned_of.
- 4 MED: open_project peer chỉ mở khi id không trùng local, còn lại toast remoteUnavailable.
- 5 MED: VmModel::state_for(&SessionRef) cho board card_live + detail panel.
- 6 MED: close_overlay -> refocus_page (Inbox / Orbit / Workspace).
- 7 MED: note_toast timeout 6000ms bằng kit::Timer trên Root.
- 8 LOW: Overlay::Dialog giữ Vec<Subscription>, attach_dialog_sub; test subs_len không tăng.
- 9 LOW: element id board card / done / more dùng skey (machine\u1id).
- 10 LOW: chưa xong ở cleanup (vẫn kit::delayed + seq); nay kit::Timer (Option<Task>) cho rail filter, board notice, inbox snooze, toast.
- 11 LOW: migrate_pin_keys khi peers set / có batch: pin id thuần của session chỉ có ở 1 peer -> machine\u1id.
- 12 LOW: Esc trong Inbox thoát Inbox, không đóng toast trước; sửa 2 test inbox_p49 theo hành vi mới.
