# WIN-P4.9b nhat ky

Muc tieu: not phan thieu cua WP-08.P4.9 (INB-007 submit, INB-008/009 menu_queue, NTF-011/012 toast go chu, chip popover).

- audit: core da co host-core menu_toast (OS toast, on_menu_action), services::answer (send_text, notice_reply, TextResult), os/reply.rs + os/toast.rs ReplyUi (thuan, chua noi activation). Win thieu: PaneInput::submit, menu queue, UI nut menu.
- INB-007: PaneInput::submit (clean_answer_text + CR) o vm/pane_input.rs, HubPaneInput (term/pane_input.rs), DevPaneInput; inbox send_text doi insert -> submit
- menu: MenuSeen + PaneInput::menu, PaneHost::menu_seen (hub.rs, remote.rs, term/pane_input.rs)
- phim M = menu ke tiep (InboxKey::NextMenu)
- tests/inbox_p49b.rs viet (4 gpui test menu); cho launch agent sua loi bien dich moi chay duoc
- inbox_p49b 4/4 pass; chay full test + clippy
- full test pass, clippy chi con loi launch; xong
- vong1: answer_menu_sig nguyen tu (PaneHost/HubHost qua answer_keys_for), submit chan khi co menu, MenuAnswer = MenuAnswerOutcome
- vong1: menu_ui gom 1 task, requery timer sau Sent, menu_sent sig, test mo rong
