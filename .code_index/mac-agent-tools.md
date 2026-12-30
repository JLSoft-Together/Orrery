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
- `notes-write`: đọc lại trước khi ghi (khác bản gốc thì conflict) và gửi `expectedMtime` = `mtimeMs` của lần đọc đó; core trả `conflict` thì đọc bản mới, giữ chữ đang gõ, cho chọn như trên. File chưa có (`mtimeMs: null`) thì không gửi.
- `ext-*` trả lỗi ở `code`, `hooks-*` / `perm-*` trả ở `error`; `cancelled` thì im.
- Tên server trong `ext-session-usage` là tên tool đã thay ký tự lạ bằng `_`.
- `CatalogEntry.all` phải khớp `core-desk/src/extensions/catalog.json` (có test).

## Gói M12b (chuỗi `m13.`)

| Việc | File |
|---|---|
| Danh mục MCP (khớp `catalog.json`, có test) | `Extensions/McpCatalog.swift`, `AddPanel.swift` |
| Nguồn tự nhập (marketplace / MCP URL / plugin), kiểm định dạng | `Extensions/SourceForm.swift` (`ccm:ext-source`) |
| Handoff -> pane `claude` mới, điền câu đọc tiếp, không Enter | `Handoff/HandoffResume.swift` (`HandoffFill`), `Router/AppModel+HandoffResume.swift` |
| Prompt trùng tiêu đề: giữ cả hai / ghi đè / bỏ qua | `Prompts/PromptImport.swift`, `HandoffPanel`, `PromptEditorView`; hàng đợi: `QueueDialog` |
| Chip chờ limit ở header pane session | `OrreryBridge/AgentSignals.swift` (`LimitReset`), `FeatureWorkspace/Views/PaneHead.swift` |
| Báo hai session cùng sửa file (có từ trước) | `Router/AppModel+Clash.swift` |

Bất biến:
- Core hỏi confirm cho `ext-install/remove/source`; app không hỏi lại. `ext-login` app hỏi.
- Secret (field MCP, header) lấy khỏi model trước khi gửi, che trong lỗi, xoá khi đóng / rời tab. Header cấm `"` và `\`: core che bằng thay chuỗi thô trong JSON nên ký tự escape sẽ lọt ra hộp confirm.
- `closing()` tăng epoch: trả lời muộn bị bỏ.
- `HandoffFill` chỉ dán vào đúng pane (`ownerOf(pid) == paneId`) khi agent `idle`; tối đa 90 lần x 1s, quá thì đưa câu vào hàng đợi. Tên file ngoài `[A-Za-z0-9._-]` không cho mở.
- Chip limit chỉ có ở tab gắn session (tab shell chạy `claude` chưa có header từ session).

Tab Đính kèm (MAC-N3): `Attach/{AttachModel,AttachPanel,AttachThumb}.swift`. `ccm:pick-files`, dán (nút / Cmd+V: file copy từ Finder, hoặc ảnh lưu thư mục tạm), kéo thả vào panel, max 50; thumbnail ImageIO max 256 px mỗi dòng, không đọc được thì icon file; "Chèn" dán đường dẫn vào pane đang focus, không bấm Enter. Ảnh / file ảnh Cmd+V thẳng vào pane agent: `TerminalRegistry.onAgentPaste` -> `AttachModel.keepPasted(pane:)` nhớ theo tab; `show(pane:live:)` lúc mở dialog liệt kê ảnh của pane đang focus, nhãn "Đã gửi"; không tick thì "Chèn" bỏ qua mục đã gửi.
- Tab session: `Session/SessionToolRows.swift` nhóm MCP / plugin, mỗi mục 1 dòng, đầu nhóm có số bật / tổng.
