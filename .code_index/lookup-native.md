# lookup-native: việc -> chỗ bắt đầu (native UI, plan `.planning/native-ui/`)

Path tính từ gốc repo. Chi tiết từng crate ở file module cùng tên.

| Việc | Bắt đầu ở |
|---|---|
| E2E bridge (giao thức, server WS loopback) | `apps/core/crates/e2e-proto/src/lib.rs`, `apps/core/crates/e2e-host/src/lib.rs` |
| E2E adapter mac (AX tree, event, chụp, metrics, 5 lệnh chung, FFI `e2e_start`) | `apps/mac/Sources/E2EBridge/E2ERouter.swift`, `E2ETree.swift`, `E2EUI.swift`, `apps/core/crates/ffi-swift/src/e2e.rs` (`mac-e2e.md`) |
| E2E runner Node, stub app, perf | `apps/e2e-native/run.mjs`, `apps/e2e-native/lib/client.mjs`, `apps/e2e-native/lib/stub.mjs::startStub`, `apps/e2e-native/perf/` |
| `qa` native: map file đổi -> cargo / swift / gradle / golden / arch | `scripts/qa-native-map.json` (bảng), `scripts/qa-native-map.mjs::planNative`, nối ở `scripts/qa-fast.mjs` (`--no-native`, `--platform=`); test `qa-native-map.test.mjs` |
| Danh tính kênh (`Channel`), autostart (LaunchAgent / Run value), version chung, kiểm đường dẫn exe ngoài `ccm/` | `apps/core/crates/host-core/src/{channel,autostart}.rs`, `scripts/version.mjs`, `scripts/external-paths-check.mjs`, `apps/mac/project.yml` (`host-core-identity.md`) |
| Ma trận single instance chéo kênh, D12 quét exe tuyệt đối | `scripts/instance-matrix.mjs` (`buildMatrix`, `scanAbsExe`, `--dry`, `--scan`) |
| Chọn WP kế, luật tầng native, cổng G | `scripts/wp-next.mjs`, `scripts/native-arch-check.mjs`, `.planning/native-ui/EXECUTION.md` |
| Link terminal (file / URL / OSC 8), copy nối dòng wrap | `apps/core/crates/term-core/src/links/mod.rs`, `apps/core/crates/term-core/src/copy.rs` (`term-core-features.md`) |
| Quét lỗi terminal, tìm trong pane (huỷ, chia lát 2 ms) | `apps/core/crates/term-core/src/problems/mod.rs`, `apps/core/crates/term-core/src/search/mod.rs` (`term-core-features.md`) |
| Shell marks OSC 633, bookmark, lịch sử lệnh, prompt output cho agent | `apps/core/crates/term-core/src/marks/pane.rs::ShellMarks`, `apps/core/crates/term-core/src/bookmarks.rs`, `apps/core/crates/term-core/src/history.rs` (`term-core-marks.md`) |
| Kênh typed files / tools (desk) | `apps/core/crates/ui-api/src/files/mod.rs`, `apps/core/crates/ui-api/src/tools/mod.rs` (`ui-api.md`) |
| Kênh typed host-core (files_ipc, preview_ipc, chat, remote, disk shell) | `apps/core/crates/ui-api/src/hostcall.rs::call`, `apps/core/crates/ui-api/src/{shell_files,chat,remote,disk_host}/mod.rs` (`ui-api-host.md`) |
| Kênh typed git / GitHub / worktree | `apps/core/crates/ui-api/src/git/mod.rs`, `apps/core/crates/ui-api/src/worktree/mod.rs` (`ui-api-git.md`) |
| Khung app Windows GPUI, kit `ui/kit`, nguồn WS dev / fixture | `apps/win/src/window/main_win.rs`, `apps/win/src/ui/kit/mod.rs`, `apps/win/src/vm/source.rs` (`win.md`) |
| Monitor state thuần, seq gate, flush, pump trong process | `apps/core/crates/core-vm/src/state.rs::MonitorState::apply`, `apps/core/crates/core-vm/src/client.rs::Client`, `apps/core/crates/host-core/src/monitor/pump.rs::Pump` (`core-vm-feedback.md`) |
| Diff parse / blocks / split, commit graph view-model | `apps/core/crates/core-vm/src/diff/parse.rs::parse_unified_diff`, `apps/core/crates/core-vm/src/diff/split.rs::split_model`, `apps/core/crates/core-vm/src/graph.rs::extend_graph` (`core-vm-feedback.md`) |
| i18n chuỗi host (tray / menu / dialog), `HostL10n` mac | `apps/core/crates/host-core/src/{strings.rs,text/desk.rs}`, `ffi-swift/src/i18n.rs`, `apps/mac/Sources/OrreryUI/L10n/HostL10n.swift` (`host-core-i18n.md`, `mac-i18n.md`) |
| Launch Windows: template, Recent, account chip, cảnh báo limit, MRU và project defaults | `apps/win/src/features/launch/extras.rs::Extras`, `apps/win/src/features/launch/template_form.rs::FormState`, `apps/win/src/vm/launch_prefs.rs::MRU_MAX` (`win-launch.md`) |
| Menu Inbox Windows (Claude / Codex hỏi), trả lời theo sig | `apps/win/src/features/inbox/menu_board.rs::MenuBoard`, `apps/win/src/features/inbox/menu_ui.rs::sync_menus` (`win-inbox.md`) |
| Trả lời bằng chữ từ toast / Inbox (NTF11, chưa test) | `apps/win/src/os/reply.rs::submit`, `apps/core/crates/host-core/src/services/answer.rs::send_checked`, `apps/core/crates/host-core/src/term_hub/keys.rs::Typist::submit` (`win-inbox.md`, `host-core-answer.md`) |
| Đọc màn: ô nhập trống, nháp, menu (NTF11, chưa test) | `apps/core/crates/term-core/src/menu/state.rs::scan_screen`, `apps/core/crates/term-core/src/menu/composer.rs::holds_only` (`term-core-menu.md`) |
| Gộp / tách tab, menu hàng, kéo thả rail (RAIL15, chưa test) | `apps/win/src/features/workspace/regroup.rs::Layout::merge_sessions`, `apps/win/src/features/rail/dnd.rs::aim`, `apps/win/src/features/rail/menu.rs::menu_items` (`win-rail.md`) |
| Tiếp tục session đã kết thúc, hàng mở nhanh ở form launch (LCH7, chưa test) | `apps/win/src/features/launch/resume.rs::NewSession::resume_request`, `apps/win/src/features/launch/quick.rs::rows`, `apps/win/src/vm/launch.rs::resume_command` (`win-launch.md`) |
| Branch và lượt gần nhất trên thẻ board, Xem diff cặp (MON16, chưa test) | `apps/win/src/features/orbit/board_turn.rs::fetch_last_turn`, `apps/win/src/features/orbit/board_peek.rs::card_hover`, `apps/win/src/features/agent/turn.rs::TurnReviewSheet::for_pair` (`win-board-turn.md`) |
| Chọn chữ mức ký tự trong diff, Ctrl+C (DIFFSEL, chưa test) | `apps/win/src/ui/kit/diff_select.rs::DiffSel`, `apps/win/src/features/changes/text_sel.rs::plan_press` (`win-git.md`) |
| Git Log Windows, diff 2 cột + Options (LOG11, SPLIT6) | `apps/win/src/features/gitlog/view.rs::LogView`, `apps/win/src/ui/kit/split_diff.rs::SplitScroll`, `apps/win/src/features/changes/model_opts.rs::option_rows` (`win-git.md`) |
| Commit, amend, stash, abort, conflict Windows (GIT8) | `apps/win/src/vm/git_guard.rs`, `apps/win/src/vm/git_write.rs`, `apps/win/src/features/changes/commit.rs` (`win-git.md`) |
| Mở nhanh file, tìm chữ, TODO Windows (FIND6) | `apps/win/src/features/quickopen/view.rs::QuickOpenView`, `apps/win/src/features/files/explore.rs::ExplorePane` (`win-find.md`) |
| Kit Windows nhóm 1 (Button, Input, Textarea, Select, Toggle, Segmented, Chip, Tooltip, Dialog, Sheet, Popover, Menu, Toast, Banner, Empty), id E2E, audit gpui-component | `apps/win/src/ui/kit/{button,select,dialog,overlay,menu_model,toast}.rs`, `e2e.rs::e2e_id` (`native-win.md`) |
| Bridge E2E adapter GPUI (server WS `e2e-host`, registry `mark`, click / type / key / scroll, metrics, screenshot, `vm`, `answer`) | `apps/win/src/e2e/{bridge,exec,registry,mark,query,slices,probe}.rs` (`win-e2e.md`) |
| Tô cú pháp tree-sitter (17 ngôn ngữ, span tăng dần, ngưỡng FPN-011) | `apps/core/crates/core-syntax/src/lib.rs::highlight`, `engine.rs::Highlighter` (`core-syntax.md`) |
| Git Log mac: refs tree, toolbar nhánh, phím j k F7 | `apps/mac/Sources/FeatureGit/Log/{GitLogRefTree,GitLogRefsModel,GitLogRefsView,GitLogRefsToolbar,GitLogKeys}.swift`, `OrreryBridge/Git/GitBranchOps.swift`; chi tiết `mac-git-refs.md` |
