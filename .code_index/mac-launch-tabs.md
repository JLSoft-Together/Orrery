# mac P5.13: menu tab, đổi tên tab, đóng pane bận, launch template / Recent / cảnh báo limit, chọn agent (WP-08.P5.13 mac)

Report: `.planning/native-ui/wp/MAC-P5.13-report.md`. Đường dẫn tính từ `apps/mac/Sources/`. Không thêm FFI mới: toàn bộ logic thuần Swift, kiểm bằng XCTest.

| Mục spec | File | Ghi chú |
|---|---|---|
| TAB-005 đổi tên | `FeatureWorkspace/Model/TabName.swift` (`TabName.clean` max 60, `renameTab`, `PaneTab.renamed` chặn `retitle` đè), `Views/TabMenu.swift` (`TabRenameField`), `WorkspaceModel.renamingTabId` | double click tab hoặc "Đổi tên tab" trong menu; Enter lưu, Esc huỷ; F2 chưa nối (KeyMonitor do gói khác giữ) |
| TAB-006 menu tab | `Model/TabMenuPlan.swift` (`TabMenuPlan.make` thuần, `tabMenuContext`), `Views/TabMenu.swift` (`TabMenu.entries`), `WorkspaceView.swift` (`kitContextMenu`) | mở, đổi tên, chuyển vào group khác (max 5, thiếu thì mục disabled kèm lý do), zoom / bỏ zoom, dim, đóng, đóng các tab khác |
| TAB-007 nút "..." | `OrreryUI/Kit/Tabs.swift` (`Tab(onMore:onDoubleTap:)`) | "..." hiện khi hover, trước nút X |
| CLS-002 đóng pane bận | `Model/CloseFlow.swift` (`plan`, `listing` max 5 dòng + "+N"), `Router/AppModel+CloseFlow.swift` (`requestClose`, hook `closeTabs`), `AppModel+Tips.swift`, `AppModel.closeFocusedTab` | bận = status `working`; qua `.confirm` overlay, nút "Đóng N pane"; đóng các tab khác cũng đi qua đây |
| AGC-001 chọn agent nhận | `Model/AgentChoice.swift` (`candidates`, `resolve`, `WorkspaceModel.chooseAgent`), `Views/AgentChoiceDialog.swift`, overlay trong `WorkspaceView` | 1 agent thì nhận luôn, nhiều thì hỏi; chưa có nơi gọi (mac chưa có pane Browser / handoff P8) |
| LCH-003, 004 template | `FeatureLaunch/Model/LaunchTemplate.swift` (`LaunchTemplates.clean` khớp `clean_template` core: tên 30, prompt 2000, max 12, quyền / effort theo agent; `LaunchTemplateStore` key `ccm.mac.launch.templates.v1`; `LaunchTemplateDraft`), `Views/NewSessionExtras.swift` (`templatesGroup`, `LaunchTemplateForm`) | lệnh = `claude --model X --permission-mode Y --effort Z` (codex: `-m`, `-s`); model id mac không nhận `:` vì `AgentCommand.isSafe`; prompt chỉ lưu, KHÔNG gửi khi mở |
| LCH-002 cảnh báo limit | `Model/LaunchExtras.swift` (`LaunchLimits.soon`, 30 phút theo `forecast.fullAt` của 5h / 7d), `NewSessionModel.soon`, `Router/AppModel+Launch.swift` (`makeNewSession` truyền limits) | chỉ chữ, không chặn mở |
| LCH-006 Recent | `LaunchRecent` (max 8, key `ccm.mac.launch.recent.v1`), `NewSessionModel.recent` | ghi khi `request()` / `prepare()` thành công trên máy local; chỉ hiện project còn trong danh sách |
| PRJ-005 mở thư mục | `Router/AppModel+Launch.swift` (`browseProject`), `AppModel+Projects.swift` | mục cuối "Mở thư mục..." trong palette project, `NSOpenPanel`, mở tab shell tại thư mục |
| Token | `OrreryUI/Theme/Dim+Launch.swift` | `recentRow`, `chipMin` |

Chưa làm (xem report): tràn tab "+N", F2, account chip (LCH-010), RestorePicker (LAY-009/010), spring load tab, flash tab, mục "Tiếp tục session" / hàng mở nhanh trong form launch.

Test: `Tests/FeatureWorkspaceTests/P513TabFlowTests.swift`, `Tests/FeatureLaunchTests/LaunchExtrasTests.swift`.
