# v118 WP-0 review: commit d27fcf7f (tách WorkspaceView / TermPane)

Phạm vi: nội dung commit (`git show d27fcf7f:<file>`), so với `d27fcf7f^` cho TermPane.vue, WorkspaceView.vue, ViewPaneControls.vue.
Working tree hiện có thay đổi chưa commit của phiên khác (stage, PaneAsk, tabMenu...) ở 6 file đã tách; không tính vào review này.

## Kiểm tra đã chạy

- `npm run typecheck -w @ccm/web` (vue-tsc): pass.
- `vitest run src/importRules.test.ts src/features/workspace`: 577 pass, 2 fail. 2 test fail (`workspaceRestore.test.ts` wake vs zoom, `tabMenu`) đến từ `lib/tabMenu.ts` đang sửa trong working tree, không thuộc commit.
- Template WorkspaceView: so tập dòng template cũ với WorkspaceView + WorkspaceTabBar + WorkspaceEmpty + PaneCanvas + ViewerPane + WorkspaceOverlays: trùng 100%, chỉ khác các thẻ component mới. Không đổi chữ UI, data-attr, aria.
- Return của 12 composable được spread vào `ctx` (useWorkspaceView): không trùng key, không có giá trị bị ghi đè.

## Đã soát, không thấy lệch hành vi

- Số watch: WorkspaceView cũ 17 = mới 17; `immediate` (projectMru, reportDirty) và `flush: 'post'` (tabRow, measureStrip) còn đủ. TermPane: đủ watch, `immediate` của typeKeys và termMenu.seen còn.
- Lifecycle TermPane: tạo Terminal, addon, OSC 7/8/9/52, linkProvider, onData/onBinary/onResize, ResizeObserver host + head, `window resize` -> gỡ đủ trong onBeforeUnmount (cùng thứ tự: stopObserving, stopTimers (pendingTimer, ticket, prefill), removeEventListener, linkProvider, kill nếu pane đã đóng, headObserver, conn.close, marks/bookmarks.dispose, output.dispose + backlog, dropRenderer, term.dispose). Timer devBind, scanTimer, bootTimer/rAF, snapshot, termSource, menuQueue, remote.setSized có onBeforeUnmount riêng trong composable.
- Spawn 1 lần: `pty.start()` cuối onMounted, watch parked->starting chỉ spawn khi `!h.conn`; `restoredOnMount` giữ nguyên.
- Phím: `termKeyHandler` giống hệt `onKey` cũ (palette chord trả false, parked Enter -> wake, marks/history, newline, Ctrl+Shift+F / Cmd+F, copy, paste). Global key WorkspaceView giữ capture `true`.
- prefill / typeOnly / pendingCommand / submit delay: logic chép nguyên, đọc `h.conn` sau await như cũ.
- Singleton: useRail, useCompact, useProjectRoots gọi nhiều lần nhưng là shared (effectScope / module state), không nhân watcher.
- provide/inject: 'ccm-pane-bar', RAIL_PROJECT_DRAG, RAIL_PANE_DRAG, PANE_LAYOUT_MENU (trong useNextLayout) vẫn provide từ setup của WorkspaceView; TermPane (con của PaneCanvas) inject được.
- Template ref qua destructure inject (`ref="canvas"`, `tabRow`, `menu`, `explorerPanel`...): là Ref nên setRef gán `.value` đúng. Gán trong template (`tabCtx = null`, `dropOpen = false`...) chạy vì đều là Ref.
- Import vòng: không có. Không có `any`, `as unknown as`, `@ts-`.

## Phát hiện

- apps/web/src/dev/scenes/workspaceSeed.ts:32, :35 — vừa — chuỗi `'F:\work\orrery'` trong TS: `\w`, `\o` là escape không hợp lệ nên thành `F:workorrery`; cwd / project của 12 pane seed sai, baseline `docs/qa/baseline/workspace-12*` chụp với tên project lệch (không ảnh hưởng app thật). — Đổi sang `'F:/work/orrery'` (như dòng 50) rồi chụp lại baseline.
- apps/web/src/features/workspace/composables/term/headVm.ts:26 — thấp — `reactive({ ...head, ...extras })` bọc sâu cả object không phải ref (`info`, `compactFlow` singleton, `panePhone`, `fileHover`) thành reactive proxy. Hiện chạy đúng (đọc `vm.fileHover.preview` được unwrap), nhưng là proxy thừa và dễ bẫy nếu sau này template truyền `vm.fileHover.preview.value`. — Dùng `proxyRefs({ ...head, ...extras })` (chỉ unwrap ref tầng 1, không deep proxy).
- apps/web/src/features/workspace/components/PaneControls.vue:45 — thấp — mỗi TermPane giờ thêm 1 listener `window resize` (closeSplit) ngoài `dropMenus` của TermPane đã đóng split qua `header.closeMenus()`; gỡ đúng khi unmount, chỉ là dư (N pane = N listener thêm). — Chấp nhận, hoặc thêm prop tắt listener khi cha tự lo.
- apps/web/src/features/workspace/composables/view/useWorkspaceView.ts:88 vs :167, :174 — thấp (nghi ngờ, không thấy hậu quả) — thứ tự chạy watcher `immediate` đổi: watch toast undo của useCloseFlow giờ chạy trước projectMru.touch và reportDirty; useTermView (theme / font watch) giờ đăng ký đầu tiên trong TermPane thay vì cuối. Các watcher này độc lập nhau nên không đổi kết quả. — Không cần sửa; ghi vào `.code_index/web-workspace.md` nếu muốn giữ thứ tự làm bất biến.

## Kết luận

Không có phát hiện mức cao. Commit giữ đúng hành vi, chữ UI, phím, DOM và contract store. Chỉ cần sửa chuỗi path trong scene seed và chụp lại baseline workspace-12.
