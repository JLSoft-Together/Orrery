# mac-settings-page: Settings là trang trong cửa sổ chính (MAC-ORCA-D2)

Report: `.planning/native-ui/wp/MAC-ORCA-D2-report.md`. Quyết định: `.planning/native-ui/DECISIONS.md` mục 2026-12-20. Pref: `mac-settings-prefs.md`, theme: `mac-settings-theme.md`.

| File | Vai trò |
|---|---|
| `FeatureSettings/SettingsRegistry.swift` | `SettingsPage` 10 trang: general, appearance, terminal, notify, shortcuts, remote, telegram, devices, agents, about; `SettingsNavGroup` chia 4 nhóm trên nav; `aliases` map id cũ (connect / phone -> remote; github, integrations, deepseek, accounts, workspace -> agents; editor, data, disk, backup, access, help, reminders); `SettingsEntry` (labelKey, detailKey, longKey, advanced, gate remote / devices); `search` khớp nhãn trước rồi mô tả, en + vi |
| `FeatureSettings/SettingsTabs.swift` | `SettingsPage.tabs`, `firstTab`, `gate`, `tab(of: entry)` (thuần, id tab trùng Windows khi cùng nghĩa) |
| `FeatureSettings/SettingsTabBar.swift` | Thanh tab chữ + gạch chân, xuống hàng khi hẹp, mũi tên / Home / End, `kit.tab.settings-<id>`, số đếm phones / routes / templates |
| `FeatureSettings/SettingsIndex.swift` | Bảng mục theo trang; `.pref(id)` lấy label từ `PrefDefs`, mô tả `set2.short.<id>` |
| `FeatureSettings/SettingsGate.swift` | Khoá theo mục (`SettingsGateKind`), không khoá cả trang; `load` map id cũ trong `ccm.settings.page` |
| `FeatureSettings/SettingsModel.swift` | `tab` (đổi trang thì về tab đầu), `setTab`, `tabCount`, `pageLock`; `advancedOpen`, `navigate(to:)` deep link mở đúng trang + tab rồi flash, `trimmedQuery`, `hitCounts` |
| `FeatureSettings/SettingsView.swift` | `SettingsNav` (hàng Quay lại, ô tìm, 4 nhóm có tiêu đề, cuộn dọc), `SettingsContent` (tiêu đề + tab nằm ngoài vùng cuộn, đổi trang / tab thì cuộn về đầu, kết quả tìm / rỗng), `SettingsView` |
| `FeatureSettings/SettingsLayoutKit.swift` | `SetGroup` (tiêu đề 15/600 + thẻ bo 14), `SetAdvanced` (gập, id `kit.button.settings-advanced-<page>`), `SetPageHeader` (`kit.text.settings-title`), `SetLockNote` |
| `FeatureSettings/SettingsPages*.swift`, `Pages/SettingsPagesWork.swift`, `Shortcuts/ShortcutsPage.swift` | Trang từng mục; Điện thoại / Telegram / Android ở `SettingsPagesRemote.swift` (`mac-settings-connect.md`) |
| `Router/AppModel+Settings.swift`, `Router/RootView.swift` | `AppPage.settings`: nav Settings thay rail, nội dung trong shell card; Esc / Quay lại về `settingsReturn` |
| `AppShell/Menu/KeyMonitor.swift` | Esc khi `settingsOpen` -> `.settingsBack` (nhường toast, modal, ô ghi phím) |
| `OrreryUI/Focus/KeyReserving.swift` | `KeyCapturing`: `ChordCaptureView` đang ghi thì KeyMonitor bỏ qua phím |

Bất biến: key `ccm.*` không đổi tên; `SettingsRow` nhãn co giãn, min h44; chuỗi mới tiền tố `set2.`. Test: `FeatureNotifyTests/SettingsLayoutTests.swift`, `SettingsFrameTests.swift`, `AppShellTests/SettingsRouteTests.swift`.

MAC-FIX-B3: `openSettings` thoát compact (tray cũng deminiaturize); Esc trong ô nhập (`KeyFocus.editingText`) không thoát trang, chỉ xoá query khi đang tìm (`KeyContext.textInputFocused` / `settingsQueryActive`); `L.bundle(for:)` cache en / vi, `HaystackCache` folded theo entry, `SettingsModel.hits` memo theo (query, language, env); `channels(for:env:)` bỏ `ccm:remote-status` / `ccm:dev-snapshot` khi gate đóng; `SetLockNote` không nút khi không có công tắc đích; 3 hàng Cmd+K / J / I về trang Phím tắt (nhóm local). Test: `AppShellTests/SettingsFixB3Tests.swift`.

MAC-FIX-B4: Esc trong Settings: ô tìm (`KeyFocus.settingsSearchID`, nhận qua `KeyFocus.fieldID(responder)` đọc `identifier` của `KeyField`, `KeyContext.settingsSearchFocused`) luôn `.settingsBack` (`settingsEscape` xoá query trước, rỗng thì thoát); ô nhập khác (token, giờ yên lặng) giữ `.pass`, bỏ `settingsQueryActive`. Hint ⌘K / ⌘J / ⌘I trong `ShortcutsPage` lấy từ `CommandId.<x>.shortcut`. Test: `AppShellTests/FixB4Tests`.

MAC-D1 (tab + trang Điện thoại / Telegram / Android): report `.planning/wp/MAC-D1-report.md`.
- Đổi tab không gọi `leaveSetup`: mã ghép và việc đang chạy phải sống; `enterSetup` / `leaveSetup` theo trang (`onAppear` / `onDisappear` của cả trang, không theo section).
- Cuộn về đầu bằng `ScrollViewReader`, không dùng `.id(page, tab)` trên nội dung vì sẽ dựng lại view và chạy lại `onDisappear`.
- Mỗi trang chỉ nạp kênh của mình (`SettingsChannelStore.channels(for:env:)`), gate remote / devices đóng thì không gọi.
- `SettingsRow(stacks: true)` cho điều khiển rộng: không đủ chỗ thì đưa xuống dưới nhãn thay vì tràn thẻ.
- Test: `FeatureNotifyTests/SettingsTabsTests.swift`.
