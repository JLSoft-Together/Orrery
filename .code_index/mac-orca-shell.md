# mac Orca C1: app rail, sidebar phải, header pane 24 (MAC-ORCA-C1)

Report: `.planning/native-ui/wp/MAC-ORCA-C1-report.md`. Đường dẫn tính từ `apps/mac/Sources/`.

## App rail + sidebar phải (MAC-ORCA-C1)
- `FeatureRail/Model/AppRailStops.swift`: 8 trang (workspace, inbox, orbit, usage, run, devices, disk, history) + chân (settings, help), key `appRail.*`, `label` Inbox kèm số chờ. `FeatureRail/Views/AppRailView.swift`: cột 40 nền chrome, nút 28 bo 8 icon 15, cách 14, chọn ink 10%, hover 6%, idle .8, vạch phải thụt 10, `.help` + a11y label + `.isSelected`; kitID `app-rail-<id>`.
- `RailView(showsPages:)`: Root truyền `false`, rail session chỉ còn tìm + cây (trang đã sang app rail); mặc định `true` giữ ảnh `rail`.
- `Router/AppModel+AppRail.swift`: `AppRailRoute` (stop <-> `AppPage`, gồm `.settings` của D2), `selectAppRail` (đi qua `perform(_, via: .mouse)` hoặc `openSettings`; rời Settings thì `closeSettings` trước), `appRailSelected`.
- `Router/AppModel+RightSide.swift`: `toggleSideRight` (Cmd+L; trang khác thì về Workspace và mở), `showSideRight(tab)`, `sideRightWidth` (chỉ Workspace, không compact / focus), `sideRoot` = `toolCwd`, `sideTab` id `side-<tab>-<root>` dùng lại `PaneContent` (Changes / Files / Git log y như tab); `SideRightSlot`. `ToolModelCache.keepSide` LRU 6 model sidebar.
- `RootView.shell`: `AppRailView` trước rail; card `shellCard(sideShown:)` (bỏ lề phải 6 khi sidebar hiện), `onGeometryChange` của card đặt `rightSide.room = card + sidebar`; `SideRightSlot` sau card.
- `CommandId.sideRight` (Cmd+L, icon `sidebarRight`, `cmd.sideRight`), menu View sau toggleRail / filterRail; KeyRouter bắt cả khi terminal focus (có Cmd).
- Test: `AppShellTests/OrcaShellWireTests`, `FeatureRailTests/AppRailTests`, `FeatureWorkspaceTests/{RightSideTests,PaneHeadTests}`, `OrreryUITests/ShellSideInsetsTests`, scene `app-rail` (`SceneSnapshotTests/ShellSceneTests`).

## Sidebar phải + header

| File | Nội dung |
|---|---|
| `FeatureWorkspace/Model/RightSide.swift` | `RightSideTab` (changes / files / log -> `PaneSource`, icon, `side.tab.*`), `RightSideFit` thuần (`clamp` min 220 max `Dim.SideRight.max` 1200 và `room - mainMin 320`; `shown` trả nil khi chỗ trống < 220 nhưng vẫn `open`; `labels` khi rộng >= 300), `RightSideModel` (`open` mặc định ĐÓNG, `tab`, `width`, `room` không persist; pref mới `ccm.workspace.rightSide.{open,tab,width}`) |
| `FeatureWorkspace/Model/WorkspaceModel.swift` | `rightSide` tạo bằng cùng `defaults` của workspace |
| `FeatureWorkspace/Views/RightSidePanel.swift` | panel generic: đầu 36 nền canvas viền dưới, tab 28 bo 8 icon 14 chữ 12/500 (tab chưa chọn chỉ icon khi < 300), nút ẩn; viền trái 1; `SplitDivider` mép trái (kéo trái = rộng ra, double-click về 350); nội dung do Router đưa |
| `FeatureWorkspace/Model/PaneHeadPlan.swift` | thuần: slot ghim (status, clash, changes, queue có hàng, focus, zoom, mode) và slot hover (queue rỗng, mở Files / Changes / Git log, menu); `showsHover(focused:hovering:)` |
| `FeatureWorkspace/Views/PaneHead.swift` | `PaneHeader` h24 đệm 4 / 8 chữ 11 (`.caption`), trạng thái = `StatusIcon` + chữ; `HeadPill` h16 px6 chữ 10 bo full; `PaneHeadMenu.entries` (menu "..." cũ giữ nguyên mục); thay `Segmented` Terminal / Chat bằng pill bấm đổi mode (tooltip có Ctrl+.) |

Lý do: header gộp không còn thanh riêng; nút hover hiện khi pane focus nên bàn phím vẫn tới được; mọi hành động cũ còn trong pill / nút / menu.

MAC-FIX-B3: pill mode có nhãn a11y + tooltip "Chuyển sang ..." (`ws.mode.switchTo`); slot hover của header (queue, Files, Changes, Log, menu) có `accessibilityActions` khi đang ẩn; `keepSide` chuyển từ `body` sang `.task(id:)` (`keepCurrentSide`); `toggleSideRight` bỏ qua khi compact / focus mode.

MAC-FIX-B4: `SideRightSlot` dựng tab qua `AppModel.visibleSideTab` (gọi `toolModels.keepSide` trước khi tạo model, model tab đang hiện không bị evict); `toggleSideRight` khi compact / focus mode hiện toast `side.blocked` thay vì im lặng; `RailRowView` ghép chuỗi worktree qua `rail.worktree.meta`.

## MAC-B10A: chip Inbox title bar, prune dismissed

- `Router/Shell/InboxChip.swift` nhận `anchor: InboxAnchor` (`.statusBar` mặc định, `.titleBar`); 1 popover `InboxPanel` + `InboxModel` chung, `ShellChrome.inboxOpen` + `inboxAnchor` quyết định chip nào mở popover (arrow top / bottom); chip title bar không hiện KeyHint, kitID `chip/inbox-title`.
- `Router/Shell/TitleBarView.swift` generic `Extra` (slot trước 2 TitleHint), `RootView` truyền `InboxChip(app:, anchor: .titleBar)`.
- `FeatureInbox/Model/InboxModel.swift`: `pruneDismissed` trong `update`; id dismissed không còn card live (`InboxBuilder.liveIds`, bỏ qua snooze) quá `dismissedGrace` 600 s kể từ lần cuối thấy live (hoặc từ lúc dismiss) thì bỏ khỏi `dismissed`; mất kết nối ngắn không làm card đã dismiss hiện lại. Test `Tests/FeatureInboxTests/InboxDismissedPruneTests.swift`.
