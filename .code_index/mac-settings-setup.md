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

Chưa có: gửi AAB (core chỉ nhận `.apk`). Pane mở bằng "Tự chọn" chỉ biết account là `auto`.

Gói M4b (chuỗi `m4b.`):

| File | Vai trò |
|---|---|
| `Setup/RemoteModel+{Push,Share,Relay,Apk}.swift` | Push từng máy, link khách, relay, gửi APK từ `ccm:run-sessions`; dùng chung `desk` và `RemoteAsk` |
| `Setup/TelegramModel+Extras.swift` | Giờ yên lặng, tổng kết, bản tin, mẫu trả lời (làm sạch như `setup_tele_routes.rs`) |
| `SetupViews/{RemoteExtraViews,TelegramExtraViews}.swift` | Nhóm riêng dưới phần Remote / trong nhóm Telegram |
| `Router/AppModel+Share.swift` | Pane chia sẻ: pane agent đang chạy, key = `terminals.paneId` (trùng key core publish) |

- URL link chia sẻ chỉ nằm trong `RemoteModel.created`; intake `ccm:remote-guest` xoá `url` trước khi vào store; đóng hộp, rời trang, link đã dùng / hết hạn thì xoá.
- Token relay gửi 1 lần sau confirm; huỷ confirm hay rời trang thì xoá.
- Xoá Worker app không hỏi (core hỏi). Tắt relay, thu hồi link, tạo link, gửi APK, bật kèm nội dung: app hỏi 1 lần.
- Test: `FeatureNotifyTests/Setup{RelayShare,PushApk,TeleExtra}Tests.swift`.

Test: `FeatureNotifyTests/Setup{Accounts,Telegram,Remote}Tests.swift` (`SetupSupport.swift`: `HeldChannels` giữ trả lời lại), `AppShellTests/AccountUseTests.swift`, `SceneSnapshotTests/SetupSceneTests.swift`.

## Gói M11a: khôi phục backup, báo lỗi, quyền thư mục, bridge (chuỗi `m11.`)

| File (`FeatureSettings/Recovery/`) | Vai trò |
|---|---|
| `RestoreState.swift`, `RestoreModel.swift` | `ccm:backup-pick` / `-apply`; phần nào mac nhập được (`RestoreSupport`) |
| `BugReportModel.swift` | `ccm:bug-report-preview` / `-save`, chép bằng `ccm:logs copy` rồi đọc lại clipboard để hiện |
| `FileAccessModel.swift` | `ccm:full-access`, `ccm:grant-folder`, `ccm:forget-grants` |
| `BridgeSetupModel.swift` | `ccm:statusline-*`, `ccm:hooks-*`; `other` vẫn bật được (core chain) |
| `RecoveryRows.swift`, `RecoveryDialogs.swift`, `SettingsModel+Recovery.swift` | View; `offerSetup` mở `SettingsDialog.setup` 1 lần ở máy mới (gọi từ `MenuTarget.offerWhatsNew`, bỏ qua khi e2e) |

Bất biến:
- App không hỏi lại việc core đã hỏi: nhập backup, toàn quyền, ghi `settings.json`. App chỉ hỏi "quên thư mục".
- Không gọi `ccm:backup-relaunch` (xem gói M12b cuối file). File đã chuẩn bị áp dụng ở lần mở sau (`desk:backup-apply-pending`).
- Pref trên mac xuất / nhập qua `Recovery/PagePrefs.swift` (allowlist, kiểm kiểu + miền, nhận cả khoá `ccm.native.win.prefs`); `MacUiHooks.pageStorage` nối ở `AppController`. Core ghi bản an toàn trước khi app áp `local`. `github` vẫn khoá tick. `ccm.secretGuard` bị bộ lọc secret của core bỏ nên không sao lưu được. Test: `FeatureNotifyTests/PagePrefsTests.swift`, `AppShellTests/BackupCoreLiveTests.swift`.
- Bản an toàn `backups/pre-import-*.json` đã lọc secret và `env`, không phải bản nguyên.
- Nhập đang chạy (`applying`) không bị reset khi rời trang, để kết quả muộn vẫn báo.

Test: `FeatureNotifyTests/Recovery{Restore,Bug,AccessSetup}Tests.swift`, `SceneSnapshotTests/RecoverySceneTests.swift`.

## Gói M12b: tự mở lại sau khôi phục

`AppShell/Core/Relaunch.swift`: `RelaunchIntent` arm khi bấm "Thoát và mở lại" (`doors.restart`) hoặc host gọi `quit(restart: true)` (`MacUiHooks.restart`). Nút đi qua `NSApp.terminate` -> `QuitFlow`; huỷ thì disarm. Được duyệt thì `finishQuit` spawn `/bin/sh` chờ PID cũ thoát (max 60s, quá thì không mở) rồi `open -n` đúng bundle, giữ `CCM_DATA_DIR`. Không chạy từ `.app` thì không có nút, giữ "Thoát Orrery".
Không gọi `ccm:backup-relaunch` (core tắt trước khi Swift kịp lưu nháp), việc mở lại do app tự làm.

## Điện thoại (N2)

- Firebase: `push_ffi.rs` (`push_setup_files`) đọc file trong Rust (max 100 KB, phải là JSON object) rồi gọi `ccm:remote-push-setup`; Swift chỉ giữ đường dẫn (`PushFiles` trong `FfiChannels.swift`). Gỡ: `RemoteAsk.removePush`.
- APK app điện thoại: `Setup/RemoteModel+Install.swift` + `InstallBlock` (`ccm:remote-install` get/pick/clear/start/stop). Rời trang hoặc reply muộn thì `stop`.
- Relay token từ clipboard: `ccm:remote-relay-clipboard` (core tự đọc clipboard), 1 account thì deploy luôn.
- `ccm:phone-event` cập nhật `ccm:phone-state`. Share link gồm cả pane shell (`agent: "shell"`).
