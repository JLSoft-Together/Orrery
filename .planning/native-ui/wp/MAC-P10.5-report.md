# MAC-P10.5 phần còn lại: consumer density / clearTerm / starsPanels, Tips, snapshot theme-grid

Ngày 2026-12-20. Trạng thái: xong phần code + test; chờ chủ nhân duyệt ảnh và kiểm bằng mắt trên app thật.

## Đã làm

- Density: `OrreryUI/Theme/Density.swift` (compact / regular / comfy, env `\.density` đặt trong `themed`). Tỉ lệ lấy từ `density.css` legacy: hàng rail 40/48/56 (`ListRow` kiểu rail nhân `rowFactor`), head pane 30/34/38 (`paneHeadHeight()` ở Git và Files), padding hàng Settings 6/9/12 (`SettingsRow`).
- starsPanels: chỉ có hiệu lực khi `starsOn`; `.surface` và `.well` thành alpha 0 trong `SurfaceModifier` (qua `ThemeStore.surfaceColor`), sao của `SkyBackdrop` lộ qua panel và terminal.
- clearTerm: `.well` thành màu canvas, nền terminal alpha 0 (`ThemeStore.terminalPalette` truyền từ `RootView`, `retheme` khi `terminalClear` đổi).
- Nối: `AppearancePrefs.onLook` -> `ThemeStore.applyLook` (nối ở `SettingsModel.init`); `ThemeStore.init` đọc lại 3 key để frame đầu đúng.
- Tips: đã nối đủ từ trước (`AppModel+Tips`: chuột qua `perform(via: .mouse)`, phím qua `KeyMonitor` / `MenuTarget`, focus pane / tab qua observation, toast `showToast` 10 giây, nút "Đã hiểu"). Không cần sửa.
- Dialog Update / WhatsNew / Shortcuts: `SettingsDialogLayer` đã nằm ở overlay `RootView` (cửa sổ chính), không còn trong cửa sổ Settings. Không cần sửa.
- Snapshot: scene `settings-theme-grid` (Settings > Giao diện, galaxy model) 3 theme x vi / en, baseline ghi ở `apps/mac/Tests/SceneSnapshotTests/baseline/settings-theme-grid--*.png`.

## Test

- Build theo từng target (build full vướng lỗi `KeyMonitor.swift:172 renameFocusedTab` của gói P5.13 đang sửa dở, không phải của gói này).
- `xcrun xctest` trực tiếp: OrreryUITests 6 ca xanh (gồm `ThemeLookTests` mới 3 ca), FeatureNotifyTests 107 ca xanh (gồm `testAppearancePrefsPushLookToThemeStore`), SceneSnapshotTests 15 ca, 6 fail đều là `inbox--*` (gói P4.14 đang đổi Inbox), `settings-theme-grid` xanh.
- `npm run qa -- --no-native --no-cargo` 6/6 pass; `mac-arch-check` 25 vi phạm (max 25).
- Full `swift test` chưa chạy được vì build full đang vỡ do gói khác.

## Chờ chủ nhân duyệt

- 6 ảnh baseline `settings-theme-grid--{orrery-light,orrery-dark,galaxy}--{vi,en}--1280.png`.
- Nền terminal alpha 0 với SwiftTerm và sao xuyên panel chưa kiểm bằng mắt trên app thật (không chạy app).
- Chưa đổi: tab strip và pane head của workspace (file gói P5.13), `RailIconButton`.
