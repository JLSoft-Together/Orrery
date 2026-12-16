# _meta: thay đổi gần đây

Mỗi dòng 1-2 câu: gì, rồi file / symbol chính. Lịch sử trước v110: `archive/_meta-pre-v110.md`; 10/11 đến 21/11: `archive/_meta-v110-v114.md`, 23/11 đến 02/12: `archive/_meta-v111-v117.md` (đường dẫn trong đó có thể đã chết: collector, desktop, web components / lib / stores cũ); 12/2026 cũ: `archive/_meta-2026-12.md`.

- 2026-12-16 NATIVE-TOASTS: win `app/toasts*.rs` + mac `CoreToasts` / `CoreToastCard` / FFI `toast_dismiss|hold|act` nhận `ccm:toasts` của lõi; xem `native-toasts.md`
- 2026-12-16 WP-08.P4.2: core-vm `derive::rail_ui/*` (collapse, tools, text, select, drag, view, reorder, project, snooze), `rail_menu`, `pane_menu::canonical_menu`; golden 9 target 87 case; xem `core-vm-p4.md`
- 2026-12-16 WP-01.15b: host-core `services/{ci,checkpoints,away,resources,auto}`, `crash`, `bug_report/nudge`, `links` native focus; `core-serve` `Sampling::set_hidden`; xem `host-core-services.md`
- 2026-12-16 WP-01.19: `services/answer.rs` `send_text` chung Inbox + notification, `facade::{notice_reply, inbox_send_text}`; bỏ `VmHandle::reply_bytes`
- 2026-12-16 WP-08.P11.1: core-vm `disk/*`, `history/*`, `resources/{dev_tools,dev_url,dev_server}`; golden 12 target; xem `core-vm-p11.md`
- 2026-12-16 TOAST-WIRE: `facade::{toast_*, notice_action}`, `services/actions.rs` (sink mặc định), win `Notification.actions`; layer-rules FACADE thêm 5 hàm
- 2026-12-16 WP-02.12: core-vm `search/{fuzzy,palette,next}.rs`; golden 3 target 81 case (21 tiếng Việt); xem `core-vm-search.md`
- 2026-12-16 WP-08.P7.3: core-vm `worktree/{flow,checklist,checkpoints}.rs`, `diff_comments/{model,prompt}.rs`; golden 5 target 69 case + 10 diff thật; xem `core-vm-git.md`
- 2026-12-16 WP-01.16: host-core `workspace/service/{acts,telegram,agent_calls,phone,summary,checklist,agent_status,extras,text}.rs`, `ModelMirror::dispatch` + persist, `ServiceIo` thêm 14 hàm, `tick` từ `services/push.rs`; xem `host-core-workspace.md`
- 2026-12-16 WP-01.18: `RoutedWorkspace::phase()` native = P5 (40 action `Native`, `ready()` = service), Tauri giữ P4; test headless / core / links cập nhật
- 2026-12-16 MC-H3: `scripts/dist-tauri.mjs` `phoneBackend` / `phoneLayout` (flutter mặc định, `--compose` hoặc `ORRERY_PHONE_BUILD=compose` build `apps/android` bằng gradlew assembleRelease), `remote-apk.mjs --dry`, job `android` trong `test.yml`
- 2026-12-16 WP-08.P8.2: core-vm `prompts/`, `chat/{model,markdown,inline,view,target,commit}.rs`, `secret/`, `deepseek/{gate,status_cache}.rs` (palette đã có ở `search/`); golden 12 target 108 case + 12 unit; xem `core-vm-p8.md`
- 2026-12-16 WP-02.3: `ui-api` `prompts/`, `restore.rs`, `local/` (16 kênh `LOCAL` của `host_core::ipc`), `cmdhist-remove`; `ui-api` phụ thuộc `host-core`; contract 29 kênh, legacy 165 -> 148; xem `ui-api-p3.md`
- 2026-12-16 WP-02.20: core-vm `workspace/{stage_list,focus,overview,head_actions,pane_state,drop_compass,explorer_pin,templates,launch,tab_menu,keys}.rs`, `file_links/hover.rs`, `checks.rs`; golden 13 target 135 case + 5 unit; xem `core-vm-workspace-p54.md`
- 2026-12-16 WP-08.P4.17: core-vm `derive/rail_tree/{mod,fold}.rs` (cây machine > project > worktree > session, fold lưu bền `ccm.rail.tree`, migrate `railGroup` + `railCollapsed`, app pages); 7 unit; xem `core-vm-rail-tree.md`
- 2026-12-16 WP-08.P4.20: core-vm `derive/statusbar.rs` (model status bar: quota, RAM, terminal, port, máy, update; ẩn ô khi thiếu dữ liệu, stale theo nguồn); 4 unit; xem `core-vm-rail-tree.md`
- 2026-12-16 WP-08.P7.17: core-vm `diff_comments/notes_prompt.rs` (ghi chú theo dòng, `NotesStore` theo checkpoint, prompt mask secret max 8000, `prefill_plan` không submit), `prompts::insert::refusal_of` tách ra dùng chung; 7 unit; xem `core-vm-git.md`
- 2026-12-16 HC-GAPS: `TermBoard::{tail, shell_exit}` + `HostIo` thật; `monitor/{tree_feed,status_feed}.rs` dựng `RailTreeInput` / `StatusBarInput`, `VmFrame.{tree, status_bar}`, pref `ccm.rail.tree` + migrate; xem `host-core-vm.md`
- 2026-12-16 WP-08.P5.4 + WP-02.20b: core-vm `workspace/{projects,project_sets,pane_menus,tab_strip,drag,drag_types}.rs` + `store/requests.rs` (switcher, sets, menu pane, drag state machine, insert_into, launch_shell_with); 5 golden target 37 case + 15 unit; xem `core-vm-workspace-p54.md`
- 2026-12-16 WP-09.2: golden `golden.lock` + `CHANGES.tsv`, `golden-export.mjs --diff / --accept / --bless`, `scripts/lib/golden-lock.mjs`, test Rust `golden_lock` + bin `golden-bless` (feature `bless`), `golden_fns/{runner,lock,bless}.rs`; xem `core-vm.md`
- 2026-12-16 WP-08.P5.2 + Compact: core-vm `workspace/store/extras.rs` (search / touch / recent_tabs / last_projects / telegram_*), `workspace/compact.rs` + `store/compact_flow.rs` (máy trạng thái Compact thuần, auto Enter, timeout 10 phút); golden `compact_handoff` + 19 unit; xem `core-vm-workspace-p54.md`
- 2026-12-16 HC-WIRE2: host-core `service/{compact,compact_text,handoff_merge,phone_ops}.rs` (Compact end-to-end + `ws.handoff` / `ws.merge`), ffi-swift `FrameDto.{tree,status_bar}` (`vm_tree_dto.rs`) + Swift `CoreTree.swift`; xem `host-core-workspace.md`, `host-core-vm.md`
- 2026-12-16 WP-09.13: `scripts/qa-native-map.{json,mjs}` (`planNative`) nối `qa-fast.mjs`: golden `--check`, arch, `swift test --filter`, gradle `-Porrery.skipRust=true`, `cargo test apps/win`; cờ `--no-native`, `--platform`; xem `lookup-native.md`
- 2026-12-16 WP-09.16: `scripts/instance-matrix.mjs` (ma trận instance G3 / G5 / G6+, `--dry`, `--scan` D12 `no_abs_exe_path_in_external_config`) + test; xem `core-instance.md`
- 2026-12-16 WP-08.P5.6: core-vm `workspace/pane_life.rs` (PtyEvent -> on_pty_event, start / restart / reconnect, kill_plan, reload_mcp), `pane_state.rs` (+ BootClock, mcp_missing, plan_refit); xem `core-vm-workspace-p56.md`
- 2026-12-16 WP-08.P5.3: core-vm `workspace/{close_flow,layouts,restore}.rs` (CloseStep, FileSaver, UndoFlow, capture_layout, RestorePicker, startup_plan) + golden `layouts`; xem `core-vm-workspace-p56.md`
- 2026-12-16 WP-08.P5.5: `ui-api/src/workspace/{link,layouts,restore,history}.rs` (client typed, `ui-api` + `core-vm` / `core-prefs`) + test MCP native / không gõ khi chưa thao tác; xem `ui-api-workspace.md`
- 2026-12-16 WP-08.P5.6 host: `host-core` `workspace/service/pane_life.rs` (`pty_event_of`, `PaneTap`, `mcp_facts`, `LifeTap` ở `term_hub.rs`, façade `pane_tap`) + `core-desk` `Registry::mcp_state`; xem `host-core-pane-life.md`
- 2026-12-16 WP-05.3: win `boot/{crash,log,fatal,mod}.rs` (panic hook crash-<ts>.txt + shell.log + abort, log [win], preflight cổng MessageBoxW, `boot::run`), `tests/boot.rs`; xem `win.md`
- 2026-12-16 WP-04.7: `ui-base/i18n/extra/*.json` 85 khoá `host.*`; `host-core` `strings.rs` + `text/desk.rs` gọi Catalog (dep `ui-base`); `ffi-swift/src/i18n.rs` `i18n_t`; mac `HostL10n` + `InfoPlist.strings`; xem `
- 2026-12-16 WP-05.5: win `host/{bridge,extras,filters}.rs` (WinUi, WinEffects, UiCall dời từ `app/host_*`; `filters` lọc đuôi Pick / SaveAs; `ask` debug_assert ngoài UI thread), `tests/host_ui.rs`; xem `win-host.md`
