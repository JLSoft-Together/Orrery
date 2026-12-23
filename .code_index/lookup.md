# lookup: việc -> chỗ bắt đầu

Đọc trước mọi task, rồi mở 1-2 module được trỏ tới. Path tính từ gốc repo. Kiểm: `node scripts/index-check.mjs`.

## Vỏ, kênh, giao thức

| Việc | Bắt đầu ở |
|---|---|
| Thêm kênh `ccm:*` | `apps/core/crates/host-core/src/ipc/mod.rs::dispatch`, `apps/core/crates/core-desk/src/lib.rs::Desk::standard` |
| Message WS client -> server / event server -> client | `packages/shared/src/types.ts::ClientMessage` / `::MonitorEvent`, `apps/core/crates/core-serve/src/dispatch.rs` |
| Thêm tool MCP `orrery` | `apps/core/crates/core-desk/src/mcp/tools.json`, handler `mcp/t_*.rs` (vd `t_todo.rs`), `apps/core/crates/host-core/src/mcp.rs::WorkspaceBridge` |
| Deep link, cửa sổ chính, thu nhỏ | `apps/core/crates/host-core/src/links.rs::handle`, `apps/win/src/window/bounds.rs` |
| Env / cổng / app key | `apps/core/crates/core-serve/src/config.rs::ServeConfig`, `apps/core/crates/host-core/src/config.rs::ShellConfig`, `docs/env.md` |
| Keychain, vault | `apps/core/crates/host-core/src/vault.rs`, `keychain.rs` (mac), `apps/core/crates/core-desk/src/keychain.rs` |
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
| Lịch sử lệnh (Ctrl+R web, Cmd+Shift+H mac), mốc terminal | `apps/core/crates/core-desk/src/cmdhist.rs`, `features/workspace/lib/cmdHistory.ts`, `lib/termBookmarks.ts`; mac: `mac-cmdhist.md` |
| Nhận diện session, transcript, usage | `apps/core/crates/core-monitor/src/monitor/reconcile.rs`, `core-transcript/src/tracker/mod.rs`, `core-monitor/src/usage.rs` |
| Quy tắc toast (waiting, done, stuck) | `apps/core/crates/core-toast/src/toaster/observe.rs::observe` |
| Mac: cảnh báo stuck / loop / context / limit, lệnh shell xong, ngân sách | `apps/core/crates/host-core/src/services/agent_alert.rs`, `apps/mac/Sources/Router/AppModel+Alerts.swift`; `mac-alerts.md` |
| Tray: danh sách chờ bạn, icon theo trạng thái | `apps/core/crates/host-core/src/tray_waiting.rs`, `tray_state.rs`, `features/notify/trayWaiting.ts` |
| Thông báo theo mức project | `features/notify/projectLevel.ts`, `stores/projectNotify.ts` |
| Mask secret, process table | `apps/core/crates/core-transcript/src/mask.rs`, `apps/core/crates/core-procs/src/lib.rs` |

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
| Agent trên máy Android (tap, UI tree, frame, clipboard), build dex | `apps/core/crates/core-adb/src/blocking.rs::AgentPool`, `core-adb.md` |
| Tool MCP `device_*`, channel `ccm:dev-input`, công tắc cho agent chạm / gõ | `apps/core/crates/core-desk/src/devices/agent/mod.rs::AgentService`, `core-desk-device-agent.md` |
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
| App mac | `.code_index/mac.md`, `mac-kit.md`, `mac-core.md`, `mac-views.md`, `mac-tools.md`; `mac-agent-tools.md` (ghi chú, quyền, extension, hook, MCP, handoff, chip chờ limit, prompt trùng); `mac-settings-setup.md` (account, Telegram, ghép điện thoại, push, link chia sẻ, relay, gửi APK, khôi phục backup, báo lỗi, quyền thư mục, bridge statusline / hooks); push / stash / lịch sử file: `mac-git-write.md`; checkpoint / blame / so ảnh: `mac-git-checkpoint.md`; PR / CI / issue / worktree: `mac-git-remote.md`; Disk: `mac-disk.md`; Run M5 (config, build, release, cài APK): `mac-run.md` |
| App mac bản phát hành: danh tính Dev / Real, sao lưu lần đầu, nhập cài đặt 4.1, bridge | `apps/mac/Sources/AppShell/AppController+FirstRun.swift`, `OrreryBridge/CoreEnv.swift` (`mac-first-run.md`) |
| Gate nhanh theo diff | `scripts/qa-fast.mjs` (`npm run qa`), map `E2E_MAP` trong file đó |
| Gate điện thoại, fixture giả | `scripts/qa-remote.mjs`, `scripts/demo-fixture.mjs` |
| Nguồn dữ liệu, ngoại lệ đã duyệt | `docs/claude-code-integration.md`, `docs/codex-integration.md`, `docs/core-principle.md` |
Native UI: `lookup-native.md` (app mac: `lookup-native-mac.md`, app win Orca: `lookup-native-win.md`).
