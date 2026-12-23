# MAC-D1: báo cáo

## Kết quả
Nav Settings gom 4 nhóm, 10 trang, có tab theo bảng của brief. Bỏ trang Kết nối và 4 thẻ; thêm trang Điện thoại, Telegram, Android. Sheet Telegram còn 3 bước kết nối. Chưa commit.

## Mục cũ -> trang / tab mới
| Cũ | Mới |
|---|---|
| Kết nối, thẻ Điện thoại | Điện thoại > Máy đã ghép (nút `remote-pair` + danh sách) |
| Kết nối, thẻ Telegram | Telegram > Bot (nút `telegram-connect` khi chưa có bot / chưa ghép) |
| Kết nối, thẻ Android | Android (panel thiết bị nhúng, có nút thêm riêng) |
| Kết nối, thẻ GitHub | Agent và session > Account |
| Fold quản lý: Remote bật / địa chỉ / danh sách | Điện thoại > Máy đã ghép |
| Fold quản lý: giữ máy thức, relay, push | Điện thoại > Ngoài nhà |
| Fold quản lý: link chia sẻ, cài app, APK | Điện thoại > Chia sẻ |
| Fold quản lý: log, chặn / tin cậy | Điện thoại > Bảo mật |
| Thông báo điện thoại | Thông báo > Push điện thoại |
| Nâng cao: thiết bị Android, agent input | Android |
| Sheet Telegram "Tuỳ chọn khác": account, công tắc, gửi thử | Telegram > Bot |
| Sheet Telegram: giờ yên lặng, tổng kết, bản tin | Telegram > Lịch gửi |
| Sheet Telegram: mẫu trả lời | Telegram > Mẫu trả lời |
| Sheet Telegram: nhóm theo project | Telegram > Nhóm theo project |
| Giao diện: palette, sáng / tối, terminal trong suốt, sao | Giao diện > Theme |
| Giao diện: zoom, mật độ, font, motion, CPU / RAM | Giao diện > Chữ và bố cục |
| Agent: agent mặc định, maxPanes, dim, các công tắc session | Agent và session > Session |
| Agent: account, GitHub | Agent và session > Account |
| Agent: bridge status line / hook | Agent và session > Hook |
| Thông báo: kênh, bảng sự kiện, âm | Thông báo > Sự kiện |
| Thông báo: giờ yên lặng, bỏ quên sau | Thông báo > Giờ yên lặng |
| Thông báo: nghỉ giải lao, kẹt, context, ngân sách | Thông báo > Nhắc nhở |

## File
- Mới: `SettingsTabs.swift`, `SettingsTabBar.swift`, `SettingsPagesRemote.swift`, test `SettingsTabsTests.swift` (9 ca).
- Xoá: `FeatureSettings/SettingsPagesConnect.swift`, `Setup/ConnectCards.swift`, `SetupViews/ConnectCardsView.swift`; baseline `connect-page--*` (4), `connect-page-empty--*` (2), `tele-more--*` (4).
- Sửa: phần còn lại của `FeatureSettings/**`, `Router/AppModel+DevicesPanel.swift`, `Localizable.xcstrings`, test liên quan, `settings-pages.e2e.mjs`, `.code_index`.
- Ngoài phạm vi ghi trong brief: `OrreryUI/Theme/Dim+Settings.swift` (3 số đo tab), `OrreryUI/Kit/Controls.swift` (`SettingsRow(stacks:)`, mặc định tắt).

## Sửa thêm khi soát ảnh
- Tab Nhắc nhở: hàng context / ngân sách tràn khỏi thẻ ở bề rộng 800, giờ xuống dưới nhãn khi không đủ chỗ.
- Cửa sổ 420: nút của hàng bot Telegram bị cắt, đã sửa cùng cách; thanh tab xuống hàng.
- Trang không tab giữ khoảng cách tiêu đề / nội dung như trước.

## Tiêu chí: 6/6 (có giới hạn ghi ở "Còn hở")
1. Đạt: tab theo bảng, mọi entry trỏ tab có thật, nav liệt kê mỗi trang 1 lần (`SettingsTabsTests`).
2. Đạt: alias cũ, `"connect"` đã lưu, jump remoteLog / github / budget / telegram (`SettingsLayoutTests`, `SettingsFrameTests`, `SettingsPagesTests`).
3. Đạt: đổi tab không leave, đổi trang leave; test enter / leave cũ xanh.
4. Đạt: AX role + trạng thái, bấm đổi nội dung.
5. Đạt: đã mở xem 101 ảnh ghi lần đầu và 12 ảnh ghi lại, en + vi, light + dark.
6. Một phần: file sửa max 368 dòng; `node scripts/index-check.mjs` còn lỗi cỡ `CLAUDE.md` 7.7 KB (không sửa trong gói này).

## Lệnh và số thật
- `swift build --build-tests -j 4`: Build complete.
- `swift test --skip-build --filter "FeatureNotifyTests|SettingsRouteTests|SettingsFixB3Tests|FixB4Tests|ConnectGateChannelTests|SetupSceneTests|DataSceneTests|SettingsThemeGridSceneTests|RecoverySceneTests|DialogStopSceneTests"`: exit 0; 267 test 0 lỗi, 26 test 0 lỗi, 46 scene test 0 lỗi.
- Baseline: 68 mới, 33 đổi, 10 xoá. Full suite chưa chạy (main chạy).

## Còn hở
- CHƯA KIỂM: e2e (không được chạy app thật); kịch bản đã sửa theo id mới.
- CHƯA KIỂM: phím mũi tên / Home / End trên thanh tab bằng phím thật; test chỉ kiểm role, trạng thái, bấm.
- Tìm kiếm chưa có mục riêng cho lịch gửi / nhóm / mẫu Telegram và relay / push / chia sẻ.
- `navigate("phone")` nhảy tới mục `phone` (Thông báo > Push), còn `SettingsPage.parse("phone")` ra trang Điện thoại.
- Ảnh tab Ngoài nhà / Chia sẻ có thẻ "chưa có tính năng này" do fixture snapshot thiếu kênh.
- Cửa sổ 420: chỉ kiểm trang Telegram; segmented nhiều lựa chọn vẫn có thể rộng hơn cửa sổ.

## `npm run qa` (2026-12-24): 7/10 pass, 3 lỗi ngoài gói này
- `lint-feedback scan`: `apps/win/src/features/workspace/pane_sync.rs:54`, `apps/mac/Sources/FeatureNotify/Notifier.swift:152` (own-timer).
- `lint-ui-strings scan`: `pane_sync.rs:33-35` (literal).
- swift test 5 target: chỉ lỗi 2 ảnh `orbit-board--{dark,galaxy}--vi--1280` (`MonitorSceneTests.testBoard`); khác icon trạng thái, nhãn "Nhóm", số Đã xong, không liên quan Settings; baseline giữ nguyên. Còn lại: 268, 267, 351 test 0 lỗi; 108 scene test 2 lỗi trên.
