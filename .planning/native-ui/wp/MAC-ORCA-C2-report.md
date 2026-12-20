# MAC-ORCA-C2: report

Trạng thái: DONE (mục 7, 10, 11, 12, 13, 24, 25, 26, 27, lệch 10 OP10). Test xanh trong bản sao cô lập (build chung `.build` bị gói khác dùng). Không chạy app thật. Đường dẫn Swift tính từ `apps/mac/Sources/`.

## Từng mục

- 7 tab: `OrreryUI/Kit/Tabs.swift` (`Tab` h26 bo 8 không viền, min 88 max 220, nút đóng hiện khi hover hoặc tab đang chọn, vạch ngăn `dividerAfter` ẩn khi hover; `TabDivider.between` chỉ giữa 2 tab chưa chọn; `TabStrip` h36 đệm / gap 6). `FeatureWorkspace/Views/WorkspaceView.swift:47` truyền `dividerAfter`.
- 10 terminal: `FeatureTerminal/TermFit.swift` (line fit), `TermTheme.swift` `applyFont` đặt `lineSpacing` = mức nhỏ nhất 1.0 đến 1.3 (bước 0.01) mà cụm dấu tiếng Việt chồng không bị cắt; `TerminalRegistry.swift` cỡ mặc định `Dim.Terminal.fontSize` 14. Mặc định 14 chỉ khi chưa lưu: `OrreryBridge/Prefs.swift` `registered(_:)` gọi `register(defaults:)` (không ghi ra đĩa, giá trị đã lưu giữ nguyên), nối ở `Router/AppModel.swift:122` (sửa 1 dòng có sẵn, file vẫn 300 dòng). Con trỏ khối = mặc định SwiftTerm (`blinkBlock`), không đổi code. Contrast 4.5: test giữ cho orrery-dark / orrery-light.
- 11, 12 rail: `RailWidth.standard` = `Dim.Rail.width` 280; `OrreryUI/Kit/ListRow.swift` thêm `ListRowStyle.rail{Host,Project,Worktree,Agent}` (32 / 28 / 42 / 24), `ListRowTint.rail` (chọn 7.5% / 9%, hover 4.5% / 5.5% theo `Dim.Tint`), `.subtitle(_:)`; `FeatureRail/Views/RailRowView.swift:44-65` chọn style theo loại hàng, worktree 2 dòng (tên + "N sessions", thêm ", worktree" khi linked) bo 10; thụt 10 giữ. `RailRowInteractions.swift:76` nút icon dùng tint rail. `RailView.swift:57` offset divider theo `DividerLook.hit`.
- 13 icon trạng thái: `OrreryUI/Kit/StatusMark.swift` (vòng cung 12 bước, 100 ms mỗi bước, Reduce Motion thì vòng tĩnh), `StatusBadge.swift` `StatusIcon` dùng nó cho working; `Icon.swift`: waiting = `questionmark.bubble` (`.questionBubble`), done = `checkmark`. Chữ / nhãn a11y luôn kèm.
- 24, 25 chat + composer: `FeatureWorkspace/Views/ChatView.swift` (cột max 736 canh giữa, lề 12 / 16, chữ 14 dòng 1.625, tin user 80% bo 14 canh phải), `Model/ChatMetrics.swift`; `OrreryUI/Kit/TextField.swift` `PromptBox` bo 14 đệm 6 chữ 14, `ComposerSendButton` (nút icon tròn 28, `accessibilityLabel` + `.help`, tắt khi chưa gửi được).
- 26 divider: `OrreryUI/Kit/DividerChrome.swift` (vạch 1px seam, hover trễ 200 ms hiện dải 10 rộng 6% / kéo 14% + vạch accent 2, `delayedHover`), dùng trong `SplitDivider.swift` và `FeatureWorkspace/Views/Canvas/CanvasDivider.swift` (bỏ grip 3 chấm, hết 3 vi phạm raw-style cũ ở file này).
- 27: `FeatureWorkspace/Model/PaneFocusDim.swift`, áp ở `WorkspaceView.swift:68`: pane terminal (session / shell, mode terminal) của nhóm không focus khi có >= 2 nhóm mờ 0.9; chat / Changes / Files / Log không mờ.
- Lệch 10 OP10: `Localizable.xcstrings` `chat.composer.file` = "file", `chat.composer.command` = "command" / "lệnh" (ký hiệu do icon `at` / `slash`).
- Token mới: `OrreryUI/Theme/Dim+Workspace.swift` (`Dim.RailRows`, `Dim.StatusMark`, `Dim.TermFit`, `Dim.ChatSend`). Chuỗi mới: `rail.worktree.session`, `rail.worktree.sessions` (en + vi, chèn đầu khối `strings`).

## Test thật (bản sao `scratchpad/macc2`, đã xoá)

`swift build --build-tests -j 4`: Build complete. `swift test --skip-build --no-parallel` (ORRERY_FONTS_DIR): OrreryUITests 240, OrreryUISnapshotTests 28, SceneSnapshotTests 14, FeatureWorkspaceTests 96, FeatureRailTests 62, FeatureTerminalTests 47, AppShellTests 167, 0 lỗi.
Test mới: `OrreryUITests/WorkspaceOrcaMetricsTests` (10: tab, vạch ngăn, mark, 12 bước, divider, style rail, tint, default terminal chỉ khi chưa lưu, contrast, chip), `FeatureWorkspaceTests/ChatOrcaTests` (5), `FeatureTerminalTests/TermOrcaTests` (6). Sửa `FeatureRailTests/RailInteractionTests` (chuẩn 280).
`node scripts/mac-arch-check.mjs`: 41 -> 25 vi phạm, không thêm mới (phần giảm một nửa do B3 / C2). `node scripts/index-check.mjs` xanh sau khi có report này.

## Baseline đổi cố ý, chờ duyệt (đã ghi đè)

- `Tests/SceneSnapshotTests/baseline/rail--{galaxy,orrery-dark,orrery-light}--{en,vi}--1280.png` (6): rail 280, hàng 28 / 24, thẻ worktree, mark mới.
- `Tests/SceneSnapshotTests/baseline/app-rail--{galaxy,orrery-dark,orrery-light}--{en,vi}--1280.png` (6): cùng lý do (có rail).
- `Tests/OrreryUISnapshotTests/__Snapshots__/KitSnapshotTests/testButtonStates.{galaxy,orrery-dark,orrery-light}.png` (3): tab mới + vòng cung working.

## Treo / cần chủ nhân biết

- `SettingsModel.defaultFontSize` (FeatureSettings, file của B3) vẫn 13: hiển thị mặc định trong Settings và "đặt lại" có thể về 13. Đã vòng qua bằng `register(defaults:)` nên app dùng 14 khi chưa lưu. B3 / main nên đổi hằng đó thành `Int(Dim.Terminal.fontSize)`.
- Tab active dùng `chrome.tintSelected` của theme (như win); trong snapshot theme dark ra tông nâu cam, cần duyệt bằng mắt.
- Chưa QA tay: hover trễ 200 ms, kéo divider, Reduce Motion, tab dài > 220 bị cắt, dấu tiếng Việt chồng trên terminal thật (line fit tính theo font code đang dùng, glyph rơi về font dự phòng thì bỏ qua).
- Nút Gửi composer vẫn tắt (chat mac chỉ xem, chờ nối core).
- Mark spinner chạy `TimelineView` 10 Hz mỗi icon working; tạm dừng khi cửa sổ ẩn. Nếu rail có nhiều session working mà thấy nặng thì gom một nhịp chung.
- Peek rail (`RailModel+Shell.swift:106`) vẫn tính y bằng `Size.row`, lệch nhẹ so với hàng 24 / 28 mới (chỉ vị trí gợi ý phím).
