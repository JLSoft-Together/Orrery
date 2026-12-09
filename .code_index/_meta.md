# _meta: thay đổi gần đây

Mỗi dòng 1-2 câu: gì, rồi file / symbol chính. Lịch sử trước v110: `archive/_meta-pre-v110.md`; 10/11 đến 21/11: `archive/_meta-v110-v114.md` (đường dẫn trong đó có thể đã chết: collector, desktop, web components / lib / stores cũ).

- 2026-11-23 WP-111f: PR, CI, Merge PR trong Git Log (`apps/web/src/features/git/components/PrPanel.vue`, `lib/prView.ts`, `composables/useCiEvents.ts`, `stores/ci.ts`); `CiWatch::stop` gọi khi desk đóng (`core-desk/src/github/mod.rs`).
- 2026-11-23 WP-112e: tray danh sách chờ bạn (`apps/shell/src/tray_waiting.rs`, `apps/web/src/features/notify/trayWaiting.ts`) + thông báo theo project (`features/notify/projectLevel.ts`, `railMenu.ts`)
- 2026-11-23 WP-111e: checklist trước merge + MCP `todo_*` (`apps/core/crates/core-desk/src/preview/checklist.rs`, `mcp/t_todo.rs`, `apps/web/src/features/git/components/WorktreeChecklist.vue`), xoá nhánh sau squash (`apps/shell/src/worktree.rs`).
- 2026-11-23 WP-111d: worktree tự setup và tự dọn (`apps/core/crates/core-desk/src/preview/wtconfig.rs`, `apps/web/src/features/git/lib/worktreeFlow.ts`, `components/WorktreeCleanup.vue`, `lib/askCleanup.ts`).
- 2026-11-23 WP-112i: lịch sử log Run + so sánh (`apps/core/crates/core-desk/src/run/history.rs`, `apps/web/src/features/run/components/RunHistoryDialog.vue`, `lib/runHistory.ts`)
- 2026-11-23 WP-112b: footer chỉ chip cần chú ý + popover `...` (`apps/web/src/features/workspace/lib/footerChips.ts::planFooterChips`, `components/WorkspaceFooter.vue`); Quick Setup bỏ modal, thành checklist trong Settings General + chip footer (`apps/web/src/features/settings/lib/setupChecklist.ts`, `components/SetupChecklist.vue`); tour workspace chờ pane đầu.
- 2026-11-23 WP-112j: gửi đoạn code đang chọn cho agent (`apps/web/src/features/files/lib/sendSelection.ts`, `CodeEditor.vue`, `FilePane.vue`).
- 2026-11-23 v111 G1 Rust: PR + CI + theo dõi CI (`apps/core/crates/core-desk/src/github/ipc.rs`, `pulls.rs`, `ci.rs`, `ci_watch.rs`), kênh `ccm:gh-pr` / `ccm:gh-ci`, event `ccm:gh-event` `ci.done`, push xong tự watch (`apps/core/crates/core-desk/src/preview/ipc_git.rs`), Telegram `desk:tg-ci` (`apps/core/crates/core-desk/src/telegram/ci.rs`).
- 2026-11-23 v111 W1: shell in dev server URL thì tự mở Browser pane split phải 1 lần / tab + chip trên header (`apps/web/src/features/workspace/lib/devServerUrl.ts`).
- 2026-11-22 v110 rà index: sửa cột Vai trò `core-desk-mcp.md` (`t_files.rs`, `device_screenshot` ở `t_run.rs`), `core-disk.md`, `core-serve.md`, `core-desk-telegram.md`; path web cũ trong `docs/*.md` + `bug_pool/` đổi theo `git mv`.
- 2026-11-22 v110 P4: index mới (`.code_index/lookup.md` + 1 file mỗi module, tối đa 8 KB), `CLAUDE.md` gọn, tài liệu dài sang `docs/features-history.md`, `docs/core-principle.md`, `docs/env.md`, `docs/visual-style.md`; kiểm bằng `scripts/index-check.mjs`; log E2E `shell.log` trong `apps/shell/e2e/cdp.cjs`.
- 2026-11-22 v110 P3: `apps/web/src` chia `core/` + `app/` + `features/<feature>/` (alias `@core`, `@features`), luật `apps/web/src/importRules.test.ts`, codemod `scripts/web-move.mjs`; còn feature -> app 44 cạnh (chủ yếu `app/stores/connection.ts`).
- 2026-11-22 v110 P2: Office tách `apps/web/src/features/office/` lazy, event qua `apps/web/src/core/stores/connectionEvents.ts`, i18n Office nạp khi mở.
- 2026-11-22 v110 P1: xoá Electron (thư mục desktop cũ) + collector Node (thư mục collector cũ); E2E sang `apps/shell/e2e/`, version `apps/shell/package.json`, shim nguồn `apps/shell/shim/preload.ts`, `npm run dev` = `orrery-core serve --dev` + Vite.
- 2026-11-22 v110 P0.5: parity Rust cho mở / focus ngoài app (`apps/core/crates/core-monitor/src/native/mod.rs`), macOS PATH login shell + menu + Move to Applications (`apps/shell/src/mac_env.rs`, `mac_menu.rs`, `mac_move.rs`), Dock bounce + toast nút (`apps/shell/src/attention.rs`, `menu_toast.rs`); macOS chưa compile trên Mac.
- 2026-11-23 v111 WP-112f: rail có ô lọc session thật + menu Nhóm + popover lọc khi thu gọn (`apps/web/src/features/next/components/rail/LiveRail.vue`).
- 2026-11-23: restore sau minimize trả webview chính về đúng client (`apps/shell/src/window.rs::minimized_size` → `Fit::Fill`), E2E `apps/shell/e2e/window-restore.cjs`.
- 2026-11-23 v111 G4: chip commit -> session trong Git Log, lượt sửa file lấy từ transcript lưu `CCM_DATA_DIR/edits/<hash>.jsonl` (30 ngày, max 5 MB), op `commits` / `seek` trên `ccm:chat` (`apps/core/crates/core-transcript/src/chat/edits.rs`, `apps/web/src/features/chat/ChatDialog.vue`).
- 2026-11-23 v111 S1: xuất session ra Markdown, op `export` trên `ccm:chat` (`apps/core/crates/core-transcript/src/chat/export.rs`, `apps/web/src/features/chat/ChatExportMenu.vue`).
- 2026-11-23: terminal không refit khi cửa sổ minimize (`apps/web/src/features/workspace/lib/splitLayout.ts::viewportFits`).
- 2026-11-23: Sương kính bỏ blur, luôn panel đặc (`apps/web/src/features/next/stores/uiGen.ts`).
- 2026-11-23 v112d: Launcher Enter mở dòng gần nhất, mẫu khởi chạy (model, permission, effort, prompt đầu), agent mặc định theo project; presets.rs whitelist cờ.
- 2026-11-23 v112g: Git Stash (list/Stash/Apply/Pop/Drop) + Hoàn tác commit cuối kèm Commit lại; `preview/stash.rs`, `StashMenu.vue`, `StashDialog.vue`.
- 2026-11-23 v112h: lịch sử lệnh shell theo project (`cmdhist.rs`, Ctrl+R) + mốc terminal (Ctrl+Alt+M / Up / Down, tự động lệnh lỗi và server ready); chip dev server ẩn khi lệnh in URL kết thúc.
- 2026-12-02 v115 bỏ tab Quỹ đạo: Monitor = Board (+ Office khi bật); chip subagent trên BoardCard và menu 'Xem cây agent' mở cây agent (ui.openSessionTab), nút Quay lại + Esc; xoá Orbit*/starMap/orbitRings/orbitFocus/WaitingStrip; `MonitorMode` = board|office.
- 2026-12-02 v115 U4: icon tray 4 trạng thái + tooltip đếm (`tray_state.rs`, `tray_icons.rs`).
- 2026-12-02 v115 U1/U2: Board gọn (chip 40 ký tự, meter 3px, pill cây agent, cột Cần bạn chỉ viền), focus về thẻ khi thoát cây (`useBoardFocusReturn`).
- 2026-12-02 v115 U3: Ctrl+Tab = tổng quan pane (cards 3 dòng cuối terminal, chip trạng thái, lọc, Tab/mũi tên/Enter/Esc); `wsMru` giữ nguyên phím, thay MruSwitcher.
- 2026-12-02 v115: màn trống có minh hoạ (`core/components/illustrations/*`, `EmptyState` slot `art`); chip thanh bên hiện tool đang chạy (`next/lib/rowText.ts::chipHead`); xem trước file khi rê link terminal (`files/lib/hoverPreview.ts`, `workspace/components/FileHoverPreview.vue`).
- v117-WP-4: LaunchPicker Last used + menu ... (LaunchRecentRow), ô tên (LaunchNameField, lib/sessionName, pendingName), Fork session (spawn `fork`/`name` -> presets.rs agent_command; lib/forkSession, store forkSession, composable useForkMenu; menu Board/rail/History).
- 2026-12-07 v117-WP-10: N3 issue -> worktree + pane (github/issues.rs, IssueOpenDialog), N5 dọn worktree (preview/wt_sweep.rs, WorktreeSweepDialog).
- 2026-12-08 v118-WP-0: tách WorkspaceView / TermPane (composables/view, composables/term, components/view, components/term, PaneControls); scene workspace-12*, perf/workspace-mount.mjs.
- 2026-12-08 v118-WP-1: sửa nhỏ header pane: chữ trạng thái luôn hiện, khung vàng + dòng hỏi (term/PaneAsk), chip +N -M bấm mở turn, menu chung `workspace/lib/paneMenu.ts::canonicalMenu` (tabMenu, rowMenu, paneContextMenu), nút ... RailRow / BoardCard / tab; scene pane-header-states.
- 2026-12-08 v118-WP-3: Workspace hướng B, chế độ stage (`workspace/lib/stage.ts`, `lib/stageList.ts`, `stores/stage.ts`, `components/stage/*`), `useCanvasLayout.tabBoxes` theo stage; scene ws-stage-*.
- 2026-12-09 keychain 1 item: `apps/shell/src/secret_store.rs` gộp secret vault + remote vào `orrery-secrets`, migration item cũ, Electron key đọc max 1 lần (shell.md).
2026-12-09 WP-01.0: thêm crate host-core (khung trait) + layer-rules, module host-core.md
WP-02.1: crate ui-api (UiError, FromArgs, Legacy, Registry, 2 kênh cmdhist typed), module ui-api.md
WP-02.4: 9 kênh P4 typed (agent_status, bridge, claude_hooks), ResourceReport ở core-store
- 2026-12-09 chip CLI chỉ báo khi cũ hơn bản verify: `core/lib/version.ts::isOlderVersion` (web-core, web-next).
