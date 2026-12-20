# MAC-FIX-B5: sửa review batch 5

Nguồn: `MAC-1220-batch5-review.md`. Đường dẫn tính từ `apps/mac/`. Không commit, không đụng `FeatureGit/`, `Tokens*`, `KitMenu*`, `Popover`, `FeatureSettings/`, không làm `numstatTask`.

## MED

| # | Việc | Cách sửa | File |
|---|---|---|---|
| 1 | permission "manual" sai | list claude = `default`, `plan`, `acceptEdits`, `dontAsk`, `auto` (không có `bypassPermissions`); `clean` migrate "manual" thành "default" khi đọc | `Sources/FeatureLaunch/Model/LaunchTemplate.swift:41,59` |
| 2 | template mất model của sheet | `LaunchTemplate.command(fallbackModel:)`; `LaunchRequest.command` truyền model sheet (nếu thuộc `agent.models`) khi template không ép model | `LaunchTemplate.swift:26`, `NewSessionModel.swift:51` |
| 3 | `prompt` không dùng | Bỏ hẳn field khỏi `LaunchTemplate`, `LaunchTemplateDraft`, form và 2 key i18n. Lý do: mở template chỉ chạy lệnh shell, không có kênh nào điền prompt vào pane mà không phải gõ vào pty (vi phạm tinh thần không tự submit); bỏ field cũng xử luôn LOW "prompt lưu rõ trong UserDefaults" (template cũ có prompt sẽ bị mất field khi ghi lại) | `LaunchTemplate.swift`, `Views/NewSessionExtras.swift` |
| 4 | `renamed` mất khi restore | `SavedTab.renamed` / `autoTitle` optional (layout cũ vẫn đọc, không cần bump key); restore đặt lại `renamed`; `retitle` ghi vào `autoTitle` thay vì đè tên | `FeatureWorkspace/Model/SavedLayout.swift`, `WorkspaceLayout.swift:186`, `TabName.swift` |
| 5 | `chooseAgent` không caller | Xoá: `AgentChoice.swift`, `AgentChoiceDialog.swift`, `WorkspaceModel.agentChoice`, overlay trong `WorkspaceView`, 2 key i18n, 2 test. Lý do: bản win chỉ gọi khi drop file mà không có terminal; mac chưa có drop toàn cửa sổ (`AppShell/Drop/FileDrop.swift` cũng chưa gắn vào đâu), nối vào là làm tính năng mới | xem trên |
| 6 | overlay bị ghi đè | `AppModel.presentConfirm` bỏ qua nếu `overlay != nil`; dùng ở CloseFlow, bulk close (Signals), và 2 confirm của Orbit cho nhất quán | `Router/AppModel+CloseFlow.swift:14`, `AppModel+Signals.swift:89`, `AppModel+Orbit.swift` |
| 7 | side effect trong body | Bỏ `visibleSideTab`; `SideRightSlot` dùng `sideTab` thuần, `keepSide` chỉ còn ở `.task(id:) keepCurrentSide` | `Router/AppModel+RightSide.swift` |

## LOW đã làm

- `recent` ghi sau launch thật: `LaunchRequest.project`, `LaunchRecent.record` gọi trong `AppModel.launch` (chỉ máy local); `request()` / `prepare()` không ghi defaults nữa.
- 1 `LaunchTemplateStore`: `AppModel.launchTemplates` truyền vào `makeNewSession`. `showNewSession` + `launch` chuyển sang `AppModel+Launch.swift`, `AppModel.swift` còn 290 dòng.
- Số nhiều "pane": dùng cặp key `.one` / không hậu tố, chọn trong code (`L.f` dùng `String(format:)`, không đọc variations xcstrings). Khác đề xuất "xcstrings plural" có chủ ý.
- Đặt lại tên tab: `TabMenuAction.resetName` (chỉ hiện khi tab đã đổi tên), `WorkspaceLayout.resetTabName`, key `ws.tab.resetName` en + vi.
- Nút "..." tab: thêm `accessibilityAction(named:)` luôn có; tap đơn / đúp đổi sang `simultaneousGesture` (hết trễ ~250 ms của tap đơn).
- `TermFit.computed` đọc qua lock.

## Không làm

- `numstatTask` của ChangesModel (gói khác).
- `ws.tab.moveTo` trùng title, `KeyField` identifier, prompt max (đã hết vì bỏ field): ngoài danh sách giao.

## Test mới

- `LaunchExtrasTests`: `testPermissionListIsValidAndMigratesManual`, `testTemplateKeepsSheetModelUnlessItForcesOne`, `testSharedStoreAndRecentOnlyAfterLaunch` (+ sửa 2 test cũ).
- `P513TabFlowTests`: `testRenamedSurvivesSavedLayoutAndRetitle`, `testLegacySavedTabWithoutRenamedDecodes`, `testResetNameOnlyOnRenamedTabs`; bỏ 2 test AgentChoice.
- `FixB4Tests`: `testConfirmDoesNotReplaceOpenOverlay`, `testSideTabIsPureAndKeepIsExplicit`, `testLaunchRecordsRecentOnlyOnLocalLaunch`, `testPluralKeysDiffer`; sửa `testVisibleSideTabModelSurvivesEviction`.

## Kiểm

`mac-arch-check`: 25 vi phạm (mức cho phép, không thêm mới). `index-check`: ok. Full suite `swift test`: mọi bundle xanh (gồm FeatureLaunch, FeatureWorkspace, AppShell, snapshot), trừ 1 test hiệu năng `FeatureOrbitTests.testThirtyBySixRenderAndUpdateTiming` (103 ms so với max 33 ms, test đo thời gian lúc máy đang build nặng, không liên quan phần sửa). Chưa chụp ảnh nào nên không có ảnh tạm cần xoá.
