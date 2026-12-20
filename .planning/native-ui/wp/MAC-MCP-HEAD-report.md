# MAC-MCP-HEAD: nhãn "thiếu MCP" và "Nạp lại MCP" ở pane head mac

Ngày 21/12/2026. PHD-015 (nhãn) và PHD-014 (nút) xong cho mac.

## Đã làm

1. id pty một nguồn: `TerminalRegistry.paneId(tabId)` (từ `HubTerminalView.paneId`, set ở event `.ready`). `AppModel+Mcp.swift::McpWatch` (`@Observable`) giữ tập tab thiếu MCP, header chỉ đọc `McpWatch.missing`, không truyền id ngược qua view.
2. Nhãn: `PaneHeadSlot.mcp` ghim ở header khi `PaneHeaderInfo.mcpMissing` (icon `mcpMissing` = `exclamationmark.triangle`, chữ "Thiếu MCP" / "MCP missing", tone waiting). Bấm nhãn mở menu "Thao tác khác".
3. Nút: `PaneHeadMore.reloadMcp` trong menu "Thao tác khác", disabled khi agent đang working. i18n en + vi: `ws.mcp.missing`, `ws.mcp.missing.help`, `ws.mcp.reload`.
4. Core: `core_vm::workspace::pane_state::mcp_missing_for`, façade `host_core::facade::mcp_pane_facts` (+ `pub use McpFacts`, thêm vào FACADE và SPEC-00 mục 5.3), ffi `mcp_pane_missing` (`ffi-swift/src/mcp_ffi.rs`), `TermOpenDto::AgentResume`.
5. Làm mới: vòng 5 s (`McpWiring.interval`) + khi `onPaneReady`.

## Hành vi nạp lại (không gõ vào pane)

Core `reload_mcp` = `request_restart` (kill pty rồi mở lại resume), không gõ `/mcp`, nên không cần ngoại lệ core-principle. Mac: `AppModel.reloadMcp` -> `McpWiring.reopen` (chỉ claude / codex local, resume theo `SessionRef.id`) -> `TerminalRegistry.restart` (`HubTerminalView.terminate()` luôn kill, kể cả pane attach) -> view mới mở bằng `HubOpen.agentResume`. Chỉ chạy khi chủ nhân click mục menu.

## Kết quả kiểm

- `cargo test --locked -j 4 -p ffi-swift -p layer-rules`: xanh (test mới `mcp_ffi` 3). Lỗi `core_vm::` trong façade (rule edges) đã sửa bằng re-export `McpFacts`. Clippy `-D warnings` (ffi-swift, host-core, core-vm): sạch. `mac-core.mjs`: bản sinh up to date.
- Swift: build xanh; full suite xanh trừ 1 test mới sai cwd (đã sửa, chạy lại `ReloadMcpTests` xanh). Test mới: `PaneHeadTests.testMcpMissing...`, `ReloadMcpTests` (3), `McpWiringTests` (3).
- `mac-arch-check` 25 vi phạm (không tăng), `npm run qa -- --no-native --no-cargo` 6/6, `index-check` ok. Scratch build đã xoá.
- Sửa nóng: `Icon.mcpMissing` trùng raw value `integrations`, đổi sang `exclamationmark.triangle`.

## Cần chủ nhân kiểm tay

- `resume` dùng `SessionRef.id` (id session monitor): kiểm với 1 session Claude và 1 Codex thật xem resume đúng hội thoại.
- Win chưa có nhãn / nút này (`head_actions_plan` chưa có khoá MCP); mac thêm `reloadMcp` ngoài danh sách core.
- Treo từ FFI-8: `Prompts` map thành `more.queue` trùng slot queue, chưa đụng.

## File chính

`apps/core/crates/ffi-swift/src/mcp_ffi.rs`, `term.rs`, `lib.rs`; `host-core/src/facade.rs`; `core-vm/src/workspace/pane_state.rs`; `apps/mac/Sources/Router/AppModel+Mcp.swift`, `AppModel+Core.swift`, `AppModel+Machines.swift`, `RootView.swift`; `FeatureTerminal/TerminalRegistry.swift`, `HubTerminalView.swift`, `TerminalPaneView.swift`; `FeatureWorkspace/Model/PaneHeadPlan.swift`, `Views/PaneHead.swift`; `OrreryBridge/McpProbe.swift`, `TerminalHub.swift`; `.code_index/mac-mcp-head.md`.
