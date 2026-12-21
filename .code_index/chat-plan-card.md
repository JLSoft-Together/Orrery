# chat-plan-card (PLAN-CARD-CORE)

Thẻ các bước cuối lượt chat, phần Rust. Hợp đồng: `.planning/PLAN-chat-plan-card.md` mục 9; nguồn dữ liệu: `docs/claude-code-integration.md` §11ax. Chỉ đọc transcript, không gửi gì vào session.

## File

- `core-transcript/src/chat/plan.rs`: `PlanState` (`update_plan` replace / `advance` không quay vòng về pending đầu list / `done`+`start` 1-based, `start` hạ active cũ về pending, `todo_write`, `wrap_up` recap, `empty`), `PlanStatus` (pending / active / done), hằng max (30 bước ra JSON, 160 ký tự, recap 300, giữ 200 bước để đếm).
- `core-transcript/src/chat/mod.rs` (Builder, Body, consts), `item_json.rs` (`Item::to_json`, mask qua `Clean::line`), `text.rs` (helper text / path), `plan_builder.rs`: `plan_tool` / `plan_sync` (1 item `p:<turn>` mỗi lượt, `seq` turn + 2, bump rev tại chỗ; list rỗng mà lượt đã có thẻ thì phát thẻ total 0 để UI ẩn, chưa có thẻ thì không tạo), `agent_started` / `agent_ended` / `agents_reset` (reset khi `sessionId` đổi hoặc `compact_boundary`).
- `core-transcript/src/chat/claude.rs`: gọi `plan_tool` ở nhánh `tool_use`; `tool_results` đóng Agent (trừ `async_launched`); `notified` đọc `<task-notification>` từ user line + `queue-operation`.
- `core-vm/src/chat/model.rs` + `plan.rs`: `ChatBody::Plan { source, items[ChatPlanItem{text,status}], done, total, recap, subagents_running }`, `plan::parse_plan` (clamp), `chat_view` giữ Plan (trước Files) tới prompt kế.
- `host-core/src/remote/guest_filter.rs`: `plan_counts`, `view_chat`, `gate_chat` (`remote/chat.rs::on_chat` gọi), lọc theo role `view` / guest (chỉ đếm).
- Test: `chat/plan_tests.rs` (14), `remote/guest_tests.rs` (gate_chat Reply + Polled role view), `remote/chat_tests.rs` (mask ShellClean), golden `core-vm/tests/golden/chat_model/*plan*`.

## FFI

Không có DTO chat trong `ffi-swift`: mac đọc JSON `ccm:chat` (op `page` / `poll`) qua `ipc_dispatch`; item `k:"plan"` theo hợp đồng mục 9.

## Treo

`TaskCreate` / `TaskUpdate` (id chưa xác minh), Codex `update_plan` (chưa có rollout thật), `source: "task"` chưa phát ra. Số `subagents_running` của thẻ lượt cũ không tự hạ khi subagent xong ở lượt sau (chỉ thẻ lượt đang mở được đồng bộ).
