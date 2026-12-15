# WP MC-F1 report: feature/settings (xong 2026-12-16)

Trạng thái: merge tay vào main tree (hunk `AppGraph`, `AppNav`, `MainActivity` thêm tay), chưa commit. `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh: 1224 test, 0 fail (sau khi cộng B8). Biên dịch lần đầu không có lỗi. Ảnh Roborazzi record mới (chỉ màn settings): `settings_main_{light,dark}_{en,vi}`. Chưa thử emulator. Việc treo: `ClipTile` của B8 chưa đặt vào settings (gọi `graph.clip.Tile(machineId, onToast)`); `ChoiceSheet` chưa có ảnh riêng; ngôn ngữ per-app chỉ áp từ API 33.

## File (dưới `apps/android/app/src/main/`, test dưới `apps/android/app/src/test/`)

Mới:
- `kotlin/.../core/kit/SettingsRow.kt` (`SettingsGroup`, `SettingsDivider`, `SettingsRow`, `SwitchRow`), `core/kit/ChoiceSheet.kt` (`Choice`, `ChoiceSheet`), `core/theme/TextScale.kt` (`ProvideTextScale`).
- `feature/settings/api/SettingsApi.kt` (`Appearance`, `SettingsEntry`, `SettingsExtras` = slot security / update, ẩn khi null cho MC-F2 / F3).
- `feature/settings/domain/SettingsModel.kt` (resolveTheme / resolveLanguage / resolveAppearance, bước cỡ chữ 85 / 100 / 115 / 130%, `SettingsSource`, `PairedRow`).
- `feature/settings/data/RemoteSettingsSource.kt` (viewPrefs + AppPrefs.textScale + host), `AndroidLocaleApplier.kt` (`LocaleManager`, chỉ API 33+).
- `feature/settings/ui/{SettingsViewModel,SettingsScreen,SettingsSections,SettingsLabels}.kt`, `feature/settings/di/SettingsModule.kt`.
- `res/values{,-vi}/strings_settings.xml` (11 key), còn lại dùng lại `strings_arb.xml`.
- Test: `feature/settings/domain/SettingsModelTest`, `ui/{SettingsFixtures,SettingsViewModelTest,SettingsScreenTest,SettingsScreenshotTest}`, `data/AndroidLocaleApplierTest`.

## Hunk file dùng chung
- `core/di/AppGraph.kt`: import `SettingsModule` + `val settings: SettingsModule by lazy { SettingsModule(host, machines, viewPrefs, prefs, appContext) }` sau `workspace`.
- `core/nav/AppNav.kt` `workspaceSlots`: `settings = { machineId -> graph.settings.Body(machineId) }` (thay `ComingSoon`; import `ComingSoon` vẫn dùng cho inbox). Lưu ý: diff của file này còn chứa thay đổi có sẵn từ P-B / C1 / E2.
- `MainActivity.kt`: theme lấy từ `graph.settings.appearance` (thay `graph.prefs.theme`), `LaunchedEffect(language)` gọi `applyLanguage`, bọc `ProvideTextScale`.
- Không sửa `AndroidManifest.xml`: `localeConfig` + `locales_config.xml` (en, vi) đã có sẵn.

## Hành vi / quyết định
- Nguồn theme + language = `graph.viewPrefs` (`view_prefs.json`, cùng file và giá trị auto / system / light / dark, auto / vi / en như Flutter, nên giá trị cũ tự dùng lại). `AppPrefs.theme` không còn được đọc; `AppPrefs.textScale` giờ được áp thật.
- Follow desktop đã port: theme lấy `hello.theme.mode`, locale lấy `hello.locale` của máy đang live.
- Language: `LocaleManager.applicationLocales` (không có appcompat trong dự án). API 26-32 chưa áp được ngôn ngữ (no-op); cần thêm appcompat hoặc wrap `attachBaseContext` nếu muốn.
- `applyLanguage(null)` bị bỏ qua tới khi từng có giá trị cụ thể, tránh xoá locale hệ thống lúc viewPrefs chưa load xong.
- Push: 2 hàng switch disabled, chữ "Arrives in a later update" (MC-D1). Security / update: slot ẩn.
- Máy đã ghép: bấm hàng -> ConfirmDialog (danger) -> `host.forget`; forget máy đang xem thì gọi back qua `OnBackPressedDispatcher`.
- Connection: `LinkPill` + role (từ `hello.role`). About: version từ `BuildConfig.VERSION_NAME`.

## Khác Flutter
- Thêm cỡ chữ (segmented 4 bước), connection, danh sách máy đã ghép + forget, role. Không có ClipTile (MC-B8), PushTile / SleepTile thật (MC-D1), lock (MC-F2), update (MC-F3).
- Không có test Flutter riêng cho appearance_rows để port (chỉ `wp32_test` kiểm "Phone default" x2 và `settings-list`); các ý đó nằm trong `SettingsScreenTest`.

## Bước tiếp theo
1. `cd apps/android && ./gradlew -Porrery.skipRust=true :app:testDebugUnitTest --tests '*settings*'` sửa lỗi biên dịch (rủi ro: `OrreryChip` tham số, `Orrery.type.body`, import thừa trong `SettingsSections.kt`, Robolectric `LocaleManager`).
2. `:app:recordRoborazziDebug` rồi `:app:testDebugUnitTest :app:verifyRoborazziDebug :app:assembleDebug`.
3. Kiểm emulator (đổi theme, language, forget) theo brief.
4. Nếu cần: Roborazzi cho `ChoiceSheet` (chưa có shot riêng).
