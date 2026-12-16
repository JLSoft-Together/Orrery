# lookup: việc -> chỗ bắt đầu

Đọc trước mọi task, rồi mở 1-2 module được trỏ tới. Path tính từ gốc repo, web tính từ `apps/web/src/`. Kiểm: `node scripts/index-check.mjs`.

## Vỏ, kênh, giao thức

| Việc | Bắt đầu ở |
|---|---|
| Thêm kênh `ccm:*` từ trang | `apps/shell/src/ccm.rs::ccm` -> `apps/core/crates/host-core/src/ipc/mod.rs::dispatch`; type `core/lib/desktop.ts`; shim `scripts/gen-desk-shim.mjs` |
| Message WS client -> server / event server -> client | `packages/shared/src/types.ts::ClientMessage` / `::MonitorEvent`, `apps/core/crates/core-serve/src/dispatch.rs` |
| Thêm tool MCP `orrery` | `apps/core/crates/core-desk/src/mcp/tools.json`, handler `mcp/t_*.rs` (vd `t_todo.rs`), `apps/core/crates/host-core/src/mcp.rs::WorkspaceBridge` |
| Deep link, cửa sổ chính, thu nhỏ | `apps/core/crates/host-core/src/links.rs::handle`, `apps/shell/src/window.rs::create_main`, `window.rs::minimized_size` |
| Env / cổng / app key | `apps/core/crates/core-serve/src/config.rs::ServeConfig`, `apps/core/crates/host-core/src/config.rs::ShellConfig`, `docs/env.md` |
| Child webview Browser pane, keychain | `apps/shell/src/guest.rs`, `apps/core/crates/host-core/src/vault.rs`, `apps/core/crates/core-desk/src/keychain.rs` |
| Cập nhật app, updater native, đóng gói | `host-core/src/update.rs` + `update/*` (`host-core-update.md`), `scripts/dist-native.mjs` |

## Terminal, quan sát, toast, tray

| Việc | Bắt đầu ở |
|---|---|
| Spawn pane terminal | `apps/core/crates/host-core/src/pty/host.rs`, `agent_env/presets.rs`, `apps/core/crates/core-pty/src/hub/spawn.rs` |
| Viewer / owner input, claim | `apps/core/crates/core-pty/src/hub/viewers.rs` |
| Lệnh shell xong, lỗi (OSC 633) | `apps/core/crates/core-pty/src/marks.rs::OscScanner`, `features/shellDone/useShellDone.ts` |
| Tổng quan pane Ctrl+Tab | `features/workspace/composables/usePaneOverview.ts`, `lib/paneOverview.ts`, `components/PaneOverview.vue` |
| Panel Hoạt động (timeline sự kiện) | `features/activity/stores/feed.ts` |
| Dev server URL -> preview, chip header | `features/workspace/lib/devServerUrl.ts`, `lib/devChipGate.ts` |
| Lịch sử lệnh (Ctrl+R), mốc terminal | `apps/core/crates/core-desk/src/cmdhist.rs`, `features/workspace/lib/cmdHistory.ts`, `lib/termBookmarks.ts` |
| Nhận diện session, transcript, usage | `apps/core/crates/core-monitor/src/monitor/reconcile.rs`, `core-transcript/src/tracker/mod.rs`, `core-monitor/src/usage.rs` |
| Quy tắc toast (waiting, done, stuck) | `apps/core/crates/core-toast/src/toaster/observe.rs::observe` |
| Tray: danh sách chờ bạn, icon theo trạng thái | `apps/core/crates/host-core/src/tray_waiting.rs`, `tray_state.rs`, `features/notify/trayWaiting.ts` |
| Thông báo theo mức project | `features/notify/projectLevel.ts`, `stores/projectNotify.ts` |
| Mask secret, process table | `apps/core/crates/core-transcript/src/mask.rs`, `apps/core/crates/core-procs/src/lib.rs` |

## Web

| Việc | Bắt đầu ở |
|---|---|
| State pane / tab / split | `features/workspace/stores/workspace.ts::useWorkspaceStore` |
| Terminal pane (xterm) | `features/workspace/components/TermPane.vue`, `composables/term/usePtySession.ts`, `lib/ptyClient.ts` |
| Footer chip, checklist cài đặt | `features/workspace/lib/footerChips.ts::planFooterChips`, `features/settings/lib/setupChecklist.ts` |
| Header pane, tín hiệu tab | `features/workspace/lib/paneHeadActions.ts`, `lib/tabSignals.ts` |
| Stage (danh sách agent, 1-2 pane) | `features/workspace/stores/stage.ts`, `lib/stage.ts`, `lib/stageList.ts`, `components/stage/StageList.vue` |
| Launcher, mẫu khởi chạy | `features/workspace/lib/launchTemplates.ts`, `components/LaunchPicker.vue` |
| Pick phần tử preview | `core/lib/preview.ts`, `features/agent-tools/lib/elementCrop.ts` |
| Gửi đoạn code đang chọn cho agent | `features/files/lib/sendSelection.ts`, `components/CodeEditor.vue` |
| Rail lọc session, menu Nhóm | `features/next/components/rail/LiveRail.vue`, `features/next/lib/railLive.ts` |
| Empty state | `core/components/EmptyState.vue` |
| Kết nối WS, event, Settings | `app/stores/connection.ts::useConnectionStore`, `core/stores/settings.ts`, `features/settings/components/index.ts` |
| Theme, token màu / shape | `core/lib/themes.ts::startTheme`, `style.css`, `themes.css` |
| Chuỗi i18n | `i18n/en.ts`, `i18n/vi.ts` (hoặc `i18n/` của feature) |
| Menu Claude / Codex trên terminal | `features/click-menu/lib/termMenu.ts::parseTermMenu` |
| Ctrl+K, Agent Map, UI next | `features/palette/components/CommandPalette.vue`, `features/map/components/AgentMap.vue`, `features/next/components/NextShell.vue` |
| Timeline subagent (G9), bảng Pipeline (G8) | `features/map/lib/subTimeline.ts`, `features/pipeline/lib/pipelineBoard.ts` |
| Dời file web, sửa import | `scripts/web-move.mjs`; luật tầng `importRules.test.ts` |

## Git, PR, worktree, chat

| Việc | Bắt đầu ở |
|---|---|
| Diff / Changes / Git Log | `features/git/components/ChangesPane.vue`, `features/git/components/log/LogPane.vue` |
| Git: changes, log, commit, branch | `apps/core/crates/core-desk/src/preview/ipc_git.rs`; gate `preview/gate.rs`; chặn token `preview/secrets.rs::scan_staged` |
| PR / CI / merge trong Git Log | `core-desk/src/github/` (`ipc.rs`, `pulls.rs`, `ci_watch.rs`, `api.rs`); `features/git/components/PrPanel.vue`, `lib/prView.ts`, `stores/ci.ts` |
| CI xong gửi Telegram | `apps/core/crates/core-desk/src/telegram/ci.rs` |
| Stash, hoàn tác commit cuối | `core-desk/src/preview/stash.rs`, `features/git/lib/stash.ts`, `components/StashDialog.vue`, `log/StashMenu.vue` |
| Worktree setup, dọn sau merge | `core-desk/src/preview/wtconfig.rs`, `features/git/lib/worktreeFlow.ts::cleanupWorktree`, `lib/askCleanup.ts` |
| Mở issue GitHub, dọn worktree hàng loạt | `core-desk/src/github/issues.rs` (`ccm:gh-issues`), `preview/wt_sweep.rs` (`ccm:wt-sweep`); `features/git/components/IssueOpenDialog.vue`, `WorktreeSweepDialog.vue`, `GitToolsHost.vue`, `stores/gitTools.ts` |
| Checklist trước merge, todo MCP | `core-desk/src/preview/checklist.rs`, `mcp/t_todo.rs`, `features/git/components/WorktreeChecklist.vue`, `lib/checklist.ts::runCheck` |
| Commit -> session (chip Git Log) | `features/chat/commitSessions.ts`, `features/chat/CommitChips.vue`, `core-transcript/src/chat/edits.rs` |
| Xuất session ra Markdown | `core-transcript/src/chat/export.rs::export`, `features/chat/export.ts::runExport`, `ChatExportMenu.vue` |

## Desk (Rust) theo miền

| Việc | Bắt đầu ở |
|---|---|
| Run Android / Flutter, lịch sử Run, kiểm APK/AAB build | `core-desk/src/run/manager.rs`, `run/history.rs::RunHistory`, `features/run/components/RunHistoryDialog.vue`, `build_check/` |
| XML Layout preview | `core-desk/src/layout/daemon.rs`, `apps/layout-daemon/README.md` |
| adb / thiết bị | `core-desk/src/devices/manager.rs::DeviceManager` |
| Telegram nhận lệnh | `core-desk/src/telegram/inbound.rs` |
| Quét ổ, index, xoá an toàn (Disk) | `core-disk/src/walk/mod.rs`, `host-core/src/disk/guard.rs` |

## Remote điện thoại

| Việc | Bắt đầu ở |
|---|---|
| Gateway desktop, push | `apps/core/crates/host-core/src/remote/mod.rs`, `remote/push.rs`, `remote/webpush.rs` |
| Giao thức Noise | `apps/core/crates/core-remote-proto/src/lib.rs` |
| PWA, relay, app Flutter | `apps/pwa/src/remote/session.ts`, `apps/relay/src/room.ts`, `apps/mobile/.code_index/mobile.md` |

## Test, QA, tài liệu

| Việc | Bắt đầu ở |
|---|---|
| App mac | `.code_index/mac.md`, `mac-kit.md`, `mac-core.md`, `mac-views.md`, `mac-tools.md` |
| Gate nhanh theo diff | `scripts/qa-fast.mjs` (`npm run qa`), map `E2E_MAP` trong file đó |
| Thêm / chạy E2E | `apps/shell/e2e/cdp.cjs` (hạ tầng), `apps/shell/e2e/run.cjs` (chạy hết) |
| Gate điện thoại, fixture giả | `scripts/qa-remote.mjs`, `scripts/demo-fixture.mjs` |
| Nguồn dữ liệu, ngoại lệ đã duyệt | `docs/claude-code-integration.md`, `docs/codex-integration.md`, `docs/core-principle.md` |
Native UI: `lookup-native.md`.
