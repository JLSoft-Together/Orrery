# MAC-BASE-1220 report

## Kết quả
- Core mac dựng lại: `JIN_MAX_THREADS=4 node scripts/mac-core.mjs` (arm64, debug, e2e) exit 0; `swift build --build-tests -j 4` không lỗi compile.
- `swift test` (serial, `--skip-build`): mọi target xanh sau sửa. Lần chạy `--parallel` có 2 crash (`WindowLifecycleTests`, `PaletteKeysTests`, nil IUO do cửa sổ) và 2 test timing `OrbitTests` đỏ; chạy serial thì xanh, không đổi code.

## Đã sửa
- `apps/core/crates/ffi-swift/src/handle.rs:76` `CoreHandle.attach` gọi `host_core::preview::ipc::install` (mac chưa từng cài: Git / files / changes-watch báo "preview gate not ready"). Test `apps/mac/Tests/OrreryBridgeTests/CoreIpcInstallTests.swift` (trước attach bị từ chối, sau attach không).
- Theme: `Themes.swift` thêm `neutralLight` / `neutralDark` / `neutral(dark:)`; `ThemeStore.swift:127` mặc định theo giao diện hệ thống khi chưa lưu; `ThemePicker.swift` card `neutral` lên đầu. Test `ThemeStoreTests.testUnsavedThemeDefaultsToNeutralAndSavedIsKept`, cập nhật `ThemeAndStringsTests`, `SettingsAppearanceTests`, `SettingsAppearanceAXTests` (23 card).
- Font: `FontCatalog.swift` đọc thêm mảng `app` (Geist); `FontSelection.swift` `defaultId`; `ThemeStore.swift:114-115` dùng `geist` / `geist-mono` khi chưa lưu. Test `AppearanceTests` (+2 test, đổi số), `FontRegistryTests` (20 họ).
- Snapshot cũ giữ nguyên: helper `SnapDefaults` (OrreryUISnapshotTests, SceneSnapshotTests, FeatureGitTests) ghim font `system`; `DataSceneTests` ghim theme orrery-dark cho model settings.

## Baseline chờ duyệt (file mới, chưa duyệt)
- `OrreryUISnapshotTests/__Snapshots__/ThemeSnapshotTests/testEveryThemeIdAndAlias.neutral-{dark,light}.png`
- `OrreryUISnapshotTests/__Snapshots__/GeistDefaultSnapshotTests/*.png` (neutral + Geist / Geist Mono)

## Kiểm
- Mục 4: có (đã sửa như trên). Mục 5: mac không có watcher cho Changes / Git Log (`GitLogModel.drive` bỏ qua `.watch`, Changes refresh tay), nên không có lỗi handle drop; thiếu tự refresh là việc riêng. Mục 6: toast pane rảnh đi qua core (`NoticeReplySpec` -> `FfiNoticeReply.send` -> `send_checked` hỗ trợ idle), không cần sửa; chưa kiểm sống trên app thật.

## Còn treo
- Neutral chưa nằm trong `ThemeId.core` (giữ 3 theme core để khỏi nhân baseline).
- Mac chưa gửi `ccm:locale` cho core như Windows (hộp thoại core theo ngôn ngữ UI).
- `mac-arch-check` còn 28 cảnh báo cũ (`\.frame(width:` raw), không thuộc gói này.
