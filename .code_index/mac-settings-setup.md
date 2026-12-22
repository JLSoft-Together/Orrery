# mac-settings-setup: account, Telegram, ghép điện thoại trong Settings (gói M4)

Khung trang: `mac-settings-page.md`. Core giữ mọi luật (token, CIDR, quyền); Swift chỉ gọi `ccm:*` và vẽ.

| File (`apps/mac/Sources/FeatureSettings/`) | Vai trò |
|---|---|
| `Setup/SetupDesk.swift` | Chạy 1 thao tác: `busy`, `note`, `epoch` (rời trang tăng epoch, trả lời muộn bị bỏ và gọi `late`), che `secret` trong lỗi |
| `Setup/AccountsModel.swift` | Claude / Codex: thêm, đăng nhập lại, huỷ, chọn, xoá (hỏi 1 lần tại hàng), event `accounts-login`, `accounts-changed` |
| `Setup/GitHubModel.swift` | Token GitHub, xoá, mặc định. Xoá không hỏi ở app: core đã hỏi (`github.confirmRemove`) |
| `Setup/TelegramModel.swift`, `TelegramState.swift` | Token bot, mã ghép (`TelePairing`), route, tìm nhóm, tạo topic, event `telegram-event` |
| `Setup/PhonePairing.swift` | Vòng đời QR: hàng đợi start / cancel nối tiếp, vé chống trả lời muộn, hết hạn, nhận ra máy vừa ghép |
| `Setup/RemoteModel.swift`, `RemoteState.swift` | Vai trò, đổi tên, gỡ, thu hồi tất cả, kiểm kết nối, giữ máy thức, log, tin cậy / chặn; `RemoteAsk` là mọi câu hỏi confirm |
| `Setup/SettingsModel+Setup.swift` | Nối hub, vào / rời trang, `dropAsks` (Esc), `SetupDoors` (mở URL, chọn thư mục; test thay bằng bản giả) |
| `SetupViews/*` | View; `RemoteAskCard` là overlay của `SettingsContent` |
| `Router/AppModel+AccountUse.swift` | `AccountUse`: account mỗi pane agent đang chạy dùng lúc mở, gửi kèm `accounts-remove` để core từ chối |

Bất biến:
- Token lấy khỏi model ngay khi gửi (`SetupText.take`), khi đóng form, khi rời trang; ô nhập là `KitSecretField`.
- Mã ghép Telegram bị gỡ khỏi JSON trước khi vào `SettingsChannelStore` (`intake`); `ChannelHub.lastEvent` không giữ payload của `ChannelEventBridge.setupEvents`.
- QR chỉ nằm trong `PairPhase.showing`; dừng, hết hạn, rời trang đều gọi `remote-pair-cancel`. Rời trang giữa lúc ghép Telegram cũng huỷ mã ở core (khác Windows).
- Nâng vai trò (mọi bậc) hỏi confirm, hạ thì không. Vai trò lạ hiểu là `view`.
- `SettingsChannelStore` đánh số từng channel: trả lời cũ không đè dữ liệu mới từ event. `ccm:remote-guard` tải lại khi `guardRev` đổi.
- Chuỗi tiền tố `m4.`.

Chưa có: giờ yên lặng / tóm tắt / mẫu trả lời Telegram; relay, push, link chia sẻ, gửi APK (mục 4 của M4). Pane mở bằng "Tự chọn" chỉ biết account là `auto`.

Test: `FeatureNotifyTests/Setup{Accounts,Telegram,Remote}Tests.swift` (`SetupSupport.swift`: `HeldChannels` giữ trả lời lại), `AppShellTests/AccountUseTests.swift`, `SceneSnapshotTests/SetupSceneTests.swift`.
