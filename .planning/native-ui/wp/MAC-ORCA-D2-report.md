# MAC-ORCA-D2: Settings mac thành trang + sắp lại UI/UX

Ngày 2026-12-20. Quyết định gốc: `DECISIONS.md` mục 2026-12-20 (Settings thành trang, "Tối ưu lại UI/UX cho hợp lý, dễ dùng, tránh quá rối"). Spec: `SPEC-12-orca-parity.md` mục 9, `SPEC-12b-orca-vung.md` mục 9, `wp/MAC-ORCA-GAP.md` mục 9.

## 1. Kiểm kê (bước 0)

Ai hay dùng: **Hay** = đổi nhiều lần hoặc khi mới cài; **Thỉnh thoảng** = đổi 1 lần; **Hiếm** = kỹ thuật / tinh chỉnh.

| Nhóm cũ (mac) | Mục | Ai hay dùng | Đề xuất |
|---|---|---|---|
| Header mọi trang | Công tắc Thông báo | Thỉnh thoảng | Bỏ ở header: trùng hàng "Thông báo hệ thống" trang Thông báo (win cũng có ở crumb) |
| Chung | Ngôn ngữ | Thỉnh thoảng | Giữ, Chung |
| Chung | Gợi ý phím trên nút (keyHints) | Thỉnh thoảng | Chuyển nhóm: Phím tắt (cũng trùng trong dialog bảng phím) |
| Chung | Gợi ý phím tắt (tips) | Hiếm | Gập Nâng cao (Chung) |
| Chung | Khôi phục workspace (restore) | Thỉnh thoảng | Giữ, Chung |
| Chung | Mở cùng hệ điều hành, Giữ máy không ngủ | Thỉnh thoảng | Giữ, Chung / Hệ thống |
| Giao diện | Bảng màu, Theme tự chọn, Ngẫu nhiên, Chế độ sáng tối | Hay | Giữ, đầu trang |
| Giao diện | Zoom, Mật độ, Font giao diện, Font code | Hay | Giữ, nhóm "Cỡ chữ và font" |
| Giao diện | Chuyển động, Terminal trong suốt, Sao, Sao trong panel, CPU / RAM ở chân | Hiếm | Gập Nâng cao (Giao diện) |
| Giao diện | Cỡ chữ terminal | Hay | Chuyển nhóm: Terminal và editor |
| Workspace | Agent mặc định | Thỉnh thoảng | Chuyển nhóm: Agent và session |
| Workspace / Menu agent | Thanh menu bấm, Toast menu | Thỉnh thoảng | Agent và session |
| Workspace / Pane | Làm mờ pane, Gom session đã merge | Hiếm | Gập Nâng cao (Agent và session) |
| Workspace / Pane | Compact tự gửi, Soát secret | Thỉnh thoảng | Agent và session |
| Workspace / Pane | Resume claude / codex trong shell, Dải lệnh hay dùng, Tự mở Browser pane | Hiếm | Gập Nâng cao (Terminal và editor) |
| Workspace / Pane | Kiểu icon tệp, Hiệu ứng tan biến | Hiếm | Gập Nâng cao (Giao diện) |
| Workspace / Editor | Tự lưu (+ độ trễ), Minimap | Thỉnh thoảng | Terminal và editor / Editor |
| Workspace / Editor | Đánh dấu lệnh shell, Báo lệnh xong (+ giây) | Thỉnh thoảng | Terminal và editor / Terminal |
| Workspace / Editor | Nút "Mở" trang Phím tắt | - | Bỏ: trùng mục nav Phím tắt |
| Thông báo | Thông báo hệ thống, Toast, Gửi thử, Báo trùng file | Hay | Giữ, nhóm Kênh |
| Thông báo | Tự điền hàng đợi (queueAutoFill) | Thỉnh thoảng | Chuyển nhóm: Agent và session (là hành vi queue, không phải thông báo) |
| Thông báo | Bảng sự kiện (toast / app) | Thỉnh thoảng | Giữ, nhóm riêng |
| Thông báo | Âm thanh, Giờ yên lặng (từ / đến) | Thỉnh thoảng | Giữ, nhóm "Âm thanh và giờ yên lặng" |
| Thông báo | Session bỏ quên (idle) | Thỉnh thoảng | Chuyển sang nhóm Nhắc nhở |
| Thông báo | Nghỉ giải lao, Session kẹt | Thỉnh thoảng | Nhắc nhở |
| Thông báo | Cảnh báo context, Màu chi phí, Ngân sách | Hiếm | Gập Nâng cao (Thông báo) |
| Thông báo | Telegram, Thông báo điện thoại | Thỉnh thoảng | Chuyển nhóm: Kết nối |
| Điện thoại (Remote) | Bật Remote, trạng thái, máy đã ghép, thu hồi | Thỉnh thoảng | Gộp vào Kết nối / Orrery Remote |
| Thiết bị | adb, danh sách thiết bị | Hiếm | Gộp vào Kết nối / Thiết bị Android |
| Tài khoản | Chọn account Claude / Codex | Thỉnh thoảng | Gộp vào Agent và session / Tài khoản |
| Tích hợp | DeepSeek CLI, GitHub | Hiếm | Gập Nâng cao (Kết nối) |
| Dữ liệu | Sao lưu, Thư mục ảnh chụp, Thư mục dữ liệu agent, Ổ đĩa | Hiếm | Gộp vào Giới thiệu và dữ liệu / Dữ liệu |
| Dữ liệu | Cập nhật (panel) | Thỉnh thoảng | Giới thiệu và dữ liệu / Cập nhật |
| Trợ giúp | Phiên bản, Hệ thống, Có gì mới | Thỉnh thoảng | Giới thiệu và dữ liệu |
| Trợ giúp | Nút mở dialog Cập nhật | - | Bỏ: trùng panel Cập nhật cùng trang |
| Trợ giúp | Phím Cmd+K / Cmd+J / Cmd+I (chỉ hiện) | - | Bỏ: đã có trong trang Phím tắt |
| Trợ giúp | Nút bảng phím tắt | Thỉnh thoảng | Chuyển nhóm: Phím tắt |
| Trợ giúp | Nhắc báo lỗi sau crash | Hiếm | Gập Nâng cao (Chung) |
| Trợ giúp | Giấy phép, Preview dùng bản web (gate) | Hiếm | Gập Nâng cao (Giới thiệu và dữ liệu) |
| Phím tắt | Đổi phím, đặt lại, phím cục bộ | Thỉnh thoảng | Giữ |

Win (`apps/win/src/features/settings`): cùng 11 trang như mac cũ, thêm: crumb bar có công tắc Thông báo (trùng), trang Workspace có thư viện prompt (`set.workspace.prompts`), Dữ liệu có Quyền truy cập (`settings.fullAccess`, `settings.forgetGrants`), Trợ giúp có bộ nhớ / thư mục prefs / bản GPUI, Chung có Theme + Terminal + Session + Rail + Layout (`page_general.rs`).

## 2. Cấu trúc mới (mac, đã làm)

8 nhóm nav, mỗi trang: tiêu đề 24 + 1 dòng mô tả, nhóm = tiêu đề 15 + thẻ bo 14, hàng = nhãn + mô tả ngắn 1 dòng (bản dài cũ làm tooltip), điều khiển căn phải, cuối trang 1 khối "Nâng cao (thêm N mục)" gập.

| Nhóm (`SettingsPage`) | Nhóm con hiện sẵn | Nâng cao (gập) |
|---|---|---|
| Chung `general` | Ứng dụng: Ngôn ngữ, Khôi phục; Hệ thống: Mở cùng hệ điều hành, Giữ máy không ngủ | Gợi ý phím tắt, Nhắc báo lỗi |
| Giao diện `appearance` | Bảng màu + Chế độ; Cỡ chữ và font: Zoom, Mật độ, Font giao diện, Font code | Chuyển động, Terminal trong suốt, Sao, Sao trong panel, CPU / RAM, Icon tệp, Tan biến |
| Terminal và editor `terminal` | Terminal: Cỡ chữ, Đánh dấu lệnh, Báo lệnh xong (+ giây); Editor: Tự lưu (+ trễ), Minimap | Resume trong shell, Dải lệnh hay dùng, Tự mở Browser pane |
| Agent và session `agents` | Agents: Agent mặc định; Tài khoản; Session: Menu bấm, Toast menu, Tự điền hàng đợi, Compact tự gửi, Soát secret | Làm mờ pane, Gom session đã merge |
| Thông báo `notify` | Kênh: Thông báo hệ thống, Toast, Gửi thử, Báo trùng file; Bảng sự kiện; Âm thanh và giờ yên lặng; Nhắc nhở: Nghỉ, Bỏ quên, Kẹt | Context, Màu chi phí, Ngân sách |
| Kết nối `connect` | Telegram; Thông báo điện thoại; Orrery Remote (khoá theo env); Thiết bị Android (khoá theo env) | DeepSeek CLI, GitHub |
| Phím tắt `shortcuts` | Gợi ý phím + bảng phím tắt; Đổi phím tắt; Phím cục bộ | - |
| Giới thiệu và dữ liệu `about` | Giới thiệu: phiên bản, hệ thống, Có gì mới; Cập nhật; Dữ liệu: Sao lưu, Ảnh chụp, Dữ liệu agent, Ổ đĩa | Giấy phép, Preview bản web |

Tìm: ô ở đầu nav, lọc theo nhãn + mô tả ngắn + mô tả dài, cả en + vi cùng lúc (gõ tiếng Việt khi app đang tiếng Anh vẫn ra), bỏ dấu; nhãn khớp xếp trước; nav hiện số kết quả mỗi nhóm, nhóm 0 kết quả mờ; không khớp thì trạng thái rỗng + nút Xoá tìm kiếm. Bấm kết quả: nhảy tới trang, tự mở Nâng cao nếu mục nằm trong đó, nháy sáng hàng 1.4s.

Id cũ map sang nhóm mới (`SettingsPage.aliases`, prefs `ccm.settings.page` cũ vẫn đọc được): workspace / accounts -> agents; editor -> terminal; telegram / phone / remote / devices / integrations / github / deepseek -> connect; data / access / disk / backup / help -> about; reminders -> notify. `navigate(to:)` nhận cả id mục (telegram, budget, deepseek...).

## 3. Thay đổi code (file:line)

- Trang trong cửa sổ chính: `Router/AppModel.swift:22` (`AppPage.settings`), `:65` (`settingsReturn` thay `openSettingsWindow`, không thêm dòng), `:280` (`.settings` -> `toggleSettings`); `Router/AppModel+Settings.swift:7` `openSettings(target)`, `:15` `closeSettings`, `:26` `settingsEscape`; `Router/RootView.swift:61` nav Settings thay rail, `:119` `SettingsContent` trong shell card; `Router/AppModel+Tools.swift:88` Help mở trang about; `Router/AppModel+Start.swift` tiêu đề cửa sổ "Orrery: Cài đặt".
- Bỏ `AppShell/Windows/SettingsWindow.swift`, `WindowSpec.settings*`, test `SettingsSize`; `AppShell/AppController.swift` hook tray "Settings" mở cửa sổ chính + trang; `DebugSnapshot.swift` cảnh settings chụp cửa sổ chính. Đổi ngôn ngữ: `RootView` `.id(languageRevision)` dựng lại trang (không cần `relocalize` riêng).
- Esc: `AppShell/Menu/KeyMonitor.swift:27` (`.settingsBack` khi `settingsOpen`, nhường toast / modal / ô ghi phím), `:102`; xoá ô tìm trước rồi mới về trang trước.
- Ô ghi phím không bị KeyMonitor nuốt: `OrreryUI/Focus/KeyReserving.swift:7` `KeyCapturing`, `:14`; `FeatureSettings/Shortcuts/ChordCapture.swift:21`.
- Registry + index: `FeatureSettings/SettingsRegistry.swift` (8 trang, aliases, `SettingsEntry` detail / long / advanced / gate, `search` en + vi), `SettingsIndex.swift` (thay `Pages/SettingsPrefIndex.swift`, `Theme/AppearanceIndex.swift`), `SettingsGate.swift` (khoá theo mục), `SettingsModel.swift:140` `toggleAdvanced`, `:145` `navigate(to:)`, `SettingsChannelStore.swift` kênh theo trang mới.
- Giao diện: `SettingsView.swift:7` `SettingsNav` (nav 256, Quay lại, ô tìm, đếm), `:54` `SettingsContent` (cột max 720, lề 32), `:116` kết quả tìm + rỗng; `SettingsLayoutKit.swift:19` `SetGroup`, `:39` `SetAdvanced`; trang: `SettingsPagesGeneral.swift`, `SettingsPagesAppearance.swift`, `Pages/SettingsPagesWork.swift` (Terminal, Agents), `SettingsPagesNotify.swift`, `SettingsPagesConnect.swift`, `SettingsPagesAccounts.swift` (section Tài khoản / Tích hợp / Dữ liệu), `SettingsPages.swift` (About), `Shortcuts/ShortcutsPage.swift`.
- Kit: `KitSwitch` thay `KitToggle` trong Settings; `OrreryUI/Kit/Controls.swift` `SettingsRow` nhãn co giãn, min h44 py9 (`Dim.SettingsPage`); hằng mới `OrreryUI/Theme/Dim+Settings.swift`; `L.s(_:in:)` ở `OrreryUI/L10n/L.swift`.
- Chuỗi: 68 key `set2.*` + `settings.back` (en + vi) cuối `Localizable.xcstrings`.
- Key pref `ccm.*` không đổi; id AX cũ `kit.switch.settings.field.ccm.*`, `settings-stars`, `settings-mode`... giữ; id mới: `kit.row.settings-back`, `kit.button.settings-advanced-<page>`, `kit.text.settings-title`, `kit.empty.settings-search-empty`, `kit.button.settings-search-clear`.
- E2E: `apps/e2e-native/scenarios/settings/settings-pages.e2e.mjs` (Cmd+, mở trang, 8 nhóm, Nâng cao, Esc, Quay lại), `settings-search.e2e.mjs` (tìm en, vi, rỗng, Esc 2 lần).

## 4. Đề xuất cho win (chưa làm, không sửa `apps/win` / core-vm)

1. `pages.rs` `SettingsPage` đổi 11 thành 8 id như mac; `vm::settings_reg::PAGES` + core-vm `LEGACY_PAGES` thêm alias cũ như bảng mục 2 (core-vm `is_settings_page` cần nhận 7 id mới trừ shortcuts).
2. `frame.rs` `crumb_bar`: bỏ công tắc Thông báo (trùng hàng trên trang Thông báo); crumb chỉ "Cài đặt / <trang>".
3. `page_general.rs`: tách Theme / Terminal / Rail / Layout ra Giao diện + Terminal và editor như mac.
4. `page_workspace.rs`: thư viện prompt + Agent mặc định + queueAuto sang Agent và session; Tài khoản (`page_more.rs`) gộp vào đây.
5. `page_notify.rs` (Telegram, phone) + `page_remote.rs` (Remote, adb) + Tích hợp sang Kết nối; khoá theo mục thay khoá trang (`page_lock` -> theo gate remote / devices).
6. `access.rs` (Full access, Quên quyền) vào Chung / Nâng cao; Dữ liệu + Cập nhật + Trợ giúp gộp Giới thiệu và dữ liệu, bỏ hàng phím Cmd+K / J / I ở Trợ giúp.
7. `search.rs`: khớp cả mô tả, cả en + vi (`i18n::t_in(lang, key)`), trạng thái rỗng, đếm kết quả trên nav; thêm `advanced` vào entry + khối gập "Nâng cao".
8. Dùng chung key `set2.*` (copy vào `apps/win/i18n/{en,vi}.json`).

## 5. Test (chạy thật 20/12, cây hiện tại gồm C1 + D1, `swift build --build-tests -j 4` xanh, `swift test --skip-build` serial, `ORRERY_FONTS_DIR=<repo>/assets/fonts`)

- Mới: `Tests/AppShellTests/SettingsRouteTests.swift` 8 ca (Cmd+, mở / đóng, CommandRouter `settings`, Esc xoá tìm rồi về trang trước, deep link id cũ, mở 2 lần giữ trang về, Esc nhường toast / modal / ô ghi phím, `KeyCapturing`, đổi ngôn ngữ cập nhật trang + tiêu đề); `Tests/FeatureNotifyTests/SettingsLayoutTests.swift` 12 ca (8 trang có mục, không trùng mục, key en + vi đủ, không em dash / chấm giữa, tìm nhãn + mô tả en / vi, nhãn xếp trước, rỗng, jump mở Nâng cao, `navigate` id cũ, mục bị khoá, kênh theo trang).
- Sửa theo cấu trúc mới: `SettingsFrameTests`, `SettingsPagesTests`, `SettingsPrefsTests` (walk AX 5 trang), `SettingsAppearanceAXTests`, `SettingsAppearanceTests`, `UpdateModelTests`, `SecurityNotifyTests`, `WindowGeometryTests` (bỏ ca `SettingsSize`), `DataSceneTests` (`settings-remote` chụp trang Kết nối).
- Kết quả: AppShellTests 233 pass, FeatureNotifyTests 159 pass, OrreryUITests 301 pass, SceneSnapshotTests 58 pass, 0 lỗi. OrreryUISnapshotTests: `testKitGallery` (có `SettingsRow`) ghi lại rồi pass; còn đỏ `CodeViewSnapshotTests.testCodeViewSyntax`, `GitDiffSnapshotTests.testGitDiffInline` (code / diff của D1, không do D2, không ghi đè).
- E2E chưa chạy (không chạy app thật).

## 6. Baseline snapshot chờ duyệt

- `Tests/SceneSnapshotTests/baseline/settings-general--{galaxy,orrery-dark,orrery-light}--{en,vi}--1280.png` (6): trang Chung mới, nav 8 nhóm, thẻ, Nâng cao gập.
- `Tests/SceneSnapshotTests/baseline/settings-remote--{galaxy,orrery-dark,orrery-light}--vi--1280.png` (3): nay là trang Kết nối (Telegram, điện thoại, Remote).
- `Tests/OrreryUISnapshotTests/__Snapshots__/KitSnapshotTests/testKitGallery.{galaxy,orrery-dark,orrery-light}.png` (3): `SettingsRow` nhãn co giãn, min h44 py9.
