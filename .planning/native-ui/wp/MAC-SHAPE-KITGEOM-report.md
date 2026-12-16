# MAC-SHAPE-KITGEOM: báo cáo (WP-04.14 nửa mac, zoom chung, kit mac QR / Markdown / Chart)

Ngày 2026-12-16. Chưa commit.

## Làm được
- A. Shape theo theme: `Theme/Shape.swift` (`ThemeShape` dựng từ `ShapeDto`, `Environment(\.shape)`, `ShapeCardModifier`, `.shapeLabel()`), `Theme/ShadowCss.swift` (parse `cardShadow` CSS: `rgb(r g b / a)`, `rgba()`, hex 6 / 8, bỏ `inset`; lớp ring = blur 0 và spread > 0 vẽ `strokeBorder`, lớp còn lại `.shadow`), `ThemeCatalog.shape(for:)` cache, `ThemeStore.shape` cập nhật khi đổi `id`, `.themed(store)` đặt env, `ThemeBridge.shape(key:)` + typealias `ShapeDto`. `Card` dùng `ShapeCardModifier`.
- B. Zoom chung: `ffi-swift/src/shell.rs` thêm `appearance_zoom(data_dir) -> f64`, `set_appearance_zoom(data_dir, level) -> f64` (clamp `host_core::appearance::clamp_zoom`, giữ field khác của `shell-appearance.json`). Mac: `Theme/ZoomStore.swift` (`ZoomStore`, `ZoomMigration`), `ThemeStore(zoomStore:)`, `OrreryBridge.CoreZoomStore`, `AppShell/Core/SharedZoomStore.swift`, `AppController.launch` nối theo `InstancePolicy.dataDir`. Migrate 1 lần: key `ccm.zoom` trong UserDefaults chỉ đổ sang file chung khi file chung còn 0, rồi xoá key cũ. Không có `zoomStore` (test) thì vẫn UserDefaults.
- C. Kit QR / Markdown / Chart: `ffi-swift/src/kit_geom.rs` (14 hàm `kit_*` + DTO) bọc `core_vm::{qr,markdown,chart}`; `OrreryBridge/KitGeomBridge.swift`; Swift `Kit/QR.swift` (`QrModel`, `KitQR`), `Kit/Markdown.swift` (`MarkdownModel`, `KitMarkdown`, `WeightedRow`), `Kit/Chart.swift` (`KitChartSpec`, `ChartModel`, `KitChart`), `Kit/ChartSmall.swift` (`KitSparkline`, `KitGauge`, `KitHeatmap`). Id E2E khớp win: `kit.qr.<name>` (+ `.label` `.payload`), `kit.markdown.<name>` (+ `.<i>.heading|code|table`), `kit.chart.<name>` (+ `.plot` `.table`), `kit.sparkline|gauge|heatmap.<name>`, `kit.gauge.<name>.fill`. VoiceOver: QR (label, không đọc payload), chart (label + value tóm tắt bảng chữ thay thế), gauge (% + mức), heatmap, sparkline, heading trait header, code block đọc nguyên khối. Token mới `Size.qrModule = 5`. 15 chuỗi `kit.*` en + vi trong `Localizable.xcstrings`.

## Lệch spec / lưu ý
- Frame mac giữ hằng `Radius`: `FRAME_SHAPE` của core là card 18 / control 12, trong khi kit mac chạy card 12 / control 8 / dialog 18. Để không vỡ baseline, `ThemeShape` chỉ lấy radius từ DTO khi theme có shape riêng (`cardShadow != nil`, tức 15 theme cũ); palette next dùng hằng mac. Gap / density / nhãn vẫn lấy từ DTO. Cần chủ nhân chốt: đồng bộ mac lên 18 / 12 (đổi mọi baseline) hay giữ.
- Mới nối `Card` vào `Shape`. `Panel`, `Tabs`, `KitText` (nhãn mono / chữ hoa của console) chưa đổi vì sẽ đổi baseline `ThemeSnapshotTests` / `KitSnapshotTests` (không re-record snapshot cũ). Nối tiếp ở bước duyệt G3.
- Không có "shadow* hiện có" dạng chuỗi CSS ở mac (mac dùng `Palette.shadowSmall` / `shadowFloating`), nên parser CSS là mới; frame vẫn dùng 2 giá trị đó.
- `xcodegen` / `project.yml` không đụng. `QrRunDto` đã Equatable sẵn từ binding.
- Spec nhắc `Sources/OrreryUI/Kit/{QR,Markdown,Chart}.swift`: thêm `ChartSmall.swift` (tách theo luật 400 dòng, tương ứng `chart_small.rs`).

## Baseline snapshot lần đầu (ghi bằng `SNAPSHOT_TESTING_RECORD=missing`, chờ chủ nhân duyệt G3)
- `Tests/OrreryUISnapshotTests/__Snapshots__/ThemeShapeSnapshotTests/`: `testEveryLegacyThemeShape.{light,dark,xcode-light,xcode-dark,github-light,github-dark,solarized-light,solarized-dark,islands-light,islands-dark,monokai,dracula,material,one-dark,console}.png` (15) và `testFrameThemesForComparison.{orrery-light,orrery-dark,galaxy}.png` (3).
- `__Snapshots__/KitGeomSnapshotTests/`: `testQr`, `testMarkdown`, `testChartsAndSmall` x `{orrery-light,orrery-dark,galaxy}` (9).
- Snapshot cũ không đổi (không re-record). Ảnh tự chụp ngoài baseline: không có.

## Test
- `cargo test --locked -j 4 -p ffi-swift`: xanh (31 unit gồm `zoom_round_trips_and_clamps`, `zoom_keeps_bounds`, 4 test `kit_geom`; tests tích hợp xanh). `cargo clippy --locked -p ffi-swift --no-deps --all-targets -D warnings`: sạch. (`cargo fmt --check` báo lệch ở `benches/term_hot.rs`, có từ trước, không thuộc WP.)
- `node scripts/mac-core.mjs --force` rồi `swift test` trong `apps/mac`: toàn bộ xanh (`Test Suite 'All tests' passed`). Test mới: `ShapeTests` (7), `ZoomStoreTests` (6, gồm round-trip file thật `shell-appearance.json`), `KitGeomModelTests` (8), snapshot `ThemeShapeSnapshotTests`, `KitGeomSnapshotTests`. Không chạy xcodebuild.
- `node scripts/mac-arch-check.mjs`: 0 violation. `node scripts/lint-ui-strings.mjs`: 0 vấn đề. `node scripts/index-check.mjs`: sạch (114 file).
- Chưa kiểm: so ảnh trực quan trên Windows; `tokens-verify.mjs --cdp`; VoiceOver thật.
