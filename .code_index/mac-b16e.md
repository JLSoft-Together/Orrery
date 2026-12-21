# mac B16E: ghim Recent, Dev URL / Trình duyệt, xác nhận Git Log watch

## MAC-B16E (ghim Recent, Dev URL / Trình duyệt)

Không FFI mới. Ghim: `LaunchRecent.pinnedKey` (`ccm.mac.launch.pinned.v1`, max 8, thứ tự ghim), `LaunchRecent.ordered(pinned:recent:known:)` (ghim lên đầu, rồi Recent không ghim, bỏ path không còn trong project), `NewSessionModel+Web.swift` (`togglePin`, `isPinned`); nút pin trong `recentRow` (`NewSessionExtras.swift`), tag "Gần nhất" chỉ cho hàng không ghim đầu tiên.
Mở web: mac không có Browser pane, dùng trình duyệt hệ thống. `LaunchWebURL` (`normalize` tự thêm `http://`, chỉ http / https có host, không khoảng trắng, max 2048; `devKey` `ccm.mac.launch.devUrl.v1`). Hàng Trình duyệt bật / tắt ô URL (`urlField`, `submitUrl` lưu devUrl + trả `LaunchQuickAction.open(url)`); hàng Dev URL mở URL đã lưu, chưa có thì `launch.q.devUrlNone`. `AppModel+Launch.launchQuick(.open)` kiểm lại `isOpenable` rồi `NSWorkspace.shared.open`. Giá trị lưu không phải http / https bị bỏ qua. Test: `LaunchB16eTests`.
`starsPanels` mặc định tắt (`ThemeStore.loadLook`: chỉ bật khi key `ccm.starsPanels` == "1"; core không có default riêng), test `ThemeLookTests.testDefaultsKeepPanelsSolid`.

## MAC-B16E (xác nhận watch / refs / phím)

Watch event-driven đã nối: `GitLogView.onAppear -> setVisible(true) -> startWatch` (FSEvents hub), tick -> `refreshIfMoved()`; Router `repoStatusLoaded` + `appBecameActive` cũng gọi. Refs tree / toolbar (`GitLogRefs*`), J K (`GitLogKeys`, chỉ khi focus trong view log) và F7 / Shift+F7 (block) có sẵn từ B11C, test `GitLogRefsTests`, `GitLogFixB11eTests`. Thêm `GitLogWatchB16eTests` (commit mới + tick -> rows +1; tick không đổi HEAD giữ rows). Snapshot `git-log--*` 6 file không đổi.
