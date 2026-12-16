# mac appearance: theme, font, zoom, motion (WP-06.11)


- `Theme/UIZoom.swift`: `UIZoom.{clamp,next,factor,percent}` khớp `host-core::appearance` (level `[-3, 3]` bước 0,5, hệ số 1,2^level), `Environment(\.uiScale)` đặt trong `.themed(store)`. Pref `ccm.zoom` (UserDefaults Double; chưa có FFI để ghi chung `shell-appearance.json` như win).
- `Fonts/FontSelection.swift`: `Fonts.selection` (global có khoá: ui id, code id, scale), `Fonts.choices(kind)` (system, Menlo + Courier New cho code, 19 họ bundled), `Fonts.ui(size:weight:)`, `Fonts.code(size:weight:scaled:)`. `system` = bản đang chạy (ui `NSFont.systemFont`, code JetBrains Mono bundled rơi về SF Mono / Menlo).
- `ThemeStore`: `uiFontId` / `codeFontId` (pref `ccm.font.ui` / `ccm.font.code`, id lạ về `system`), `applyZoom(.zoomIn/.zoomOut/.reset)`, `zoomPercent`, `scale`, `typeRevision` (tăng khi đổi font / zoom), `onCodeFont` (AppController nối `TerminalRegistry.refreshFonts`), `motionPref` (`ccm.next.motion`). `View.typeTracked()` (KitText, KitButton, CountBadge, CodeLineRow) đọc `typeRevision` để vẽ lại.
- `TypeStyle.font` / `nsFont`: size x `scale` cho chữ ui; `mono` / `monoSmall` chỉ đổi họ font, không nhân zoom app (code có zoom riêng, hàng code cao cố định `Size.codeRow`). Chưa nhân `scale` vào `Space` / `Size` / `Radius` (hằng tĩnh).
- Lệnh `CommandId.zoomIn / zoomOut / zoomReset` (⌘= ⌘- ⌘0) trong menu View (`MainMenu.legacy`), `AppModel+Pages.performTool` gọi `theme.applyZoom`; `ZoomHud(percent:)` ở `RootView`.
- Settings > Giao diện (`FeatureSettings/SettingsPagesAppearance.swift`): theme, Motion (`Segmented` Full / Reduced / Off), zoom (- % + Reset), font giao diện, font code (`MenuField`), cỡ chữ terminal. Ngôn ngữ ở trang General (`ccm.mac.lang.v1`); đổi ngôn ngữ dựng lại menu qua `languageRevision` (`MainMenuTests.testLocaleChangeRebuildsTitles`).
- Test: `OrreryUITests/AppearanceTests`, snapshot `OrreryUISnapshotTests/ThemeSnapshotTests` (28 id + 4 alias `nebula` `aurora` `dawn` `console-next`).
