# mac-settings-connect: trang Kết nối, sheet ghép điện thoại, sheet Telegram (gói MAC-A2, chuỗi `k1.`)

Khung trang `mac-settings-page.md`, model Remote / Telegram `mac-settings-setup.md`.

| File (`apps/mac/Sources/FeatureSettings/`) | Vai trò |
|---|---|
| `Setup/ConnectCards.swift` | 4 thẻ Điện thoại, Telegram, Android, GitHub: status + 1 nút (thuần) |
| `Setup/PairSheetModel.swift` | Bật Remote trong sheet, quyền (mặc định full, gửi `role`), ngoài mạng nhà, tab tải app |
| `Setup/TeleSheetModel.swift` | 3 bước, đọc clipboard, `BotToken` (dạng + che), tự ghép rồi bật nhận lệnh và gửi thử |
| `SetupViews/{ConnectCardsView,PairSheetView,TelegramSheetView}.swift` | View; 2 sheet là `SettingsDialog.pairPhone` / `.telegram` (mở được ngoài trang Settings) |
| `Router/AppModel+Settings.swift::openConnectSheet` | Lối vào phụ: palette, panel Devices |

Bất biến:
- Clipboard chỉ đọc khi app active lại VÀ sheet mở VÀ đang ở bước token; chỉ nhận đúng dạng token bot; `FoundToken` in ra luôn che.
- Đóng sheet: tăng `ticket` (bỏ trả lời muộn), huỷ mã ghép, chỉ dừng link cài app do sheet mở.
- Trang Kết nối rời khi sheet đang mở (vd mở pane external) thì không `leave` phần của sheet; đóng sheet mới leave.
- Telegram không có route thì không gửi tin thử (core trả ok mà không gửi); check token chỉ `bad` khi core báo `token`, mã khác cho thử lại.
- Desk bận thì tab tải app chờ `SetupDesk.whenIdle()`; quay lại tab "Đã có app" chỉ tạo mã khi phase `idle`.
- Nút Bật trong sheet là sự đồng ý, không hỏi thêm. Ngoài mạng nhà hỏi 1 lần (core không hỏi).
- Phần Remote cũ nằm trong fold `manageOpen`; `SettingsRegistry.manageIds` mở fold khi search / link nhảy tới. Android + công tắc agent input nằm trong Nâng cao.
- Route nhóm chọn từ danh sách tìm được (topic có sẵn hoặc tạo mới), không dán link.

Test: `FeatureNotifyTests/ConnectSheetTests.swift`, `SceneSnapshotTests/SetupSceneTests.swift` (`connect-page*`, `pair-*`, `tele-*`).
