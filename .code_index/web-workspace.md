# web-workspace: terminal / browser pane, tab, split, launcher

Đường vào: `apps/web/src/features/workspace/index.ts` (store, `usePaneInfo`, `usePaneActions`, `leaves`). Index không export component để giữ `WorkspaceView` / `TermPane` lazy trong `App.vue`.

## File chính

| File | Vai trò |
|---|---|
| `apps/web/src/features/workspace/stores/workspace.ts::useWorkspaceStore` | state pane / tab / split / project root (83 KB, nên tách) |
| `apps/web/src/features/workspace/components/WorkspaceView.vue` | khung Workspace, gọi `composables/view/useWorkspaceView.ts` (ghép useCanvasLayout, useTabState, useTabStrip, useLaunchMenu, useGroupActions, useWorkspaceDrag, useWorkspaceKeys...) rồi `provide(WS_VIEW)`; con `components/view/{WorkspaceTabBar,WorkspaceEmpty,PaneCanvas,ViewerPane,WorkspaceOverlays}.vue` lấy ctx bằng `inject` |
| `apps/web/src/features/workspace/lib/devServerUrl.ts` | v111 W1: `devScanSlice`, `DevOpenGuard` (tab tự mở 1 lần / URL); chip `[data-dev-chip]`; `settings.devPreviewAutoOpen` |
| `apps/web/src/features/workspace/components/BrowserPane.vue` | pane trình duyệt (child webview); v111 W2 `pickElement`: rect + source + css, `capturePage` rồi `cropToAttachment` vào pane agent (đúng 1 pane); phím `pickElementKey` (`lib/workspaceKeys.ts`), guest forward `apps/shell/src/guest.js` |
| `apps/web/src/features/agent-tools/lib/elementCrop.ts` | v111 W2: `cropBox` (rect CSS px -> box ảnh + lề 8, kẹp mép), `thumbSize`, `cropToAttachment` (canvas) |
| `apps/web/src/features/workspace/components/LaunchPicker.vue` | chọn preset / project khi mở pane |
| `apps/web/src/features/workspace/components/ProjectSwitcher.vue` | đổi project |
| `apps/web/src/features/workspace/lib/splitLayout.ts` | cây split, kéo thả |
| `apps/web/src/features/workspace/lib/layout.ts` | node layout, preset, snap, undo (`layoutPresets.ts`, `layoutUndo.ts`) |
| `apps/web/src/features/workspace/lib/ptyClient.ts` | WebSocket `/pty` tới core-pty |
| `apps/web/src/features/workspace/lib/dust.ts` | hiệu ứng xoá thành bụi + hoàn tác |
| `apps/web/src/features/workspace/lib/shellMarks.ts` | OSC 633: lệnh xong / lỗi |
| `apps/web/src/features/workspace/lib/workspaceKeys.ts` | phím tắt Workspace |
| `apps/web/src/features/workspace/composables/usePaneInfo.ts` | thông tin pane (title, agent, branch) |
| `apps/web/src/features/workspace/stores/attention.ts`, `awake.ts` | chú ý / giữ máy thức |

## Bất biến

- Terminal chạy trong core-pty (Rust); trang chỉ giữ xterm + WebSocket. `claim` input khi chủ nhân gõ thật (xem `core-pty.md`).
- Đóng pane hoàn tác được (agent quay lại bằng `--resume`).
- Footer (WP-112b): `lib/footerChips.ts::planFooterChips` chia chip: luôn hiện running / waiting / setup, context vượt ngưỡng, branch >= 30 thay đổi, focus đang bật; còn lại vào popover `...` (`data-ws-footer-more`). CPU / RAM (`footerSys`) và Share luôn hiện.
- Header pane agent (WP-112a): `lib/paneHeadActions.ts` chọn nút thường trực theo bề rộng pane; Split và worktree vào menu `...`. Tab chỉ 1 tín hiệu (`lib/tabSignals.ts`: chờ bạn > lỗi > đang chạy). `lib/browserHandoff.ts`: ảnh cắt từ Browser đi theo `deliver`.
- Vòng phụ thuộc workspace <-> rail / next / files / git / run / agent-tools / monitor (import sâu `stores/workspace`).

## Liên kết

- i18n: `apps/web/src/features/workspace/i18n/`. Plan: `.planning/PLAN-v50-workspace-groups.md`. E2E: `split`, `v50-groups`, `tabs-cwd`, `term-ime`.
- Lõi PTY: `core-pty.md`; vỏ: `shell.md`.
- v112d Launcher: `lib/launchTemplates.ts` (`ccm.launchTemplates`, `ccm.projectDefaults`), `LaunchPicker.vue`, `workspace.ts::pendingLaunch` (gắn `Pane.launch` + prefill, không submit), spawn msg `launch`. E2E: `v112d-launch-template`.
- v115 U3 Tổng quan pane (Ctrl+Tab): `lib/paneOverview.ts`, `composables/usePaneOverview.ts`, `components/PaneOverview.vue` (mount khi mở); Ctrl nhả = nhảy.
- v115 G3 Xem trước file khi rê link: `features/files/lib/hoverPreview.ts`, `useFileHoverPreview.ts`, `FileHoverPreview.vue`.
- v115 G5 Lệnh hay dùng dưới shell: `lib/freqCommands.ts`, `composables/useFreqCommands.ts`, `FreqCommands.vue`; `fillFreq` chỉ `term.paste`, không Enter. G29: top 8 (`FREQ_SHOWN_MAX`), Shift+bấm chạy 1 dòng khi ở dấu nhắc (`pickMode`, như Ctrl+R), key `ccm.freqCmds.v2` đọc ngược `ccm.freqCmds` (`pickStoreRaw`); chưa đồng bộ qua relay.
- v118 B stage: `stores/stage.ts` (mode `ccm.ws.layoutMode` mặc định `stage`, `ccm.ws.stageCount`, `ccm.ws.stagePair`), `lib/stage.ts::stageKeys/stageBoxes` thay `tabBoxes` (pane khác v-show ẩn, xterm không unmount). `lib/stageList.ts` + `components/stage/*`.

## F5 Phiên trước (mở lại sau crash)

- `lib/crashRecovery.ts` (thuần): `buildInterrupted`, `planReopen`, `resumeCommand` (`claude --resume <id>` / `codex resume <id>`; shell -> null), `maskTail` (20 dòng). Cờ clean-shutdown ở Rust (`startupRun().unclean`).
- `composables/useInterrupted.ts`: `captureInterrupted` (App.vue), `startTailWriter` (30 s, idle), `reopenInterrupted` (`workspace.ts`, chung `materialize` với `restoreLast`, lệnh resume chỉ điền, không submit), `dismissInterrupted`. UI `InterruptedBanner.vue` + `InterruptedDialog.vue`, i18n `interrupted-f5.ts`.
- Persist `ccm.workspace.interrupted.v1` + `tails.v1` (tail đã mask, ngoại lệ "output không lưu", chủ nhân duyệt). Đổi format thì bump `INTERRUPTED_VERSION`.

## F4 Máy nặng: cho pane ngủ

- Không bao giờ tự ngủ: chỉ ngủ khi chủ nhân bấm trong `HeavyDialog`. Khác `Pane.state === 'parked'` (pane khôi phục chưa spawn).
- `lib/heavyLoad.ts` (thuần): `heavyReasons` (RAM máy >= 85%, > 12 terminal, hoặc tổng RAM session >= 6 GB), `rankSleepRows` (RAM giảm dần, rồi idle), `suggestKeys` (idle >= 10 phút), `estimateXtermMb` (ước lượng, không đo), `canSleepPane`, `termScrollback(lean)` (3000 / `LEAN_SCROLLBACK` 500).
- `stores/sleep.ts` (runtime, không persist): `asleep` key -> MB ước lượng, `lean`. `composables/useHeavyLoad.ts` ghép `resources.report` + `sysStats.sample`.
- Ngủ = `PaneCanvas.vue` render `SleepCard.vue` thay `TermPane` => unmount xterm + WebGL, `conn.close()`, PTY chạy tiếp. Thức = remount, `attach` + replay ring buffer của core-pty (đường cũ khi rời view). Active pane đổi sang pane ngủ, hoặc bấm thẻ / Thức, thì thức. Output mới không tự thức (thẻ chỉ báo waiting / working).
- `SleepCard` unmount do pane bị xoá thì `PtyConnection.killById`.
- Giảm scrollback: `TermPane.vue` watch `sleep.isLean` đặt `term.options.scrollback`. Đóng: `workspace.requestClose(keys, () => true)` (hộp xác nhận cũ).
- Chip `HeavyChip.vue` (`WorkspaceFooter.vue`, `NextQuotaBar.vue`); i18n `heavy-f4.ts`.
- Request tới pane ngủ: `insertInto` / `insertImage` / `requestRestart` -> `sleep.defer` + thức (cả khi đang waking); `usePtySession` `ready` -> `workspace.deliverDeferred` phát lại 1 lần. `typeKeys` / `sendPrompt` / `handBack` chỉ thức, field nằm trên pane; ref `connected` chạy lại watcher typeKeys. `sleep.prune` từ watcher key pane trong workspace store. Test `sleepRequests.test.ts`.

## F6 Gắn việc

- `Pane.job` (nhãn việc, 1 nguồn, persist cùng pane: `Saved` / `LastWorkspace` / `ClosedPane`, hồi lại ở `materialize` + undo close), `workspace.setJob(key, raw)`. Không gửi prompt, không gọi mạng.
- `lib/jobLabel.ts` (thuần): `parseJob` (link GitHub pull / issues -> `owner/repo#123`, `#123` giữ, tên tự do max 60), `jobKey`, `jobSuggestions`, `matchSuggestions`.
- Menu chuột phải header pane: `paneMenu.ts` `ctx.job` (`job`, `job-clear`), `useHeadContext` `job`, `JobPopover.vue` (ô nhập + gợi ý), chip `data-pane-job` trong `PaneHeader.vue`. Share mode: `shownName`.
