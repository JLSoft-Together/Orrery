# v118-WP-0 báo cáo: tách WorkspaceView / TermPane (refactor thuần)

- Dòng: `WorkspaceView.vue` 2448 -> 138; `TermPane.vue` 1996 -> 413; `ViewPaneControls.vue` 117 -> 62. File mới lớn nhất: `term/PaneHeader.vue` 402, `usePtySession.ts` 389, `useWorkspaceView.ts` 335, `useTabStrip.ts` 310, `WorkspaceTabBar.vue` 304; còn lại 30-265.
- TermPane: `composables/term/{types,headVm,useTermHead,usePtySession,useTermView,useTermLinks,useTermShell,useTermAttach,useTermFind,useTermQueue,useTermClickMenu,useTermKeys,useTermMore,useTermChat,useTermDevServer}.ts` + `components/term/{PaneHeader,TermLayers}.vue`. Zoom / split / close dùng chung `components/PaneControls.vue` (TermPane header + ViewPaneControls).
- WorkspaceView: `composables/view/{useWorkspaceView (ghép + provide WS_VIEW),useCanvasLayout,useTabState,useTabStrip,useLaunchMenu,useWorkspaceOpeners,useStartLayouts,useGroupActions,useWorkspaceDrag,useProjectClose,useWorkspaceKeys}.ts` + `components/view/{WorkspaceTabBar,WorkspaceEmpty,PaneCanvas,ViewerPane,WorkspaceOverlays}.vue` (inject ctx). Bỏ 2 biến chết `paneRect`, `isBusy`.
- Chữ UI, phím, DOM, contract store giữ nguyên; comment cũ giữ, không thêm comment.
- Đo `node scripts/perf/workspace-mount.mjs` (median 5 lần, cùng lúc máy tải như nhau, trước / sau):

| scene | readyMs | scriptMs | heap MB | DOM nodes | component |
|---|---|---|---|---|---|
| workspace-12 (next) | 1536 / 1521 | 136.1 / 140.0 | 25.6 / 26.0 | 2704 / 2754 | 957 / 996 |
| workspace-12-classic | 1450 / 1379 | 120.4 / 120.6 | 25.4 / 25.8 | 2533 / 2583 | 963 / 1002 |

- Test: typecheck `npm run typecheck -w @ccm/web` OK; `JIN_RAW=1 npm test -w @ccm/web -- src/features/workspace src/importRules.test.ts` 60 file / 578 test pass; thêm next, rail, click-menu 112 / 1129 pass; toàn web 428/433 file, 3698/3705 test: 7 test "Hook timed out 10000ms" (telegramTail, telegramAnswer, useRemoteSummary, useRemotePhone, useSessionActions), chạy lại với TermPane / WorkspaceView gốc cũng hỏng y vậy, không do gói này.
- ui-shots tag `v118-wp0`, 7 scene (launch-picker-recent, inbox-answer, quota-popover + mới workspace-12, workspace-12-classic, workspace-12-menu, workspace-empty; baseline 2 scene cuối chụp từ code gốc): 26/28 OK, 2 CHANGED = 8-48 px góc bo 1 pane, lệch tối đa 8/255, chỉ bản classic light; code gốc chạy lại cũng ra CHANGED như vậy (khử răng cưa, không phải đổi giao diện).
- Thêm: scene `dev/scenes/workspaceSeed.ts` + 4 scene, `scripts/perf/workspace-mount.mjs`, map `scripts/qa-fast.mjs` cho thư mục `term/` `view/`, `.code_index` (web-workspace, lookup, _meta; dời 2 dòng cũ sang archive cho dưới 8 KB), README workspace + scenes.
- Còn lại: TermPane 413 và PaneHeader 402 hơi quá 400 (bước sau: tách nhóm chip phải của header thành `PaneChips.vue`). Chưa chạy E2E Tauri (cần build). `CLAUDE.md` 7.8 KB vượt 7.5 KB có từ trước.
- Commit đề xuất: `refactor(workspace): split WorkspaceView and TermPane into view/term composables and components, share pane controls`
