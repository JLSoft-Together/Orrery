# MAC-D1: Cài đặt mac chia tab, trang Điện thoại và Telegram riêng

Mẫu: Windows `apps/win/src/features/settings/page_tabs.rs` (chỉ đọc), index `.code_index/win-settings.md`, `mac-settings-page.md`, `mac-settings-connect.md`. Chuỗi: `apps/win/i18n/k1/{en,vi}.json` (`k1.nav.*`, `k1.tab.*`).

## Mục tiêu
Trang Cài đặt mac ngắn, ít cuộn, cùng cách gọi với Windows.

## Trang và menu trái (`SettingsPage`, `SettingsNav`)
Menu trái chia nhóm có tiêu đề nhỏ:
- `k1.nav.app`: general, appearance, terminal, notify, shortcuts
- `k1.nav.connect`: remote ("Điện thoại"), telegram, devices ("Android")
- `k1.nav.agent`: agents
- `k1.nav.machine`: about

Bỏ case `connect`; thêm `remote`, `telegram`, `devices`. `aliases`: `connect`, `phone` -> remote; `github`, `integrations`, `deepseek`, `accounts`, `workspace` -> agents. Giá trị cũ đã lưu ở `ccm.settings.page` = "connect" phải mở trang Điện thoại. Khi tìm, tiêu đề nhóm vẫn giữ, số kết quả từng trang vẫn đúng.

## Tab
| Trang | Tab |
|---|---|
| appearance | theme (bảng màu, chế độ, sao, nền terminal), layout (cỡ, font, mật độ, chuyển động, footer) |
| agents | session (agent mặc định, nhóm phiên, `maxPanes`, `dim`), accounts (tài khoản + GitHub), hooks (`BridgeSetupRows`) |
| notify | events (kênh + sự kiện + âm), quiet (giờ yên lặng, idle), remind (break, stuck, contextWarn, budget), push (`PhonePushSection`) |
| remote | phones (bật Remote, danh sách điện thoại, nút Ghép điện thoại), away (relay, push, giữ máy thức nếu có), share (link chia sẻ, cài app, APK), security (nhật ký, luật chặn / tin cậy) |
| telegram | bot (tài khoản, công tắc, gửi thử; chưa có bot thì nút Kết nối Telegram mở sheet), times, routes, templates |
| general, terminal, devices, shortcuts, about | không tab |

- Bảng tab thuần (dễ test): `SettingsPage.tabs`, `tab(of: entry)`, id tab trùng Windows khi cùng nghĩa.
- `SettingsModel.tab`: đổi trang thì về tab đầu; mở lại cùng trang giữ tab. Nhảy tới mục tìm kiếm / deep link mở đúng tab rồi flash.
- Đổi trang hoặc đổi tab thì cuộn về đầu. Tiêu đề trang + thanh tab nằm ngoài vùng cuộn.
- Thanh tab: chữ + vạch dưới, dùng kit sẵn có nếu có; đếm số ở phones, routes, templates khi > 0. A11y: role tab, chọn / không, dùng được bằng phím Tab + mũi tên như control khác. Id `kit.tab.settings-<id>`. Xuống dòng khi hẹp, không cuộn ngang. Trang đang khoá (`lock`) thì không hiện tab.
- Khối "Nâng cao": giữ ở trang không tab; trang có tab thì đưa mục vào đúng tab, không gập nữa.

## Bỏ
4 thẻ kết nối (`ConnectCards`, `ManageHead`, `manageOpen`, `manageIds`, `cardAction`) và code / chuỗi / test chỉ phục vụ chúng. Giữ hai sheet ghép điện thoại và Telegram, cùng mọi lối mở từ ngoài (palette, panel Devices, Setup).

## Phải giữ
- `enterSetup` / `leaveSetup`: Telegram chỉ `enter` ở trang telegram, `leave` khi rời; rời trang remote khi sheet ghép đang mở thì hoãn `leave` như cũ; GitHub, accounts, bridge rời theo trang agents. Đổi TAB không được huỷ mã ghép hay việc đang chạy.
- `SettingsChannelStore.channels(for:env:)`: mỗi trang chỉ nạp kênh của mình; gate remote / devices đóng thì không gọi kênh đó.
- Mọi công tắc, nút, id đang có vẫn còn đúng một chỗ. Không mất mục nào so với trước: báo cáo kèm bảng mục cũ -> trang / tab mới.
- Key `ccm.*` không đổi. Không sửa hành vi model.

## Phạm vi
Được sửa: `apps/mac/Sources/FeatureSettings/**`, chỗ gọi ở `Router/**` và `AppShell/**` khi thật cần, `Localizable.xcstrings`, test liên quan, `apps/e2e-native/scenarios/settings/*` và kịch bản nào dùng trang connect, `.code_index/mac-settings-{page,connect}.md`.
Cấm: `apps/win`, `apps/core`, `FeatureWorkspace`.

## Tiêu chí
1. Test: mỗi trang có tab đúng bảng; mọi `SettingsEntry` trỏ tab có thật của trang mình; nav liệt kê mỗi trang đúng 1 lần.
2. Test: alias cũ và pref "connect" cũ mở trang đúng; nhảy tới `remoteLog`, `github`, `budget`, `telegram` mở đúng trang + tab.
3. Test: đổi tab không gọi `leave`; đổi trang có gọi; các test enter / leave cũ vẫn đạt.
4. Test AX: thanh tab có role + trạng thái, bấm đổi nội dung.
5. Ảnh baseline của các trang đổi được ghi lại, sáng + tối. Agent TỰ MỞ XEM từng ảnh: không tràn, không cắt chữ, en + vi.
6. File <= 400 dòng, `npm run typecheck` không liên quan, chạy `node scripts/index-check.mjs`.

## Test
`cd apps/mac && swift build --build-tests -j 4`, rồi `swift test --skip-build --filter "FeatureNotifyTests|SettingsRouteTests|SettingsFixB3Tests|FixB4Tests|SetupSceneTests"` và test ảnh có trang Settings. Ghi ảnh: `ORRERY_SNAP_RECORD=1 swift test --skip-build --filter <SceneTest>`, sau đó chạy lại không cờ. Không chạy bộ đủ, main chạy.

Báo cáo: `.planning/wp/MAC-D1-report.md`.

## Nhật ký
- 2026-12-23 code nav nhóm, tab, 3 trang mới, bỏ trang Kết nối; build xanh
- 2026-12-24 ghi và xem baseline, sửa 2 chỗ tràn (Nhắc nhở, Telegram hẹp), test lọc 267 + 26 + 46 ca 0 lỗi, e2e + code_index + report
