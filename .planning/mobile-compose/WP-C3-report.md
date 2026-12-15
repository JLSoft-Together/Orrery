# WP MC-C3 report (xong 2026-12-16)

Làm tuần tự trong main tree, chưa commit. Đường dẫn dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/feature/viewers/`.

Trạng thái: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh, 1452 test, 0 fail. Chưa thử emulator (fake gateway chưa có `log.*` / `branch.*`).

## Phạm vi

- Changes: stage / unstage từng file và cả nhóm, discard (dialog xác nhận), commit bar (message, role full), nút mở Git Log.
- Git Log: list phân trang `log.page` (skip, preload 6 dòng cuối), reload theo `git.changed` debounce 500 ms, vẽ graph (merge = vòng rỗng), chip ref (HEAD / tag).
- Commit detail: `log.commit`, file mở `DiffRoute` type `log.diff` (không reviewable), file binary khoá.
- Branches: `log.refs`, fetch, tạo branch (base = HEAD), push (preview `branch.push-preview` trong dialog rồi mới gửi), update fast-forward, xoá (dialog xác nhận), remote + tags read-only.
- Mọi lệnh ghi qua `ViewerActions` với `need = RoleNeed.Full`: role view / chat bị toast + nút khoá; reply `confirm` (xác nhận trên điện thoại, §4.6) tự reload khi hết confirm.
- Dialog trong app (thêm trước confirm của desktop): discard file, xoá branch, push (preview commit + target).

## File mới

- Domain `domain/git/`: `GitModels.kt` (LogCommit, LogPageData, RefsInfo, CommitDetail, PushPreview), `GitPlan.kt` (canCommit, logPageFields, pushFields, branchCreateFields, ageOf).
- UI `ui/git/`: `GitActionsHost.kt` (role + toast + ViewerActions dùng chung), `LogViewModel.kt`, `LogScreen.kt`, `CommitViewModel.kt`, `CommitScreen.kt`, `BranchesViewModel.kt`, `BranchesScreen.kt`, `BranchDialogs.kt`, `GitText.kt`.
- UI `ui/changes/ChangesParts.kt` (SectionHeader, ChangeRow, CommitBar, DiscardDialog).
- DI: `di/GitEntries.kt`; `api/ViewerRoutes.kt` thêm `LogRoute`, `BranchesRoute`, `CommitRoute`.
- Test: `domain/git/GitModelsTest` (9), `ui/GitViewModelsTest` (17), `ui/GitScreensTest` (10, kèm `GitHarness`), `ui/GitScreenshotTest` (12 shot).
- Ảnh Roborazzi record: `git_{log,commit,branches,changes}_{light,dark}_en`, `git_*_light_vi`; ghi lại `diff_changes_*` (màn Changes đổi do thêm nút + commit bar).

## File sửa

- `ui/changes/ChangesViewModel.kt` (stage / discard / commit, role, toast), `ui/changes/ChangesScreen.kt` (nút log + row action + commit bar; `onOpenLog` mặc định null nên call cũ không vỡ).
- `di/DiffEntries.kt` (`onOpenLog`), `di/ViewersEntries.kt` (`gitEntries`, `ViewerTool.Log` vào `DefaultToolRoutes`).
- `res/values{,-vi}/strings_viewers.xml`: 5 chuỗi mới (discard / delete / push note).

## Quyết định / khác Flutter

- Flutter discard / delete không hỏi trong app; Android hỏi (plan §4.6). Commit không hỏi thêm (đã có confirm desktop).
- Role mặc định `View` tới khi có hello (an toàn hơn Flutter), tránh toast sai chỉ trong 1 frame đầu.
- Ngày > 14 ngày hiện ISO theo múi giờ máy, dưới đó dùng `duration_*` có sẵn.

## Còn treo

- Chưa checkout branch (Flutter cũng không có).
- Chưa test emulator với desktop thật `log.*` / `branch.*`.
- Chưa có test perf log vài nghìn commit.
