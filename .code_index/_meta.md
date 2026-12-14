# _meta: thay đổi gần đây

Mỗi dòng 1-2 câu: gì, rồi file / symbol chính. Lịch sử trước v110: `archive/_meta-pre-v110.md`; 10/11 đến 21/11: `archive/_meta-v110-v114.md`, 23/11 đến 02/12: `archive/_meta-v111-v117.md` (đường dẫn trong đó có thể đã chết: collector, desktop, web components / lib / stores cũ).

- 2026-12-07 v117-WP-10: N3 issue -> worktree + pane (github/issues.rs, IssueOpenDialog), N5 dọn worktree (preview/wt_sweep.rs, WorktreeSweepDialog).
- 2026-12-08 v118-WP-0: tách WorkspaceView / TermPane (composables/view, composables/term, components/view, components/term, PaneControls); scene workspace-12*, perf/workspace-mount.mjs.
- 2026-12-08 v118-WP-1: sửa nhỏ header pane: chữ trạng thái luôn hiện, khung vàng + dòng hỏi (term/PaneAsk), chip +N -M bấm mở turn, menu chung `workspace/lib/paneMenu.ts::canonicalMenu` (tabMenu, rowMenu, paneContextMenu), nút ... RailRow / BoardCard / tab; scene pane-header-states.
- 2026-12-08 v118-WP-3: Workspace hướng B, chế độ stage (`workspace/lib/stage.ts`, `lib/stageList.ts`, `stores/stage.ts`, `components/stage/*`), `useCanvasLayout.tabBoxes` theo stage; scene ws-stage-*.
- 2026-12-09 keychain 1 item: `apps/shell/src/secret_store.rs` gộp secret vault + remote vào `orrery-secrets`, migration item cũ, Electron key đọc max 1 lần (shell.md).
- 2026-12-09 WP-01.0: thêm crate host-core (khung trait) + layer-rules, module host-core.md
- WP-02.1: crate ui-api (UiError, FromArgs, Legacy, Registry, 2 kênh cmdhist typed), module ui-api.md
- WP-02.4: 9 kênh P4 typed (agent_status, bridge, claude_hooks), ResourceReport ở core-store
- 2026-12-09 chip CLI chỉ báo khi cũ hơn bản verify: `core/lib/version.ts::isOlderVersion` (web-core, web-next).

- 2026-12-09 native index: `lookup-native.md` mới (crate native, e2e, scripts WP); `_meta` 23/11 đến 02/12 sang `archive/_meta-v111-v117.md`; qa-fast thêm i18n-export, lint-ui-strings, e2e-native lib (`scripts/qa-fast.mjs`).- 2026-12-09 WP-03.6 + WP-03.7: term-core thêm links, copy, problems, search (golden từ TS, bench hover 25 us, tìm 6 pane x 3000 dòng 4,8 ms); index tách `term-core-features.md`.
- 2026-12-09 WP-02.17a (28/47, files + tools desk) + WP-02.17b (56, git + worktree) typed trong ui-api, fixture contract từ handler cũ; `core_desk::Caller::handler`; index tách `ui-api-git.md`.
- 2026-12-09 WP-02.17c: run + devices + preview typed (111 kênh desk) ở `ui-api/src/{run,devices,preview}`, index `ui-api-run.md`.
- 2026-12-09 WP-02.17d: telegram + accounts + update typed (30 kênh desk), `ui-api/src/lenient.rs`, index `ui-api-tele.md`.
- 2026-12-09 WP-02.17e: disk + agent data typed (15 kênh desk), index `ui-api-disk.md`.
- 2026-12-09 WP-02.17f: ext, deepseek, backup, release, build_clean, libs, power typed (33 kênh desk), index `ui-api-misc.md`.
- 2026-12-10 WP-09.0 mac: `scripts/e2e-baseline.mjs` mốc E2E 4.1.0, 81 pass / 44 fail / 4 flaky, dòng trong `lookup-native.md`.
- 2026-12-14 remote giảm guard: ghép không hộp duyệt, mã 10 phút, không strike IP LAN nhà; gateway tự lấy summary khi Board trống, web publish không đói debounce + thử lại, index `shell-remote.md`.
- 2026-12-14 telegram nhận lệnh mặc định bật + lưu (Shape.receive), handler cài ở App.vue; APK điện thoại nguồn Release chung (`remote/install_release.rs`); terminal vẽ lại khi pane hiện lại (`useTermView.ts` repaint).
- 2026-12-14 PWA + relay giảm guard: vé ghép relay dùng lại tới pair.close, MAX_PER_IP 12 + thay socket cũ cùng thiết bị, PWA ghép LAN song song + thử lại 3 lần, `ws.get` khi chưa có workspace (`wsWatch.ts`), index `pwa.md`, `relay.md`.
- 2026-12-14 mobile v119: mở thẳng Hộp thư (máy cuối + pill đổi máy), trả lời ngay trên dòng Chờ bạn (≤3 nút + Hoàn tác 3 s, `ws.menu`), header Hộp thư 2 nút, dòng sạch, header chat gọn, spike chỉ debug; index `apps/mobile/.code_index/mobile-inbox.md`.
