# mac-agent-tools: cửa sổ Công cụ agent (M9)

`FeatureAgentTools`, mở bằng lệnh `agentTools` (menu Công cụ, palette). Router: `AppModel+AgentSheet.openAgentTools` (project = `toolCwd`, session = tab local đang focus cùng cwd), overlay `.agentTools`, view `AgentToolsDialog`, state `AgentToolsModel` (đổi project thì tạo model mới, reply muộn rơi vào model cũ; model ghi chú giữ theo root).

| Tab | File | Channel |
|---|---|---|
| Ghi chú | `Notes/` | `notes-read/write` |
| Context + memory doctor | `Context/ContextModel`, `ContextPanel` | `ctx-sources`, `memory-doctor` |
| Quyền | `Context/PermRules` (port `core_vm` perm, chưa có FFI), `PermModel`, `PermPanel` | `perm-read/allow` |
| Extension, MCP, hook | `Extensions/` | `ext-status/mcp/install/remove/login`, `hooks-list/toggle/test` |
| Công cụ session, overlap | `Session/` | `ext-project(-toggle)`, `ext-session-usage`, `overlap-files/dryrun` |
| Handoff, prompt | `Handoff/` | `handoff-list/preview`, `prompts-import/export` |

`AgentKit/`: `AgentMask` (che token / header / env / URL), `ToolFail`, `ToolState`, view dùng chung.

Invariant:
- Confirm: host hỏi cho `ext-install/remove`, `hooks-toggle`, `hooks-test` (lần đầu mỗi hook), `perm-allow`; app chỉ hỏi `ext-login`, ghi đè / bỏ ghi chú. `ext-project-toggle` chỉ chạy khi bấm Áp dụng.
- `notes-write` không có `expectedMtime`: luôn đọc lại trước khi ghi, khác bản gốc thì conflict.
- `ext-*` trả lỗi ở `code`, `hooks-*` / `perm-*` trả ở `error`; `cancelled` thì im.
- Tên server trong `ext-session-usage` là tên tool đã thay ký tự lạ bằng `_`.
- `CatalogEntry.all` phải khớp `core-desk/src/extensions/catalog.json` (có test).
