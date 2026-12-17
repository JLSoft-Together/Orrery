# host-core-answer: trả lời bằng chữ từ toast và Inbox (`apps/core`, WIN-NTF11)

Chưa compile, chưa test (2026-12-17). Đường vào: `facade::inbox_send_text`, dùng chung cho Inbox win, toast win và mac (FFI). Dịch vụ nền: `host-core-services.md`. Đọc màn: `term-core-menu.md`. Phía win: `win-inbox.md`, `win-tray.md`.

| File | Vai trò |
|---|---|
| `apps/core/crates/host-core/src/facade.rs::inbox_send_text` | Lối vào, trả `TextResult` |
| `apps/core/crates/host-core/src/services/answer.rs::TextResult` | Sent, Changed, Gone, Busy, Empty, TooLong, Draft, TextOnly, Failed |
| `apps/core/crates/host-core/src/services/answer.rs::send_checked` | Kiểm item, stamp, `waiting`, pane đang chạy, rồi gọi `send_with` |
| `apps/core/crates/host-core/src/services/answer.rs::send_with` | Ghi chữ, chờ pane yên (`settle`, tối đa `KEYS_READY_MAX` 3 s), đọc lại màn, rồi Enter |
| `apps/core/crates/host-core/src/services/answer.rs::TextGate` | Khoá theo pane: lượt thứ hai đúng lúc lượt đầu chờ giữa chữ và Enter nhận `Busy` |
| `apps/core/crates/host-core/src/services/answer.rs::Hold` | RAII: nhả pane khi ra khỏi hàm, giữ dấu đã gửi |
| `apps/core/crates/host-core/src/term_hub/keys.rs::Typist::submit` | Ghi chữ (tối đa `SEND_KEYS_MAX` 8 001 byte), chờ `SUBMIT_DELAY_MS`, đọc lại, rồi mới ghi Enter |
| `apps/core/crates/host-core/src/term_hub/keys.rs::Typed` | Kết quả ghi: Sent, Held, TextOnly, Gone, Failed |
| `apps/core/crates/host-core/src/term_hub/keys.rs::screen_clear` | Pane đang chạy và màn Clear |
| `apps/core/crates/host-core/src/term_hub/board.rs::BoardPane` | Trường `screen: ScreenAsk` |
| `apps/core/crates/host-core/src/term_hub/track.rs::Track` | `last_output`: chỉ đọc để gửi sau 100 ms không có output |
| `apps/core/crates/core-vm/src/derive/inbox_answer.rs::inbox_answer_plan` | Chỉ ra plan Text khi `screen_clear` là true |

## Bất biến

- Chỉ gõ khi pane `waiting` và màn Clear. Ngoài hai điều kiện này thì từ chối.
- Kiểm lại item, stamp, pane và màn ngay trước khi gõ và sau mỗi lần chờ.
- Enter chỉ khi ô nhập chứa đúng chữ vừa gõ (`term-core/src/menu/composer.rs::holds_only`). Khác thì giữ không Enter, kết quả `TextOnly`.
- Sau `Sent` hoặc `TextOnly` dấu đã gửi được giữ lại: không gõ lại lần hai.
- Chữ gõ không vào log. Log chỉ ghi mã kết quả.

## Rủi ro

- Release có `panic = "abort"` (`apps/win/Cargo.toml`): guard `Hold` chỉ có tác dụng ở debug và test. Panic ở release thoát app, gate nằm trong RAM nên mất theo; chữ có thể còn trong ô nhập mà không có Enter.
- Nhận diện ô nhập theo cách agent vẽ. Agent đổi giao diện thì từ chối, không gõ nhầm.

## Liên kết

`term-core-menu.md` (đọc màn), `win-inbox.md` (phía win), `win-tray.md` (toast OS), `host-core-services.md` (dịch vụ nền).

## Agent rảnh (17/12)

- Toast `done:<id>` mang `idle {terminalId, since}` (`core-toast` `IdleTurn`, chỉ 1 session, không khi gộp / chia sẻ) -> `notify.rs::idle_reply` -> item `idle:<id>`, stamp `idle|<since>`; `answer.rs::locate` chỉ nhận khi có `pane_key` và status `idle`.
- Trạng thái lúc gửi đọc thẳng store: `monitor/turns.rs::{turn_of, idle_items, pane_of}`. KHÔNG dùng snapshot của pump, nó trễ tới 1 giây khi cửa sổ ẩn.
- `inbox_feed.rs::prefer`: key ngoài board (tab `t5`) không được đè id pty.
- Mac chưa nhận: backend `electron` gửi `toast.show` thiếu `body`.
