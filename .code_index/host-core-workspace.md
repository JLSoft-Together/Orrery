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
| `.../service/fake.rs` | `FakeIo` cho test (desk theo kênh hoặc kênh + đối số đầu, `slow`, link pane, menu, inbox, `typed_text`, toast, watch status) |
| `.../service/acts.rs` | `Acts` (dùng chung Telegram / MCP / phone): tên pane, `info` / `infos` (`unique_names`), `resolve` (`SessionTarget` -> pane key, `Fail { error, panes }`), `send` / `send_all` / `press` (`keys_ready`, `key_of`), `deliver` (gõ `prefill` / `type_keys` qua `ServiceIo::type_into`, chunk 3800 byte, nhiều dòng thì bracketed paste, chưa có terminal thì giữ chờ), `flush_pending`, `is_busy`, `same_project` |
| `.../service/telegram.rs` | D19: 12 action `session.*` Telegram (status, send, sendAll, keys, tail, compact = Compact flow `compact::start`, closeOwner, focus, create, resumeList, resume, answer), ghi chú Inbox + toast |
| `.../service/agent_calls.rs` | D20: MCP `session.open` (nguồn theo `Caller`), `workspace.show`, `session.handBack`, `session.list`, `session.sendTo` (chỉ gõ, không Enter), `session.close` |
| `.../service/phone.rs` | D18: `ws.*` điện thoại (open, close + `needsConfirm`, rename, move, reopen, send, keys, menu, reply, snooze; compact / handoff / merge qua `phone_ops.rs`), `remote.typed`, `remote.logged`, dedupe theo `rid` (`extras.rs`: 60 s, 50 mục) |
| `.../service/summary.rs` | D17: `build` (`core_vm::derive::remote_summary::build_summary` + `remote_menu_of`, rev theo hash), `publish` -> `ServiceIo::publish_summary` (`Remote::publish`); `remote.summary.get` |
| `.../service/checklist.rs` | D21: `checklist.run` (`ccm:checklist` list / setCheck, `RunScript`, thread `ws-check` chờ `ServiceIo::shell_exit`, max 30 phút) |
| `.../service/agent_status.rs` | D22: `AgentStatuses` (watch `ccm:agent-status-watch` cho pane agent đang chạy, nhận `ccm:agent-status` từ `HostCore::emit`, `WorkspaceService::status_of`) |
| `.../service/compact.rs`, `compact_text.rs` | HC-WIRE2 Compact (ngoại lệ 1, §11x): `start` (pane agent `idle`, không prefill / compact), `tick` mỗi `WorkspaceService::tick` (`Check` đọc `ccm:read-file`, chỉ `missing` chặn; `Resumed` khi `compactions` tăng), `sweep` 15 s (max 10 phút), `cancel` / `stop_auto`, pref `ccm.compactAuto`, notice -> `ServiceIo::toast` (en / vi); `TermInfo.{compactions, cwd}`, `ServiceIo::offset_min`; `deliver` xoá `prefillAuto` |
| `.../service/handoff_merge.rs`, `phone_ops.rs` | HC-WIRE2 `ws.handoff` (`ccm:handoff-list` top 5, gõ dòng đọc handoff không Enter), `ws.merge` (`wp_root` + `merge_command`, shell mới qua `run_script`, gõ lệnh không Enter); `phone_ops.rs` = 3 handler compact / handoff / merge |
| `.../service/text.rs`, `extras.rs` | chuỗi en / vi (ghi chú, confirm đóng), cache `rid` + undo snooze + `SummaryState` |
| `apps/core/crates/host-core/tests/routing.rs` + `tests/golden/workspace_reply.json` | matrix P3..P11, golden phản hồi (viết tay theo web, so cả qua `parse_mcp_page_result`), action cần pane ở P4 vẫn tới page, headless MCP native |

## Bất biến

- WP-01.16: mọi action D17..D22 có bản Rust trong `WorkspaceService::answer_as` (đủ 40 action); mutation đi qua `ModelMirror::{dispatch, mutate}` (persist `ccm.workspace.{panes,last}` qua `ServiceIo::set_pref`, `UiEffects::workspace_changed`); `WorkspaceService::tick` (mỗi frame VM, từ `services/push.rs::publish`) nạp lại mirror, đồng bộ watch status, gõ `prefill` đang chờ, publish summary khi model có pane.
- Chỉ ngoại lệ core principle mới gõ vào pane (test `only_the_core_principle_exceptions_type_into_a_pane`): MCP `session.sendTo` (gõ, không Enter), `session.handBack`, `session.open` có prompt (gõ khi pane đã có terminal), Telegram `send` / `sendAll` / `keys` / `answer`, phone `ws.send` / `ws.keys` / `ws.reply` / `ws.menu`, Compact (cần status `idle`, test `a_busy_pane_receives_no_byte_from_compact`), `ws.handoff` / `ws.merge` (không Enter).

- WP-01.18: `RoutedWorkspace::phase()` = `max(PHASE, NATIVE_PHASE = P5)` khi `core.is_native()` (đọc mỗi lần hỏi vì `attach` chạy sau khi dựng): vỏ native route cả 40 action `Native` tới `WorkspaceService`, `ready()` = service sống (link `Open` không còn xếp hàng chờ page); vỏ Tauri (`ShellKind::Page`) giữ P4: chỉ `owner.notify`, `file.editors`, `run.app`, `run.status`, `run.log` route `Native`, 35 action còn lại tới page.
- Bản Tauri (`ShellKind::Page`) không tạo `WorkspaceService`: không giữ log run thứ 2 trong bộ nhớ.
- Service chỉ giữ `Weak<HostCore>` (qua `HostIo`), `strong_count == 1` sau `shutdown`.
- Không gõ phím vào pane ở WP này; `crossProject` của `who_is_editing` (agentTouches) chưa có, `lastError` chưa đọc crash block (`runCrash.ts`).
- WP-08.P5.5 / P5.6 host: `Pane life` của service (`workspace/service/pane_life.rs`, `PaneTap`, `mcp_facts`), xem `host-core-pane-life.md`; client typed layouts / restore / cmdhist xem `ui-api-workspace.md`.
