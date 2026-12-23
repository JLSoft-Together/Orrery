# mac-settings-connect: trang Điện thoại / Telegram / Android, sheet ghép điện thoại, sheet Telegram (gói MAC-A2, MAC-D1, chuỗi `k1.`)

Khung trang + tab `mac-settings-page.md`, model Remote / Telegram `mac-settings-setup.md`. Trang Kết nối và 4 thẻ đã bỏ (MAC-D1).

| File (`apps/mac/Sources/FeatureSettings/`) | Vai trò |
|---|---|
| `SettingsPagesRemote.swift` | `RemotePage` (tab phones / away / share / security), `TelegramPage` (bot / times / routes / templates), `AndroidPage` + `DevicesSection` |
| `Setup/PairSheetModel.swift` | Bật Remote trong sheet, quyền (mặc định full, gửi `role`), ngoài mạng nhà, tab tải app |
| `Setup/TeleSheetModel.swift` | 3 bước, đọc clipboard, `BotToken` (dạng + che), tự ghép rồi bật nhận lệnh và gửi thử |
| `SetupViews/{PairSheetView,TelegramSheetView}.swift` | 2 sheet `SettingsDialog.pairPhone` / `.telegram` (mở được ngoài trang Settings); sheet Telegram chỉ còn 3 bước, phần quản lý ở trang Telegram |
| `Router/AppModel+Settings.swift::openConnectSheet` | Lối vào phụ: palette, panel Devices |

Bất biến:
- Clipboard chỉ đọc khi app active lại VÀ sheet mở VÀ đang ở bước token; chỉ nhận đúng dạng token bot; `FoundToken` in ra luôn che.
- Đóng sheet: tăng `ticket` (bỏ trả lời muộn), huỷ mã ghép, chỉ dừng link cài app do sheet mở.
- Trang Điện thoại rời khi sheet ghép đang mở thì không `leave` phần của sheet; đóng sheet mới leave.
- Trang Telegram rời khi sheet đang mở thì không leave; đóng sheet mà còn ở trang Telegram thì `closeDialog` gọi lại `enterSetup` để trang tiếp tục nghe.
- Telegram không có route thì không gửi tin thử (core trả ok mà không gửi); check token chỉ `bad` khi core báo `token`, mã khác cho thử lại.
- Desk bận thì tab tải app chờ `SetupDesk.whenIdle()`; quay lại tab "Đã có app" chỉ tạo mã khi phase `idle`.
- Nút Bật trong sheet là sự đồng ý, không hỏi thêm. Ngoài mạng nhà hỏi 1 lần (core không hỏi).
- Route nhóm chọn từ danh sách tìm được (topic có sẵn hoặc tạo mới), không dán link.

Test: `FeatureNotifyTests/ConnectSheetTests.swift`, `SettingsTabsTests.swift`, `SceneSnapshotTests/SetupSceneTests.swift` (`settings-remote*`, `telegram-*`, `pair-*`, `tele-*`).
