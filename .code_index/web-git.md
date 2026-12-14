# web-git: Diff, Git Log, Changes, commit, worktree

Đường vào: `apps/web/src/features/git/index.ts` (`CommitBox`, `DiffView`, `PushDialog`, `useTurnChanges`, `useFileChanges`, `parseUnifiedDiff`, `pathKey`, `useCheckpointsStore`). App nạp thẳng `ChangesPane`, `SplitDiff`, `components/log/LogPane`, `Worktree*` (giữ chunk lazy).
Phía desktop: kênh `ccm:git-*`, `ccm:changes-*` -> `apps/core/crates/core-desk/src/preview/` (xem `core-desk-preview.md`).

## File chính

| File | Vai trò |
|---|---|
| `apps/web/src/features/git/components/ChangesPane.vue` | pane Changes: stage / discard / commit |
| `apps/web/src/features/git/components/DiffView.vue` | diff inline (`SplitDiff` là bản chia đôi) |
| `apps/web/src/features/git/components/log/LogPane.vue` | Git Log: đồ thị commit, refs, filter, Push dialog |
| `apps/web/src/features/git/composables/useGitLog.ts` | nạp log theo trang, cache theo root |
| `apps/web/src/features/git/lib/diff.ts` | `parseUnifiedDiff` |
| `apps/web/src/features/git/components/PrPanel.vue` | dải PR + CI trong Git Log: tạo PR (`PrCreateDialog`), checks, log job lỗi, Gửi lỗi cho agent, Merge (`PrMergeDialog`) |
| `apps/web/src/features/git/lib/prView.ts` | thuần: `ciLook`, `panelState`, `chipState`, `toastParts`, `readMethod` / `writeMethod`, `errorKey` |
| `apps/web/src/features/git/lib/prAgent.ts` | pane agent của project, body PR từ `exportChat(short)`, `errorPrompt` |
| `apps/web/src/features/git/stores/ci.ts` + `components/CiChip.vue` | trạng thái CI theo project cho chấm trên rail (pending / đỏ / xanh 10 phút) |
| `apps/web/src/features/git/composables/useCiEvents.ts` | nghe `onGhEvent`: toast + OS notification khi CI xong, nuôi store CI (một listener dùng chung) |
| `apps/web/src/features/git/lib/diffBlocks.ts` | tách hunk cho DiffView / SplitDiff |
| `apps/web/src/features/git/lib/changesView.ts` | gom file thay đổi |
| `apps/web/src/features/git/components/log/StashMenu.vue` | dropdown stash trong header Git Log: list, Apply, Pop, Drop (confirm native); đếm không poll, nạp khi mở |
| `apps/web/src/features/git/components/StashDialog.vue` | hộp tên stash + checkbox untracked, mở từ menu `...` của Changes (`ChangesPane.vue::askStash`) |
| `apps/web/src/features/git/lib/stash.ts` | `defaultStashName`, `stashErrorKey`, `undoErrorKey`, `canOfferUndo` (HEAD, 1 parent, chưa có trên remote); `LogPane.vue::undoLast` / `redoCommit` = menu commit gần nhất + thanh Commit lại |

## Bất biến

- Xoá nhánh chỉ sau confirm native (docs §11s). Push dùng tài khoản GitHub của repo (v58), token không bao giờ về trang.
- Commit / push bị chặn khi quét ra token (secret guard, `web-small.md`).
- `highlight.worker.ts` của files import thẳng `diffBlocks`: không đưa lib này phụ thuộc index git.
- Worktree setup / dọn (v111 G2): `lib/worktreeFlow.ts` (`joinSetup`, `cleanupWorktree`), `components/WorktreeCleanup.vue`, `lib/askCleanup.ts::askCleanupWorktree(root, branch)` mount hộp độc lập (WP-111f gọi sau merge PR); `WorktreeMenu.vue` có dòng config + nút gợi ý. Setup chạy bằng `workspace.runScript` sau native confirm `wtApprove`.

- Checklist trước merge (v111 G3): `components/WorktreeChecklist.vue` nằm trên nút Merge trong `WorktreeMenu.vue` (list việc, thêm / tick / xoá, chọn script từ `scriptsIn`, mặc định `qa`, nút "Chạy check"); `lib/checklist.ts`: `checkView` (kết quả gắn HEAD, commit mới = `stale`, `running` chỉ khi chạy sống trong app), `mergeWarning`, `runCheck` (mở shell pane bằng `workspace.runScript`, `waitShellResult` đợi `shellLast.code` từ OSC 633), `onCheckDone`. Merge không chặn: còn việc / check lỗi thì hiện hộp xác nhận "Vẫn merge". Sau squash, `askCleanupWorktree(root, branch, {squashed})` cho phép xoá nhánh bằng `-D` khi nội dung đã nằm trong main.

## Liên kết

- i18n: `apps/web/src/features/git/i18n/`. Plan: `.planning/PLAN-v30-git-log.md`, `PLAN-v36-log-branches-toolbar.md`, `PLAN-v58-github-accounts.md`. E2E: `log`, `split-diff`, `diff`, `v103-log-diff`, `github-accounts`.
- Phụ thuộc: `features/files`, `features/agent-tools` (turn changes).
- v117-WP-10: N3 `IssueOpenDialog` (gh issue list/view qua `ccm:gh-issues`, body che secret, prompt điền sẵn không submit, wt.add + launch) và N5 `WorktreeSweepDialog` (knownProjects + history sessions -> `ccm:wt-sweep` scan / remove, chỉ dòng eligible; remove kiểm lại, confirm native, `git worktree remove` + `git branch -d`, không --force / -D, bỏ qua junction). Mở từ palette (`c:gh-issue`, `c:wt-sweep`) và menu project Tools (`gh-issue`, `wt-sweep`), host `GitToolsHost` trong App.vue.
- F8: `stores/merged.ts` + `lib/mergedBranches.ts`: map `dirKey|branch` -> merged. Nguồn: `PrPanel` (PR state merged, `viaPr`, squash cũng đúng) và `wtCompare` probe (local git, TTL 2 phút, không mạng). Merge từ compare chỉ tính khi branch từng `ahead > 0` (lưu `ccm.rail.aheadSeen`, max 300), tránh coi worktree mới 0 commit là đã merge. Verdict PR giữ qua probe, kèm `ahead` baseline (probe đầu sau PR merged); `ahead` tăng thêm thì reset false (branch dùng lại tên); PrPanel thấy PR chưa merged cũng ghi false. Branch đã merge trước khi mở app chỉ được cất khi panel PR báo (chấp nhận). Probe: interval 60s, chỉ khi `foldMerged` bật, bỏ tick khi `document.hidden`; `probedAt` cap 300; row focused / selected / đang rename không bị cất.

## F7 So 2 agent cùng một việc

- Mở: rail chọn nhiều 2-3 pane Claude / Codex -> `sel-compare` (`rail/lib/railSelect.ts::selectionMenu` ctx `compare`, `LiveRail.vue`); menu chuột phải header pane `compare` (`workspace/lib/paneMenu.ts`, `useHeadContext`, `PaneHeader.vue`). Cả hai gọi `stores/gitTools.ts::openCompare(keys)`, host `GitToolsHost` mount `AgentCompareDialog.vue`. Chỉ hiện khi `hasWtMerge`.
- `lib/agentCompare.ts` (thuần, test): `isAgentPane`, `comparable`, `worktreeOf` (worktree dài nhất chứa cwd, main / prunable = null), `sideStat` (đọc `wtCompare` + số file chưa commit), `elapsedOf`, `sumTokens` (chỉ agent có `totalTokens`), `buildRows` (best = nhỏ nhất duy nhất cho time / tokens / cost), `pickWinner` (có test thì chỉ bên pass; bỏ bên không thay đổi; rồi diff nhỏ, nhanh, rẻ; hoà = null), `trimLog` (30 dòng, 200 cột, maskText + maskSecrets), `testOutcome`, `readTestPref` / `writeTestPref` (key `ccm.compare.test.v1`, theo `dirKey` main checkout, max 40, timeout 5 / 10 / 30 phút).
- `composables/useCompareSides.ts`: `wt.list` -> ứng viên, `wtCompare(cwd, branch)` + `changesStatus(wt)`; thời gian = `startedAt` -> `endedAt ?? lastActivityAt`; token / cost chỉ khi monitor có (`costUsd` từ status line bridge), thiếu hiện "không có số".
- `composables/useCompareTests.ts`: chỉ khi chủ nhân bấm; `workspace.runScript(wt, cmd)` (pane shell thấy được), `waitShellResult` (OSC 633), timeout và Dừng = `typeKeys` Ctrl+C vào chính pane shell đó (không phải pane agent), log từ `paneSnapshots.snapshotOf` rồi `trimLog`. State runtime, đóng dialog thì mất kết quả, lệnh vẫn chạy trong pane.
- Giữ A (`AgentKeepDialog.vue`): `wtMerge` (native confirm của Rust), báo file chưa commit không vào merge; sau đó hộp liệt kê mất gì cho từng worktree còn lại (pane bị đóng, thư mục + file ignore, commit chưa merge vẫn ở nhánh, dirty thì git từ chối) rồi mới `cleanupWorktree` với `wt.remove` không `deleteBranch`. Nút "Dọn worktree A" dùng `askCleanupWorktree`. Không gửi prompt nào vào pane agent.
- i18n `i18n/compare-f7.ts` (`compareF7.*`). Test: `lib/agentCompare.test.ts`, `composables/useCompareTests.test.ts`, `components/AgentCompareDialog.test.ts`.
