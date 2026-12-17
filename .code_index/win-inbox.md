# win-inbox: menu hỏi trong Inbox (Claude / Codex) (`apps/win`)

Card Inbox có menu lựa chọn (Claude / Codex hỏi, chọn bằng số hoặc nhãn). Khung app: `win.md`. Terminal và trả lời vào pane: `win-host-term.md`. Board, Inbox theo session: `win-monitor.md`.

## File chính

| File | Vai trò |
|---|---|
| `apps/win/src/features/inbox/menu_board.rs::MenuBoard` | Bọc `core_vm::menu_queue::MenuQueue` theo `SessionRef`: `report`, `retain_sessions`, `count`, `has`, `options`, `next` |
| `apps/win/src/features/inbox/menu_board.rs::answer_confirmed` | Trả lời menu nguyên tử theo `sig`: đối chiếu chữ ký rồi gửi lựa chọn `index` qua `PaneInput`, trả `MenuAnswer` |
| `apps/win/src/features/inbox/menu_board.rs::MenuOptions` | Danh sách nhãn lựa chọn của một menu đang hiện |
| `apps/win/src/features/inbox/menu_ui.rs::sync_menus` | Một task đồng bộ menu từ `MenuBoard` cho Inbox, không tạo task theo từng card |
| `apps/win/src/features/inbox/menu_ui.rs::answer_menu` | Gửi lựa chọn, chỉ gọi khi chủ nhân bấm; `menu_count`, `menu_options_of`, `select_next_menu`, `reply_field` phục vụ UI |
| `apps/win/src/term/hub.rs::answer_menu_sig` | `PaneHost`: trả lời menu ở tầng terminal theo `sig`, trả `MenuAnswerOutcome` |

## Bất biến

- Menu không tự trả lời. Chỉ gửi khi chủ nhân bấm (ngoại lệ 6 của `CLAUDE.md`, chỉ gõ đúng phím đã chọn).
- Trả lời theo `sig`: nếu menu đã đổi thì không gửi phím sai vào pane. Kiểm và gửi nằm trong một lần gọi (`answer_confirmed`).

## Liên kết

Launch: `win-launch.md`. Mục lục: `win.md`.
