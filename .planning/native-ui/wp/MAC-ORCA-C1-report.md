# MAC-ORCA-C1: report

Trạng thái: DONE (mục 5, 6, 8). Test xanh trong bản sao cô lập (build chung `.build` bị gói khác chiếm và `Tests/FeatureGitTests/OrcaGitMetricsTests.swift:93` của D1 không biên dịch). Không chạy app thật.

## Mục 5: app rail w40

- `apps/mac/Sources/FeatureRail/Model/AppRailStops.swift`: 8 trang (Workspace, Cần bạn, Quỹ đạo, Usage, Run, Thiết bị, Disk, Lịch sử) + chân (Cài đặt, Trợ giúp); key `appRail.*`; nhãn Inbox kèm số chờ (`appRail.inboxCount`).
- `apps/mac/Sources/FeatureRail/Views/AppRailView.swift`: cột `Dim.AppRail.width` 40 nền chrome, nút 28 bo 8 icon 15 cách 14, đệm 8 / 4; chọn nền ink 10% + chữ ink, hover 6%, idle 0.8; vạch phải 1 thụt 10; `.help` + a11y label + trait `.isSelected`; vòng focus accent; kitID `app-rail-<id>`.
- `RailView.swift`: tham số mới `showsPages` (mặc định true). Root truyền `false`: rail session chỉ còn ô Tìm + cây, bỏ hàng Cần bạn / Quỹ đạo / Tasks / Cài đặt / Trợ giúp (đã sang app rail).
- `apps/mac/Sources/Router/AppModel+AppRail.swift`: `AppRailRoute` (stop <-> `AppPage`, có `.settings` của D2), `selectAppRail` (qua `perform(_, via: .mouse)`; Settings dùng `openSettings`, rời Settings thì `closeSettings` trước; Help gọi `showHelp`), `appRailSelected`.
- `Router/RootView.swift:60`: `AppRailView` đứng trước rail / `SettingsNav`, ẩn khi focus mode.

## Mục 6: sidebar phải w350

- `FeatureWorkspace/Model/RightSide.swift`: `RightSideTab` (changes / files / log), `RightSideFit` (min 220, max `Dim.SideRight.max` 1200 và `room - 320`; chỗ trống < 220 thì ẩn nhưng vẫn `open`; tab chưa chọn chỉ icon khi < 300), `RightSideModel` mặc định ĐÓNG, pref mới `ccm.workspace.rightSide.open` / `.tab` / `.width` (key cũ không đổi).
- `FeatureWorkspace/Views/RightSidePanel.swift`: đầu 36 nền canvas viền dưới, tab icon 28 bo 8 icon 14 chữ 12/500, nút ẩn (nhãn có ⌘L); viền trái 1; `SplitDivider` mép trái kéo đổi rộng, double-click về 350.
- `Router/AppModel+RightSide.swift`: `toggleSideRight` (trang khác thì về Workspace và mở), `showSideRight(tab)`, `sideRightWidth` (chỉ Workspace, không compact / focus), `sideRoot = toolCwd`, `SideRightSlot` NHÚNG `PaneContent` có sẵn (ChangesView / FilesView / GitLogView, không sửa view). `ToolModelCache.keepSide` LRU 6 model sidebar.
- `RootView.swift:95-97`: `shellCard(sideShown:)` bỏ lề phải 6 khi sidebar hiện; `onGeometryChange` của card đặt `rightSide.room`; `SideRightSlot` sau card.
- Cmd+L: `CommandId.sideRight` (`OrreryUI/Keys/Shortcuts.swift:89`, icon mới `Icon.sidebarRight`), menu View (`AppShell/Menu/MainMenu.swift:78`), route `AppModel+Shell.swift:16`, `AppModel.swift:289` (chỉ sửa dòng có sẵn). KeyRouter bắt cả khi terminal focus. Palette có lệnh "Ẩn / hiện sidebar phải".
- 3 lệnh Changes / Files / Git log vẫn mở thành tab như cũ (test).
- `AppModel.swift:130`: `WorkspaceModel(defaults: defaults)` (trước dùng `.standard`; bản chạy thật vẫn `.standard`). `AppModel.swift` giữ 300 dòng.

## Mục 8: header pane h24 gộp

- `FeatureWorkspace/Model/PaneHeadPlan.swift`: slot ghim (trạng thái, trùng file, số changes, hàng đợi có mục, focus, zoom, mode) và slot hover (hàng đợi rỗng, mở Files / Changes / Git log, menu "...").
- `FeatureWorkspace/Views/PaneHead.swift`: `PaneHeader` h24, đệm 4 / 8, chữ 11 (`.caption` / `.captionStrong`); trạng thái = `StatusIcon` + chữ; `HeadPill` h16 px6 chữ 10 bo full; nút hover hiện khi rê chuột hoặc pane đang focus (bàn phím vẫn tới). `Segmented` Terminal / Chat thay bằng pill bấm đổi mode (tooltip kèm ⌃.). `PaneHeadMenu.entries` giữ đủ mục menu cũ. Giữ kitID `pane-grip-<id>`, `zoom-chip`.
- `WorkspaceView.swift:69`: truyền `focused`; bỏ `PaneHeader` cũ khỏi file (80 dòng).

## Chuỗi UI

`Localizable.xcstrings` (chèn đầu khối `strings`, JSON.parse được): `appRail.{label,workspace,inbox,inboxCount,orbit,usage,run,devices,disk,history,settings,help}`, `cmd.sideRight`, `side.{title,hide,empty.title,empty.message}`, `side.tab.{changes,files,log}`; en + vi.

## Test thật (bản sao `scratchpad/macc1`, đã xoá; bỏ `OrcaGitMetricsTests.swift` của D1 trong bản sao vì lỗi biên dịch)

- `swift build --build-tests -j 4`: Build complete.
- `swift test --skip-build --filter "FeatureWorkspaceTests|FeatureRailTests|OrreryUITests|AppShellTests"`: OrreryUITests 230, FeatureWorkspaceTests 91, FeatureRailTests 62, AppShellTests 161, 0 lỗi.
- Test mới: `AppShellTests/OrcaShellWireTests` (8: Cmd+L duy nhất + KeyRouter + menu View, bật tắt + nhớ pref, từ trang khác về Workspace, nhúng tool + tab cũ vẫn mở, LRU 6, app rail chọn trang + Settings, route khứ hồi), `FeatureWorkspaceTests/RightSideTests` (8), `PaneHeadTests` (5: số đo, đủ slot, ghim / hover, menu đủ mục), `FeatureRailTests/AppRailTests` (4), `OrreryUITests/ShellSideInsetsTests` (2).
- `SceneSnapshotTests` (serial, `ORRERY_FONTS_DIR`): `rail` vẫn khớp (mặc định `showsPages` true); `app-rail` mới xanh sau khi ghi. Đỏ không thuộc gói: `dialog-palette`, `settings-general`, `settings-remote`, `git-diff`, `git-log` (D1 / D2 đổi giao diện).
- `npm run qa -- --no-cargo`: 6/10; lint-ui-strings / lint-feedback / native-arch-check đỏ do lỗi cũ hoặc file gói khác (không file nào của C1); swift test trong `.build` chung đỏ do lỗi biên dịch D1 / tranh `.build`.

## Baseline chờ duyệt

Mới: `apps/mac/Tests/SceneSnapshotTests/baseline/app-rail--{galaxy,orrery-dark,orrery-light}--{en,vi}--1280.png` (6 ảnh). Không ghi đè baseline cũ.

## Treo

- Chưa có scene cho sidebar phải và header 24 (SceneSnapshotTests chưa phụ thuộc FeatureWorkspace; thêm thì sửa `Package.swift`).
- Help của app rail gọi `showHelp()`; D2 cần thay `openSettingsWindow` trong `AppModel+Tools.swift` nếu còn.
- Sidebar Changes ở 350 giữ bố cục 2 cột của view (như win), diff có thể chật.
- Chưa QA tay: kéo mép sidebar, hover header, Cmd+L khi terminal focus.
