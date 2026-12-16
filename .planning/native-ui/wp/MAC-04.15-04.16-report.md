# MAC-04.15 + WP-04.16 (nửa mac): báo cáo

Ngày 2026-12-16. Chưa commit. Không đụng `apps/win`, `core-syntax`, `ui-base`, `core-vm`.

## Làm được

### WP-04.16 mac
- `OrreryUI/Kit/Feedback.swift`: port thuần Swift của `core_vm::feedback` (`Feedback.phase / shown`, `FeedbackPending` với `nextChangeMs`, `FeedbackPhase`), mốc 100 / 1000 / 3000 / +200 có test. `FeedbackWait` (`@Observable`, redraw đúng mốc), `KitTimer.delayed` / `KitTimer.every` (timer duy nhất, feature không tự đặt).
- `KitButton(feedback:)` (khoá click từ 100 ms, spinner từ 1200 ms, bề rộng giữ nguyên bằng nội dung `opacity 0`), `DialogCard(feedback:step:)` (chặn Esc / scrim, spinner + nhãn bước ở chân), `KitList(feedback:)` (mờ, chặn hit-test, spinner góc phải).
- Lint: `RailModel+Peek.swift` x2 vào `scripts/lint-feedback.allow` (hover delay, cùng lý do win; 1 dòng cho cả file, thay 4 dòng cũ). `SettingsModel` flash qua `KitTimer.delayed`. `UpdateModel` poll qua `KitTimer.every` (đủ, không phải allow). `node scripts/lint-feedback.mjs`: 0 vi phạm (cả win).

### WP-04.15 mac
- ffi `theme_chrome(key, custom_json, random_json) -> Option<ChromeDto>` và `theme_pane(key) -> PaneDto` (`ffi-swift/src/theme.rs`, export trong `lib.rs`), tách `resolved_map` dùng chung với `theme_resolve`. Typealias `ChromeDto` / `PaneDto` + `ThemeBridge.chrome / pane`.
- `Theme/Elevation.swift`: `ElevationChrome` (shadow / ring theo bảng core), `ChromeElevationModifier` + `.chromeElevation(_:)`, `Environment(\.elevationChrome)`. `Theme/PaneChrome.swift`: `PaneChrome` + `PaneColors`, `Environment(\.paneChrome)`. `ThemeStore.chrome / pane` cập nhật cùng `id` / custom / random, `.themed(store)` đặt env. Không rẽ nhánh id theme.
- `Kit/PaneKit.swift`: `PaneCard`, `PanePillTab` (tên `PaneTab` đã có ở Router).

## Lệch spec / lưu ý
- `theme_chrome` có thêm 2 tham số `custom_json`, `random_json` (spec chỉ `key`): custom / random theme có ink / accent riêng, nếu chỉ theo key thì chrome sai.
- `Panel` / `ElevationModifier` CHƯA đổi sang chrome. Con thử đổi: lệch snapshot cũ `KitSnapshotTests.testSyntaxNotesAndConfirm` (2), `KitWidgetSnapshotTests.testControlsGallery` (orrery-light), `ThemeShapeSnapshotTests.testEveryLegacyThemeShape` (nhiều theme sáng). Vì lệnh "không ghi đè snapshot cũ", con giữ bản cũ và thêm `.chromeElevation` song song. Chủ nhân duyệt thì đổi 1 chỗ (`Panel.swift` `ElevationModifier.body` dùng `ChromeElevationModifier`) rồi record lại snapshot cũ.
- `SideSheet` / `Tabs` còn shadow tự vẽ (sheet đổ ngang x -4, tab shadow 1px): không khớp 3 mức chrome, để nguyên.
- SwiftUI `.shadow` không có spread: floating (spread -8) vẽ với blur 32 / dy 12, bỏ spread. Hằng hình học bóng hardcode (chưa có DTO), có test khoá giá trị.
- Chưa feature mac nào truyền `feedback:` (như win: Kit sẵn, feature chuyển dần).
- Trong ảnh snapshot mới, bóng floating hiện phía trên thẻ: do host `NSHostingView` không có window trong test (cùng harness với `ThemeShapeSnapshotTests`); cần mắt chủ nhân xác nhận hướng bóng khi chạy app thật.

## Test
- `cargo test --locked -j 3 -p ffi-swift`: xanh (34 unit gồm 3 test mới: chrome mọi variant, chrome khớp `Chrome::of`, pane khớp shape). `cargo clippy --locked -j 3 -p ffi-swift --no-deps --all-targets -D warnings`: sạch.
- `node scripts/mac-core.mjs --force`: build xcframework ok.
- `swift test` (apps/mac): xanh toàn bộ (0 failure), gồm `FeedbackTests` (9), `ElevationChromeTests` (5), `PaneChromeSnapshotTests` (3, mới).
- `node scripts/lint-feedback.mjs`: 0 vi phạm. `node scripts/index-check.mjs`: ok 119 file.
- `scripts/layer-rules*.test.mjs`: không có trong repo, bỏ qua. Không thêm hàm facade (ffi gọi thẳng `ui_base`).
- Không build release / không chạy app.

## Ảnh chờ duyệt (mới, đã record, không ghi đè ảnh cũ)
`apps/mac/Tests/OrreryUISnapshotTests/__Snapshots__/PaneChromeSnapshotTests/`
- `testPaneCard.pane-card-orrery-dark.png`, `testPaneCard.pane-card-orrery-light.png`
- `testPillTab.pill-tab-orrery-dark.png`, `testPillTab.pill-tab-orrery-light.png`
- `testThreeElevationLevels.elevation-orrery-dark.png`, `testThreeElevationLevels.elevation-orrery-light.png` (hairline / raised / floating)

Ảnh tạm: không có (con chỉ xem 1 ảnh elevation mới ở thư mục snapshot, không tạo ảnh ngoài repo).

## File
Mới: `apps/mac/Sources/OrreryUI/{Kit/Feedback.swift,Kit/PaneKit.swift,Theme/Elevation.swift,Theme/PaneChrome.swift}`, `apps/mac/Tests/OrreryUITests/{FeedbackTests,ElevationChromeTests}.swift`, `apps/mac/Tests/OrreryUISnapshotTests/PaneChromeSnapshotTests.swift` + `__Snapshots__/PaneChromeSnapshotTests/`, `.code_index/mac-feedback.md`.
Sửa: `apps/core/crates/ffi-swift/src/{theme,lib}.rs`, `apps/mac/Sources/OrreryBridge/ThemeBridge.swift`, `apps/mac/Sources/OrreryUI/Kit/{Button,Dialog,ListRow}.swift`, `apps/mac/Sources/OrreryUI/Theme/ThemeStore.swift`, `apps/mac/Sources/FeatureSettings/{SettingsModel,UpdateModel}.swift`, `scripts/lint-feedback.allow`, `.code_index/{mac-appearance,mac-ffi-gaps,README,_meta}.md`.
