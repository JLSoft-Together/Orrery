# MAC-1220 gate 8 (HEAD 3b2a6825)

## Kết quả
- mac-core: up to date. swift build --build-tests: ok.
- swift test --no-parallel: 1382 passed, 14 failed (1396 test case).
- mac-arch-check: scanned 751 files, 25 violations (đều loại raw-style `.frame(width/height...)` / `.font(` ở FeatureUsage, FeatureGit, FeatureWorkspace Canvas, FeatureDisk History, Router Shell; chưa đối chiếu với lần gate trước).
- index-check: ok 144 file, 0 lỗi.
- npm run qa --no-cargo --no-native: 25 file đổi, 0/0 pass (không có gì để chạy).

## Test fail
1. MonitorSceneTests.testInbox: 6 ảnh (orrery-light, orrery-dark, galaxy, mỗi loại vi + en), match 49% đến 57%. Do Inbox thêm tiêu đề section. Đã ghi baseline mới (ORRERY_SNAP_RECORD=1) và chạy lại xanh. 6 file `apps/mac/Tests/SceneSnapshotTests/baseline/inbox--*--1280.png` đổi, chờ chủ nhân duyệt.
2. OrreryUISnapshotTests, 13 test, chỉ biến thể galaxy (orrery-light, orrery-dark vẫn xanh): KitGeom testChartsAndSmall, testMarkdown, testQr; Kit testButtonStates, testCodeLines, testKitGallery, testSyntaxNotesAndConfirm; KitTable testOutlineExpanded, testTableDefaultAndSelected (2 ảnh), testTableEmpty; KitWidget testColorPickerAndZoom, testControlsGallery, testTreeAndSideSheet. KHÔNG ghi baseline.

## Phân tích galaxy
Ảnh lỗi: /var/folders/_w/f0xvbrpx375dxmy9t42w6cpm0000gn/T/Kit*SnapshotTests/*.galaxy.png. So testButtonStates: baseline nền đen, nút Secondary/Ghost/chip có nền panel tối. Ảnh mới nền trắng (canvas trong suốt khi render), `.surface` và `.well` mất nền (Ghost, All, List, session gần như chìm, chữ sáng trên nền trắng), riêng phần có màu riêng (Primary, Danger, Focus ring) giữ nguyên.

Nguyên nhân: `ThemeStore.starsPanels` mặc định `true` (ThemeStore.swift:64) và `loadLook` đọc `ccm.starsPanels != "0"` (ThemeStore+Look.swift:38), tức pref chưa bật vẫn là bật. `panelsClear = starsPanels && starsOn`, galaxy có `starsOn` nên `surfaceColor(.surface|.well)` trả alpha 0, `terminalPalette` nền alpha 0. Density mặc định `.regular`, clearTerm mặc định false: không liên quan.

Kết luận: đổi hành vi mặc định của galaxy, không phải lỗi render. Khớp thiết kế web cũ (`.code_index/mac-settings-theme.md` dòng 17: sao lộ qua panel, mặc định như web `not [data-stars-panels=off]`). Nhưng: (a) ảnh test không có SkyBackdrop nên thấy nền trắng, baseline cũ không còn đại diện; (b) chưa kiểm bằng mắt trên app thật; (c) nếu chủ nhân muốn galaxy giữ panel đặc khi chưa bật, đổi default `starsPanels = false` và `loadLook` thành `== "1"`.
Cần chủ nhân chọn: giữ default true (rồi cho test galaxy bật `starsPanels=false` hoặc dựng backdrop trong test, sau đó ghi baseline) hoặc đổi default false.

## Ghi chú
- `git status` cuối có `Tests/OrreryUISnapshotTests/PaneChromeSnapshotTests.swift` đang modified, không phải do gate này.
