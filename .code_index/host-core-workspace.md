# host-core-workspace: WorkspaceService, route theo phase, bảng action (WP-01.14)

Bên thực thi Rust cho `WorkspaceHost` của app native. Index kế: `host-core.md` (RoutedWorkspace, PageWorkspace), `host-core-vm.md`, `core-vm.md` (`workspace::WorkspaceModel`), `core-vm-agent-tools.md` (`who_is_editing`). Report: `.planning/native-ui/wp/WP-01.14-report.md`.

## File chính

| File | Nội dung |
|---|---|
| `apps/core/crates/host-core/src/workspace/actions.rs` | `ACTIONS` (40 dòng theo thứ tự `WorkspaceAction::ALL`: `Group`, `Source`, `svc` D16..D21, `native_from`, `needs_pane`), `row_of`; `DIRECT` 33 chuỗi đi thẳng Desk / board (`DirectRow { name, group, file }`, `tests/actions.rs` đọc từ đây) |
| `.../workspace/service/route.rs` | `Route`, `Phase` (P3..P11), `PHASE = P4`, `route(phase, a)` = `Native` khi `phase >= native_from`, `native_actions(phase)`; `routed.rs` re-export |
| `.../workspace/service/mod.rs` | `WorkspaceService { io, model, notes, run, run_wait }`, `answer(action, args) -> Option<Value>` (None = chưa native, `ask` trả `Offline`), `on_run_event`, `notes_json`, `note_of`, `caller`; `ServiceLink` (native của `RoutedWorkspace::for_core`, giữ `Weak<HostCore>`); `HostCore::workspace_service()` (OnceLock `HostCore.service`), `run_event_to_service` (gọi trong `HostCore::emit` khi `ccm:run-event`, chỉ khi service đã tạo) |
| `.../service/io.rs` | trait `ServiceIo` (desk, pane registry, terminal_of_pid, terminal, pref, now_ms), `HostIo` (Desk `call_inside(_allowing)`, `Registry::pane_place`, `VmHandle`, `Prefs`), `TermInfo` (`mcp_name` = alias, hoặc title khi không auto), `desk_within` (thread + timeout) |
| `.../service/model.rs` | `ModelMirror`: `WorkspaceModel::load` từ prefs `ccm.workspace.{panes,last,recent,preset}`, nạp lại khi chuỗi đổi; `term_of_session`, `tab_name` |
| `.../service/index.rs` | `resolve(io, mirror, from) -> CallerPane`: pane term có `sessionId == from`, nếu không có thì pane của Registry MCP (cwd, pid -> terminal); tên như `nameOf(p, {title:false})` |
| `.../service/notes.rs` | `owner.notify`: `clean_note_text`, level info / attention / done, ghi chú 1 / terminal (bỏ terminal không còn), trả `{ok, tool, name, terminalId?, inbox}` |
| `.../service/run.rs` | `RunCache` từ event run (session / log / error / devices / projects): `LOG_CAP` 5000, `ERROR_CAP` 500, `ENDED_KEEP` 20, `LogSeq {epoch, total}`, `restored` (session thấy qua `ccm:run-sessions` trước event), `dir_key`, `in_root` |
| `.../service/run_pick.rs` | `ccm.run.selected`, `selected_config`, `devices_for` (android adb, flutter theo platform project), `selected_device`, `device_for` -> `DevicePick` |
| `.../service/run_calls.rs` | `run.app` / `run.status` / `run.log` theo `mcpRun.ts` (refused `config` / `device` / `no-session` / `not-running` / `running` / `no-config` / `waiting` sau 4 s), cursor `<id>.<epoch>.<seq>`, `lastError` |
| `.../service/editors.rs` | `file.editors`: pane agent đang chạy từ mirror, `ccm:overlap-files` max 12 thư mục, `core_vm::agent_tools::who::who_is_editing` |
| `.../service/fake.rs` | `FakeIo` cho test (desk theo kênh hoặc kênh + đối số đầu, `slow`) |
| `apps/core/crates/host-core/tests/routing.rs` + `tests/golden/workspace_reply.json` | matrix P3..P11, golden phản hồi (viết tay theo web, so cả qua `parse_mcp_page_result`), action cần pane ở P4 vẫn tới page, headless MCP native |

## Bất biến

- P4: chỉ `owner.notify`, `file.editors`, `run.app`, `run.status`, `run.log` route `Native`; P5 trở đi mọi action `Native` (WP-01.18 cài phần còn lại; tới đó `answer` trả `None` -> `Offline`).
- Bản Tauri (`ShellKind::Page`) không tạo `WorkspaceService`: không giữ log run thứ 2 trong bộ nhớ.
- Service chỉ giữ `Weak<HostCore>` (qua `HostIo`), `strong_count == 1` sau `shutdown`.
- Không gõ phím vào pane ở WP này; `crossProject` của `who_is_editing` (agentTouches) chưa có, `lastError` chưa đọc crash block (`runCrash.ts`).
