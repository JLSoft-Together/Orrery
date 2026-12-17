## WIN-P4.9b — PARTIAL

- Đã đổi:
  - `apps/win/src/vm/pane_input.rs` — `submit_bytes` (clean_answer_text + `\r`), `PaneInput::submit`, `MenuSeen` + `PaneInput::menu` (default None), `DevPaneInput::submit`.
  - `apps/win/src/term/pane_input.rs` — `HubPaneInput::submit` (local only, một lần `send_keys`), `HubPaneInput::menu` (owner theo pid rồi `host.menu_seen`), test `submit_types_clean_text_with_enter...`.
  - `apps/win/src/term/remote.rs`, `term/hub.rs` — `PaneHost::menu_seen` (default None), HubHost đọc `hub.menu_choices` ra `AnswerMenu` (kind, agent, items, numbered, question, since_ms).
  - `apps/win/src/features/inbox/menu_board.rs` (mới) — `MenuBoard` bọc `core_vm::menu_queue::MenuQueue` theo SessionRef (chỉ máy local), `retain_sessions`, `options` (`toast_options`, max 3), `next` xoay vòng, `answer_confirmed` (đọc lại menu thật, `item_for_answer` so `menu_sig`, lệch thì Changed và không gõ gì). 6 unit test.
  - `apps/win/src/features/inbox/menu_ui.rs` (mới) — `sync_menus` (query nền một lần mỗi card id), `answer_menu` (chỉ chạy khi chủ nhân click nút), `select_next_menu`, `menu_buttons`, `menu_count`, `menu_options_of`.
  - `features/inbox/{view,keys,nav,model,mod}.rs` — nút menu trên card, phím `M` (menu kế tiếp), `AnswerState::Changed`, `send_text` đổi `insert` sang `submit`.
  - `apps/win/i18n/p4/{en,vi}.json` — `inbox.menu.changed`.
  - `apps/win/tests/inbox_p49b.rs` (mới) — 4 gpui test.
- Tiêu chí: 3/6 đạt (INB-007, INB-008, INB-009). Chưa đạt: NTF-011, NTF-012, chip popover.

| Mã | Kết quả |
|---|---|
| INB-007 | Đạt: Enter/nút Gửi trên thẻ text gõ chữ đã làm sạch (max 500) kèm Enter vào pane local; remote Refused; guard Sending một lần (có từ trước). Chặn "prefill / compact" của bản web không có tương đương ở Win (pane không có prefill), không làm. |
| INB-008 | Đạt ở Inbox: MenuQueue của core-vm (since giữ khi layout + câu hỏi không đổi, forget khi session mất / pane đổi, next xoay vòng) nối vào card; phím M. Nguồn report là hub (`menu_seen`), không phải webview. Chưa có picker (`register`) vì Win không có picker web. |
| INB-009 | Đạt: nút chỉ gõ phím khi chủ nhân click; trước khi gõ đọc lại menu thật và so `menu_sig`, lệch thì hiện "Menu đã đổi" và không gõ. Menu có > 3 lựa chọn, multi, "other" / submit không hiện nút (đi qua nút Mở pane). |
| NTF-011 | CHƯA: toast OS có ô nhập cần WinRT `<input>` + activation `userInput` + `Notification` mang `ReplyUi` (`host/bridge.rs::notification` đang bỏ `Notice.reply`; `os/win/toast.rs` dùng `toast_xml`, không `toast_xml_with`). Phần thuần đã có sẵn (`os/reply.rs`, `ReplyUi`, core `facade::notice_reply`). Ngoài phạm vi + không test được không có WinRT. |
| NTF-012 | CHƯA nối: core `services::answer` đã từ chối pane đóng / không log chữ (test core). Win chưa có đường gọi `notice_reply`. |
| Chip popover | CHƯA: thuộc WorkspaceTabBar (WP khác). |
| Toast lựa chọn trong app | Core `menu_toast` đã tạo toast OS với nút trả lời (`on_menu_action`), Win nhận qua `Notice`; Win chưa vẽ toast menu trong app (core payload `ccm:menu-toast` chưa được forward). |

## Audit / Review / Test / Nhìn

- Audit: `PaneInput::insert` là paste không Enter nên ô trả lời trước đây chỉ dán chữ; menu_queue core-vm đủ logic, Win chưa nối; host-core đã có menu toast + notice_reply, bên Win thiếu nối `Notice.reply`.
- Review edge case: session mất (`retain_sessions` + prune `menu_asked` / `menu_notes` theo id card), máy remote (không vào queue, click Refused, test), Esc (không đổi, vẫn đóng ô gõ rồi bỏ chọn rồi rời Inbox), IME (Enter khi composing do kit::TextInput xử lý từ vòng 1, không đổi), toast > 3 (không đổi, inbox_p49 vẫn pass), pane đổi menu giữa lúc nhìn và lúc click (test `a_changed_menu_refuses_the_stale_click`), click lần hai khi đang gửi (bị chặn, test).
- Test: `cargo test --locked -j 8 --test inbox_p49b` → 4 pass / 0 fail. `cargo test --locked -j 8 --no-fail-fast` (apps/win) → toàn bộ pass, 0 fail (lib 773). `cargo clippy --all-targets -D warnings` → 3 lỗi, đều ở launch của agent khác (`app/root_launch.rs:77`, `features/launch/view.rs:14`, `features/launch/extras/tests.rs:209`), không có lỗi ở file của gói. Sau sự cố ổ đầy: đã kiểm các file ghi không bị cắt cụt.
- Nhìn: CHƯA NHÌN (không chụp scene; chưa thêm scene "inbox có menu").
- Hạn chế đã biết: menu của card chỉ query một lần mỗi card id (đổi menu trong cùng card chỉ được phát hiện lúc click, an toàn nhờ sig). Không có timer poll để tránh cooldown thừa.

## Ngoài phạm vi cần main xử lý

- NTF-011/012: `host/bridge.rs::notification` (map `Notice.reply` sang `Notification`/`ReplyUi`), `vm/notify.rs` (`Notification` thêm trường reply), `os/win/toast.rs` (`toast_xml_with`, parse `userInput`), gọi `host_core::facade::notice_reply`.
- Forward `ccm:menu-toast` nếu muốn toast menu trong app.
- Chip popover (WorkspaceTabBar).
- Lúc chạy test, `features/launch` của agent khác đang dở nên lib chưa build được một lúc; không liên quan gói này.

## Commit message đề xuất

feat(win): submit text answers with Enter and add inbox menu queue with sig-checked option buttons (WIN-P4.9b)

## Review vòng 1 (opus)

- HIGH 1 sửa: `PaneHost::answer_menu_sig(pane_key, sig, index)` + `PaneInput::answer_menu_sig`; HubHost chạy `services::inbox::answer_keys_for` (so sig, đúng pane, còn WAITING menu) rồi `hub.answer_menu`, không bao giờ `send_keys` thô; `HubPaneInput` kiểm owner == `MenuSeen.pane_key` (lệch thì Changed). `answer_confirmed` chỉ còn: đọc menu, kiểm item, gọi hàm nguyên tử. Test: `menu_answer_is_atomic_and_never_falls_back_to_raw_keys` (lần đọc 2 là None / menu khác / pane khác thì log không có gì), `a_menu_that_changes_between_the_two_reads_types_nothing`.
- MED 2 sửa: `HubPaneInput::submit` đọc `menu_seen(owner)` ngay trước khi gửi, có menu thì Refused. Test `submit_is_refused_while_a_menu_is_on_screen`. Chưa đi qua `services::answer::send_with` (cần HostCore, không khả thi từ PaneHost); stamp câu hỏi chưa kiểm (Win chưa có stamp trong card).
- MED 3 sửa: sau Sent, `menu_sent` lưu sig đã gửi; nút chỉ khóa khi sig hiện tại trùng; timer một lần 1500ms (`menu_timer`) xoá `menu_asked` và query lại. Test `a_second_menu_in_the_same_card_is_answerable...`.
- LOW 4: owner không có / pane đóng trả Unavailable (HubHost + HubPaneInput). LOW 5: `answer_menu` trả false trước khi Sending nếu không còn option khớp sig (test `a_click_without_options_does_not_start_sending`). LOW 6: `sync_menus` gom một task duyệt tuần tự các session. LOW 7: test 2 lần đọc khác nhau (trên) và `the_text_reply_goes_through_the_view_as_one_submit` qua `InboxView::send_text`.
- Test vòng 1: `cargo test --locked -j 8 --no-fail-fast` trong apps/win → mọi suite pass, 0 fail (lib 776, inbox_p49b 7). Clippy: 1 lỗi duy nhất `tests/fix_1217.rs:265` (bool_assert_comparison, không phải của gói); file của gói sạch.
