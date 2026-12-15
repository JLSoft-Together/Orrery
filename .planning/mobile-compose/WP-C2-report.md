# WP MC-C2 report (xong 2026-12-16)

Làm trong worktree `.claude/worktrees/mc-c2`, hoàn tất và merge tay vào main tree (chưa commit). Đường dẫn dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`.

Trạng thái: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh, 1251 test, 0 fail (gồm cả B8 và F1). Chưa thử emulator. Phạm vi: xem Changes (git.status, read-only) + diff từng file + pager + review gửi agent. Stage / unstage / discard / commit để MC-C3.

## File mới

- Domain `feature/viewers/domain/diff/`: `DiffModel.kt`, `DiffDoc.kt`, `ReviewModel.kt`, `AgentPanes.kt`.
- Data: `feature/viewers/data/ReviewBoards.kt` (lưu `SecureKv`, cùng key Flutter `review.draft.v1.<machine>|<root>`).
- Core: `core/draft/ChatDrafts.kt` (chuyển prompt review vào ô soạn chat).
- UI `feature/viewers/ui/diff/`: `DiffPanelViewModel.kt`, `ReviewViewModel.kt`, `DiffList.kt`, `DiffPanel.kt`, `ReviewSheet.kt`, `ReviewBar.kt`, `DiffScreens.kt` (`DiffScreen`, `DiffPagerScreen`).
- UI `feature/viewers/ui/changes/`: `ChangesViewModel.kt` (watch `git`, reload theo `git.changed`), `ChangesScreen.kt`.
- DI: `feature/viewers/di/DiffEntries.kt`.
- Test: `src/test/.../feature/viewers/domain/DiffReviewModelTest.kt` (9), `ui/ChangesReviewViewModelTest.kt` (8), `ui/DiffScreensTest.kt` (4, kèm `DiffHarness`), `ui/DiffScreenshotTest.kt`.
- Ảnh Roborazzi record mới (chỉ màn C2): `diff_changes_{light,dark}_en`, `diff_changes_light_vi`, `diff_view_{light,dark}_en`, `diff_view_light_vi`.

## File sửa (hunk dùng chung thêm tay)

- `core/theme/OrreryColors.kt`: token `wellAdd`, `wellDel`, `wellInfo`.
- `feature/viewers/api/ViewerRoutes.kt`: `ChangesRoute`, `DiffRoute`, `DiffPagerRoute`.
- `feature/viewers/di/ViewersModule.kt`: nhận `secureKv`, `drafts`, có `reviews`.
- `feature/viewers/di/ViewersEntries.kt`: gọi `diffEntries`, `DefaultToolRoutes` thêm `ViewerTool.Changes`.
- `core/di/AppGraph.kt`: `chatDrafts`, `viewers` truyền thêm `secureKv`, `chatDrafts`.
- `feature/chat/di/ChatEntries.kt`: `onOpenFile` mở `DiffRoute`, `initialDraft` từ `chatDrafts.take`.
- `feature/chat/ui/ChatSendScreen.kt`: tham số `initialDraft` truyền cho `ChatComposer(initial = ...)`.
- `res/values{,-vi}/strings_viewers.xml`: `review_sent_left`.

## Sửa khi chạy

- `DiffList`: `Orrery.type.mono` gọi trong `remember` (composable) nên đưa ra ngoài.

## Quyết định / khác Flutter

- Gửi review = ghi prompt vào ô soạn chat (không tự gửi), role cần Chat; toast "chưa gửi" hiện ở màn diff trước khi chuyển sang chat.
- Chat file card (`onOpenFile`) giờ mở diff thay vì mở file (theo plan C2). Mở file nguyên vẫn qua menu Viewer (Explorer).
- Bỏ nút mic dictation trong sheet review (thuộc media WP).

## Còn treo

- Chưa có kit shot riêng cho token `well*`; chưa có test perf diff 5000 dòng.
- Stage / unstage / discard / commit (MC-C3).
- Emulator check (fake gateway chưa có `git.status` / `git.diff`).
