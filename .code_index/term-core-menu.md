# term-core-menu: đọc màn terminal để nhận menu, ô nhập và nháp (`apps/core/crates/term-core`)

Chưa compile, chưa test (2026-12-17). Click menu và parse menu: `term-core-client.md`. Lõi model: `term-core.md`. Trả lời bằng chữ: `host-core-answer.md`.

| File | Vai trò |
|---|---|
| `apps/core/crates/term-core/src/menu/state.rs::ScreenAsk` | Unread (chưa đọc, màn trống chưa có output), Clear (nhận ra ô nhập trống), Draft (ô có chữ nháp), Unsure (không nhận ra), Menu (màn có menu) |
| `apps/core/crates/term-core/src/menu/state.rs::scan_screen` | Phân loại màn, trả thêm `SeenMenu` |
| `apps/core/crates/term-core/src/menu/composer.rs::holds_only` | Ô nhập chứa đúng chữ vừa gõ (bỏ khoảng trắng); phần còn lại của màn không có dấu hiệu menu |
| `apps/core/crates/term-core/src/menu/hint.rs::menu_hint` | Dấu hiệu màn đang có menu |

## Bất biến

- Clear chỉ khi nhận ra ô nhập trống: Claude giữa hai đường `─`, Claude khung cũ `╭ │ ╰`, Codex dòng `›` có con trỏ. Còn lại là Unsure.
- Chữ mờ (SGR 2) và con trỏ đảo màu ngay trước chữ mờ không tính là nháp. Placeholder chỉ đổi màu mà không dùng SGR 2 thì bị coi là nháp.
- Đường `─` có nhãn, hoặc status line dài hơn 8 dòng: không nhận ra, từ chối.
- Câu dài có thể thành `[Pasted text ...]` hoặc ô cuộn: chữ vào pane nhưng không Enter, báo `TextOnly`.
- Claude hỏi bằng AskUserQuestion vẽ menu, không có ô gõ. Permission prompt cũng không có ô gõ.
- Dạng ô nhập Claude lấy từ `docs/claude-code-integration.md` §11p (2.1.299). Codex chưa có fixture ô nhập: luật `›` là suy đoán.
