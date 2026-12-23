# MAC-A2: Settings mac, trang Kết nối (báo cáo)

## Đã đổi

- Mới (`apps/mac/Sources/FeatureSettings/`): `Setup/{ConnectCards,PairSheetModel,TeleSheetModel}.swift`, `SetupViews/{ConnectCardsView,PairSheetView,TelegramSheetView}.swift`.
- `SettingsPagesConnect.swift:9-40`: 4 thẻ, fold "Quản lý điện thoại và quyền", Android vào Nâng cao.
- `SettingsDialogs.swift:6-42`: dialog `.pairPhone`, `.telegram`. `SettingsModel.swift:27-231`, `SettingsIndex.swift:73`, `SettingsRegistry.swift:87`, `SettingsView.swift:78`.
- `Setup/PhonePairing.swift:75-96`: gửi `role`, đọc cờ `relay`. `Setup/RemoteModel.swift:124`: `enableNow()`.
- `Setup/TelegramModel.swift:96-212`, `TelegramState.swift:39-53`, `SetupViews/TelegramViews.swift`: bỏ ô dán link, thêm chọn topic có sẵn, `TelegramAccountRows`.
- `SetupViews/RemoteViews.swift`: bỏ `PhonePairView` (thay bằng sheet).
- Router: `AppModel+Settings.swift:16` `openConnectSheet`, `AppModel+Palette.swift:13`, `AppModel+DevicesPanel.swift:19`.
- Chuỗi: chỉ đụng `OrreryUI/Resources/Localizable.xcstrings` (thêm `k1.*` và `set.remote.role.*.hint`, sửa value chuỗi cũ còn Relay / LAN / view / chat / full, xoá `m4.tele.route.add`, `m4.tele.route.linkHint`).
- `.code_index/mac-settings-connect.md`, 1 pointer trong `lookup-native-mac.md`.

## Tiêu chí: 6/6 (kiểm bằng test + snapshot, chưa chạy app thật)

| # | Kết quả |
|---|---|
| 1 | Đạt. 4 thẻ; phần Remote cũ (công tắc, danh sách máy, quyền, thu hồi, chặn / tin cậy, log, push, Firebase, link chia sẻ, relay, link cài app, gửi APK) giữ trong fold |
| 2 | Đạt. Bật 1 nút trong sheet, mặc định toàn quyền, ngoài mạng nhà hỏi đúng 1 lần (core không hỏi), copy link, tab "Chưa có app" |
| 3 | Đạt. Clipboard chỉ đọc khi app active lại + sheet mở + bước token; token luôn che; tự ghép, bật nhận lệnh, gửi thử |
| 4 | Đạt, có test trả lời muộn và đóng sheet |
| 5 | Đạt với chuỗi của mac (quét xcstrings sạch, lint 0) |
| 6 | Đạt. Palette, nút "Connect phone" ở Devices mở sheet; chip điện thoại ở footer và search mở fold quản lý |

## Test

- `FeatureNotifyTests` 245, `AppShellTests` 284, `SceneSnapshotTests` 92, `OrreryUITests` 257: 878 test, 0 fail. Sau đó thêm 1 test lối vào phụ, chạy lại phần liên quan: xanh.
- `lint-ui-strings` 0, `lint-feedback` 0, `native-arch-check` 0. `index-check`: còn 2 lỗi cỡ file có sẵn từ trước (`CLAUDE.md`, `_meta.md`), không đụng.
- Ảnh snapshot đã xem: đúng bố cục wireframe, không cắt chữ tiếng Việt, sáng / tối đúng.
- Bắt và sửa 1 crash (truy cập chồng `found` trong `windowFocused`).

## Baseline snapshot chờ chủ nhân duyệt

- Mới 54: `connect-page*`, `pair-*`, `tele-*`.
- Đổi 15: `settings-remote`, `setup-phones`, `setup-phone-raise`, `setup-remote-extras`, `inbox` (chỉ do chip "full" thành "toàn quyền"; không sửa code `FeatureInbox`).
- Xoá 2: `setup-telegram--*` (scene cũ không còn).

## CHƯA KIỂM

- App thật: clipboard khi quay lại từ Telegram, quét QR bằng điện thoại, Telegram thật, Cloudflare thật (brief cấm chạy app / gọi thật).

## Rủi ro, ngoài phạm vi

- Catalog core (`apps/core/crates/ui-base/i18n`) còn chữ Relay / LAN (ví dụ `releaseTools.send.phoneErrors.lan`); không thấy mac dùng các key đó, nhưng lỗi do core trả về chưa rà. Không sửa core.
- `RemoteModel.startPairing` / `canPair` giờ chỉ còn test dùng.
- Nút "Ghép qua Wi-Fi" đóng Settings rồi mở panel thêm máy của Devices.
- File trùng khả năng khi merge: `Localizable.xcstrings`, baseline `inbox--*`, `lookup-native-mac.md` (còn 36 byte trước max 8 KB).

## Commit message đề xuất

`feat(mac): add Connections page with pair phone and Telegram sheets`
