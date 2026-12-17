# term-core-client: client PTY WS và click menu (WP-03.2, WP-03.4)

Phần client của `term-core.md`. Lõi model: `term-core.md`.

## Client PTY WS (WP-03.2)

| File | Vai trò |
|---|---|
| `apps/core/crates/term-core/src/client.rs::PtyClient` | 1 WS mỗi pane: `connect(handle, Endpoint, Launch, cols, rows)` trả `(PtyClient, Receiver<ClientEvent>)`; `input` (cắt 64 KiB, không chặn), `resize`, `claim`, `kill`, `report_cwd`, `detach`; `request` / `kill_by_id` dùng socket ngắn; header `origin: orrery-native://app` |
| `apps/core/crates/term-core/src/flow.rs` | `OutputBudget` (semaphore 4 MiB, permit nằm trong `Chunk`, drop chunk mới nhả), `InputBudget` (2 MiB), `Chunk` |
| `apps/core/crates/term-core/src/reattach.rs::ReattachPolicy` | max 5 lần / 30 s, `RESET_TERMINAL` (`ESC c`) |
| `apps/core/crates/term-core/tests/client_hub.rs` | `Hub` thật trong process qua `core_pty::ws::serve`: `reattach_after_4001`, `close_4000_ends_session`, `gone_session_reports_exit`, claim sau `resized`, `request` / `kill_by_id` |

- Close 4001 và đã có `ready`: `Reattaching{attempt}`, `Data(ESC c)`, attach lại (Own gửi cols / rows hiện tại), server gửi `ready{replay}` + ring. Quá 5 lần / 30 s thì `Disconnected{4001}`.
- Close 4000 / khác / mất mạng: `Disconnected{code}` rồi stream kết thúc, không tự gắn lại. `gone`: phát `Gone` rồi kết thúc.
- Backpressure: `Own` ngừng đọc socket khi consumer giữ > 4 MiB `Chunk` chưa drop (TCP đầy làm `Meter` server giữ `Gate`). `View` không gate (đọc liên tục; server đóng 4001 sau 8 MiB nếu không đọc): consumer phải drain, bỏ khung vẽ chứ không bỏ byte. Consumer phải drop `Chunk` sau khi feed vào model.
- `resized` từ client khác đặt `resized_by_other`; `input` kế tiếp (chỉ `Own`) gửi `claim` trước; `ready` đặt lại cờ.
- Chưa có `flush_sync` DEC 2026; `TermHub` gộp model + client ở host-core.

## Click menu (WP-03.4)

`menu/`: `screen` (`read_screen`), `parse` (`parse_term_menu`, chỉ `confident`), `question`, `keys` (`plan_menu_keys`, `plan_confirm_keys`), `click` (`plan_click`), `hit` (`row_at`, `is_plain_click`, `MouseGate`), `state` (`MenuState`, `parse_screen`; throttle 100 ms, ẩn 1000 ms). Test: `tests/golden_menu.rs`, `menu_state.rs`.

