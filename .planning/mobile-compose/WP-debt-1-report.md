# WP MC-debt-1 report: NameDialog hang, MissionBody, timeout monitor

Trạng thái: xong. `./gradlew -Porrery.skipRust=true :app:testDebugUnitTest :app:verifyRoborazziDebug :app:assembleDebug` xanh, 600 test toàn app, 0 fail, 0 skip. Không commit. Debug only.

## 1. NameDialog treo `waitForIdle`

Root cause (đo bằng thread dump + dump `Looper` main): main looper của Robolectric không bao giờ rỗng, luôn có 1 frame callback của Compose (`AndroidUiDispatcher`) xếp lại. Không phải cursor blink, không phải focus: `BasicTextField` đã `enabled = false`, `cursorBrush` Unspecified, không `requestFocus` vẫn treo. Điều kiện treo duy nhất tìm ra: TextField trong `Dialog` với `usePlatformDefaultWidth = true` (cửa sổ wrap-content). Cùng TextField ngoài Dialog, trong Dialog có `usePlatformDefaultWidth = false`, hoặc trong Dialog có Box kích thước cố định: không treo. Dialog chỉ có Text (ConfirmDialog) cũng không treo.

Sửa ở kit, `core/kit/Overlays.kt` `OrreryDialog`: `DialogProperties(usePlatformDefaultWidth = false)` và bọc nội dung trong `Box(fillMaxWidth, padding(horizontal = 24.dp), Center)`. `OrreryDialogContent` vẫn `widthIn(max = 420.dp).fillMaxWidth()`. Auto-focus trên máy thật giữ nguyên (`LaunchedEffect` + `FocusRequester` không đổi).

Rủi ro UX cần chủ nhân nhìn 1 lần trên máy: bề rộng dialog trên điện thoại 360dp là 312dp (platform default cũ xấp xỉ 315dp), cùng cách M3 `AlertDialog` làm; chạm vùng lề hai bên dialog giờ nằm trong cửa sổ full-width nên cần kiểm "chạm ngoài để đóng" còn hoạt động.

Không cần helper test.

## File đổi

- `core/kit/Overlays.kt`, `core/kit/NameDialog.kt` (thêm tag `rename-cancel`).
- Test mới `core/kit/NameDialogTest` (2): gõ rồi lưu có trim, cắt ở maxLength.
- `HomeScreenTest`: `menuRenameSubmitsTheTypedName`, `longPressOpensRenameAndCancelKeepsName`.
- `MonitorUiTest`: `renameDialogSubmitsTrimmedAliasAndCancelDismisses`.
- `WorkspaceTabTest`: `renameTabSubmitsTheTypedName`, `renameSessionSubmitsTheTypedAlias`, `moreMenuOpensMissionControl`.

## 2. MC-B7 gaps

Timeout snapshot monitor: `MonitorViewModel` (tham số `loadTimeoutMs`, mặc định 10 s), `MonitorScreenState.loadFailed = sessions == null && quá hạn`; `MonitorScreen` hiện kit `ErrorState` (tag `monitor-load-failed`) + Retry tại chỗ; `retry()` đặt lại đồng hồ và `resync`. Test: `MonitorViewModelTest` (2: fail sau 10 s rồi retry arm lại; có snapshot thì không fail), `MonitorUiTest.loadFailedShowsErrorWithRetryInPlace`. Ảnh mới `monitor_loadfailed_light_en`.

MissionBody: workspace đã có `MissionGrid` (filter + lưới, dùng cho chế độ grid của tab). Port `MissionBody` = ghép `MissionGrid` với pane của mọi tab (`showTabCaption = true`) hoặc 1 tab (`tabKey`), skeleton / lỗi qua `StateHost`, long press qua `PaneActionsHost`. Mới: `feature/workspace/api/MissionRoute`, `feature/workspace/ui/MissionScreen.kt` (`MissionBody`, `MissionScreen`, `MissionActions`), entry trong `WorkspaceEntries` (refactor `paneRoute` dùng chung), mục "Mission Control" trong menu More của workspace (`WorkspaceTabActions.onMission`, `WorkspaceNav.onMission`). Xoá bản trùng của monitor: `monitor/domain/MissionFilter.kt`, `monitor/ui/MissionFilterRow.kt` và 2 test của chúng (workspace `PaneViewsTest` đã phủ `matches`). Test mới `MissionBodyTest` (7). Ảnh mới `workspace_mission_light_en`.

Ghi chú: Flutter `MissionPage` không có route nào trỏ tới (chỉ `MissionBody` trong workspace_body), nên điểm vào "More > Mission Control" là bổ sung của bản Kotlin. Tất cả ảnh Roborazzi đã ghi lại một lượt (`recordRoborazziDebug`), chưa nhìn bằng mắt.

## Chưa verify

Chưa chạy trên máy thật: bề rộng dialog + chạm ngoài đóng (mục 1). Không có screenshot tạm ngoài ảnh tham chiếu repo.
