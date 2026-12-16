# WIN-FIX-1217 report

Kết quả: DONE (12/12). `cargo test --locked -j 8 --no-fail-fast` trong apps/win: 0 fail (gồm tests/fix_1217.rs, 16 test). `cargo clippy --locked -j 8 --all-targets -- -D warnings`: sạch.

| # | Trạng thái | Chỗ sửa | Test |
|---|---|---|---|
| 1 | xong | `Command::Projects` mở ProjectSwitcher (Ctrl+Alt+P, bấm lại bước qua), `Command::Layouts` + palette "cmd.layouts"; drop file khi không có terminal -> `choose_agent` (không agent: toast agentChoice.none); `app/root_restore.rs`: `offer_restore` gọi `ccm:run-state` + kiểm thư mục, `decide` theo restoreMode, `Prefs.last_layout` lưu mỗi lần workspace đổi (chỉ khi có tab); picker Run(keys)/LayoutOnly dựng lại layout (shell của project không chọn bị bỏ). overlay `projects` của main_win mở switcher | commands_open_the_launch_dialogs, restore_decision_*, last_projects_*, restore_layout_*, workspace_changes_are_remembered_and_unclean_start_opens_the_restore_picker |
| 2 | xong | InboxEvent::OpenSession/ViewDiff mang SessionRef | inbox_open_for_a_peer_session_never_opens_the_local_twin |
| 3 | xong | RailView::ref_of + VmModel is_pinned_of/set_pins_of/move_pin_of | rail_pin_menu_uses_the_row_machine, pin_by_ref_never_touches_the_other_machine |
| 4 | xong | open_project peer: chỉ mở nếu session đầu không trùng id local, else toast remoteUnavailable | open_project_on_a_peer_flashes_*, ui_round6 (peer không trùng vẫn mở) |
| 5 | xong | VmModel::state_for(&SessionRef) cho board.rs + orbit/view.rs | state_for_resolves_by_machine_when_ids_collide |
| 6 | xong | Root::refocus_page dùng trong close_overlay | closing_an_overlay_on_inbox_returns_focus_to_inbox |
| 7 | xong | note_toast + kit::Timer 6000ms, toast mới thay timer | note_toast_times_out_and_a_new_one_restarts_the_timer |
| 8 | xong | Overlay::Dialog(.., Vec<Subscription>) + attach_dialog_sub | dialog_subscriptions_do_not_pile_up_on_root |
| 9 | xong | skey cho id board card, group, nút more, done row | (không test được qua element id) |
| 10 | chưa xong từ gói dọn (vẫn kit::delayed + seq) -> xong | kit::Timer cho rail filter, board notice, inbox snooze (due list, 1 timer), toast | gián tiếp qua test hiện có + toast |
| 11 | xong | marks::migrate_pin_keys gọi ở set_machines và batch có event | old_plain_peer_pins_migrate_once_*, colliding_plain_pin_stays_with_local_session |
| 12 | xong | InboxEvent::Close chỉ thoát Inbox; sửa 2 test inbox_p49 + 1 assert ui_round6 (Projects mở switcher) | escape_in_inbox_leaves_inbox_even_with_a_toast_showing |

Giới hạn còn lại: "thả phím Ctrl+Alt mở project" (PRJ-001) vẫn thiếu (gpui không có hook); palette `Command::OpenSession(id)` và rail click vẫn id-only (ngoài phạm vi); rail trùng id giữa 2 machine chọn machine của hàng đầu tiên khớp; picker restore dựa `Prefs.last_layout` (win chưa có LastWorkspace của core); cwd của tab Session lúc khởi động có thể trống nếu vm chưa nạp.

Commit message đề xuất:
fix(win): wire P5.10 launch dialogs (project switcher, layouts, agent choice on drop, restore picker with last layout), SessionRef for inbox/board/pins/open_project, refocus page after overlays, note toast timeout, single Timer for debounces, dialog subs in overlay slot, pin key migration, Esc leaves Inbox (WIN-FIX-1217)
