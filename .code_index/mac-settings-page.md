# mac-settings-page: Settings là trang trong cửa sổ chính (MAC-ORCA-D2)

Report: `.planning/native-ui/wp/MAC-ORCA-D2-report.md`. Quyết định: `.planning/native-ui/DECISIONS.md` mục 2026-12-20. Pref: `mac-settings-prefs.md`, theme: `mac-settings-theme.md`.

| File | Vai trò |
|---|---|
| `FeatureSettings/SettingsRegistry.swift` | `SettingsPage` 8 nhóm: general, appearance, terminal, agents, notify, connect, shortcuts, about; `aliases` map id cũ (workspace, editor, telegram, remote, devices, accounts, integrations, github, deepseek, data, disk, backup, access, help, reminders); `SettingsEntry` (labelKey, detailKey ngắn 1 dòng, longKey = hint cũ làm tooltip, advanced, gate remote / devices); `search` khớp nhãn trước rồi mô tả, cả en + vi qua `L.s(key, in:)` |
| `FeatureSettings/SettingsIndex.swift` | Bảng mục theo nhóm (thay `PrefIndex` + `AppearanceIndex`); `.pref(id)` lấy label từ `PrefDefs`, mô tả `set2.short.<id>` |
| `FeatureSettings/SettingsGate.swift` | Khoá theo mục (`SettingsGateKind`), không khoá cả trang; `load` map id cũ trong `ccm.settings.page` |
| `FeatureSettings/SettingsModel.swift` | `advancedOpen` (jump tới mục Nâng cao thì tự mở), `navigate(to:)` deep link id mục hoặc id trang cũ, `trimmedQuery`, `hitCounts` (số kết quả mỗi nhóm trên nav) |
| `FeatureSettings/SettingsView.swift` | `SettingsNav` (nav 256: hàng Quay lại, ô tìm, 8 nhóm, đếm kết quả khi tìm), `SettingsContent` (cột max 720, lề 32, tiêu đề 24 + mô tả, kết quả tìm / trạng thái rỗng `kit.empty.settings-search-empty`), `SettingsView` (ghép 2 phần, dùng cho snapshot / test AX) |
| `FeatureSettings/SettingsLayoutKit.swift` | `SetGroup` (tiêu đề 15/600 + thẻ bo 14), `SetAdvanced` (gập, id `kit.button.settings-advanced-<page>`), `SetPageHeader` (`kit.text.settings-title`), `SetLockNote` |
| `FeatureSettings/SettingsPages*.swift`, `Pages/SettingsPagesWork.swift`, `Shortcuts/ShortcutsPage.swift` | Trang từng nhóm |
| `Router/AppModel+Settings.swift`, `Router/RootView.swift` | `AppPage.settings`: nav Settings thay rail, nội dung trong shell card; Esc / Quay lại về `settingsReturn` |
| `AppShell/Menu/KeyMonitor.swift` | Esc khi `settingsOpen` -> `.settingsBack` (nhường toast, modal, ô ghi phím) |
| `OrreryUI/Focus/KeyReserving.swift` | `KeyCapturing`: `ChordCaptureView` đang ghi thì KeyMonitor bỏ qua phím |

Bất biến: key `ccm.*` không đổi tên; `SettingsRow` nhãn co giãn, min h44; chuỗi mới tiền tố `set2.`. Test: `FeatureNotifyTests/SettingsLayoutTests.swift`, `SettingsFrameTests.swift`, `AppShellTests/SettingsRouteTests.swift`.

MAC-FIX-B3: `openSettings` thoát compact (tray cũng deminiaturize); Esc trong ô nhập (`KeyFocus.editingText`) không thoát trang, chỉ xoá query khi đang tìm (`KeyContext.textInputFocused` / `settingsQueryActive`); `L.bundle(for:)` cache en / vi, `HaystackCache` folded theo entry, `SettingsModel.hits` memo theo (query, language, env); `channels(for:env:)` bỏ `ccm:remote-status` / `ccm:dev-snapshot` khi gate đóng; `SetLockNote` không nút khi không có công tắc đích (Connect); 3 hàng Cmd+K / J / I về trang Phím tắt (nhóm local). Test: `AppShellTests/SettingsFixB3Tests.swift`.

MAC-FIX-B4: Esc trong Settings: ô tìm (`KeyFocus.settingsSearchID`, nhận qua `KeyFocus.fieldID(responder)` đọc `identifier` của `KeyField`, `KeyContext.settingsSearchFocused`) luôn `.settingsBack` (`settingsEscape` xoá query trước, rỗng thì thoát); ô nhập khác (token, giờ yên lặng) giữ `.pass`, bỏ `settingsQueryActive`. Hint ⌘K / ⌘J / ⌘I trong `ShortcutsPage` lấy từ `CommandId.<x>.shortcut`. Test: `AppShellTests/FixB4Tests`.
