# MAC-P10.3: khung Settings, khoá trang, trang nhớ, search Enter, Preview forceWeb (nửa Mac)

## Làm được
- `SettingsGate` (thuần): `SettingsEnv.mac` (remote, devices bật), `visible`, `lock` (cùng rule core-vm `page_lock`: remote và devices; devices cần devices hoặc remote), `load` (alias + trang ẩn / lạ về General), `hits` lọc trang khoá. FFI chưa lộ `page_lock` nên viết lại bằng Swift.
- Trang nhớ: pref `ccm.settings.page` (cùng key win), ghi trong `didSet` của `SettingsModel.page`, nạp qua `SettingsGate.load`. Cmd+, mở lại đúng trang vì model sống cả phiên.
- Trang khoá: `lockedView` (EmptyState + nút `settings-locked-open` về General), nav có icon info ở trang khoá. Mac thật env luôn bật nên chưa khoá thực tế.
- Search: hit trang khoá bị lọc; Enter trong ô tìm gọi `jumpFirst`; flash 1,4 s (`SettingsGate.flashSeconds` = win `FLASH_MS`, trước đây 1,2 s).
- Switch Notifications ở header (`settings-notifications`, chung pref với hàng ở General).
- Preview "Dùng bản web cho": `ForceWebCard` trong trang About, chỉ khi `NativeRoutes.gateOpen` (DEBUG). `NativeRoutes` 12 route, `sanitize`, `set` giống win; pref `ccm.native.forceWeb` (mảng chuỗi UserDefaults), sanitize khi nạp.
- Alias: `github` thành `integrations` (mục GitHub chuyển từ trang Accounts sang Integrations cùng channel `ccm:gh-accounts`; index `github` đổi trang). `help` thành `about`, `phone` thành `remote` đã đúng sẵn.
- i18n en + vi trong `Localizable.xcstrings`: `v117set.lock.{remote.reason,devices.reason,openGeneral,title}`, `set.preview.{title,hint}` (nguyên văn win; `set.preview.none` chưa dùng nên chưa thêm).

## File
- Mới: `apps/mac/Sources/FeatureSettings/{SettingsGate,SettingsForceWeb,SettingsForceWebCard}.swift`, `apps/mac/Tests/FeatureNotifyTests/SettingsFrameTests.swift`
- Sửa: `FeatureSettings/{SettingsModel,SettingsView,SettingsRegistry,SettingsChannelStore,SettingsPagesAccounts}.swift`, `OrreryUI/Kit/SettingsKit.swift` (SettingsSearchField thêm `id`, `onSubmit`), `OrreryUI/Resources/Localizable.xcstrings`, `Tests/FeatureNotifyTests/SettingsPagesTests.swift` (github thành integrations)
- `.code_index/mac-tools.md`, `.code_index/_meta.md` (2 dòng cũ chuyển sang `archive/_meta-2026-12.md`)

## Test
- `swift test` (apps/mac): 87 test trong FeatureNotifyTests, 0 failure; toàn bộ suite không lỗi. Test mới `SettingsFrameTests` 8 ca: alias, rule khoá, lọc hit, Enter nhảy + flash hết sau 1,4 s, trang nhớ (alias cũ, giá trị lạ, trang ẩn), forceWeb sanitize / toggle / persist.
- `mac-arch-check` 0 vi phạm; `lint-ui-strings` 0; `lint-test-ids` 0 error (81 warning có sẵn); `lint-feedback` 0; `index-check` ok 123 file.
- Không có snapshot ảnh mới, không chụp màn hình. Không build release.

## Lệch / treo
- Id: kitID cho ra `kit.row.settings-page-<id>`, `kit.row.set-hit-<i>`, `kit.input.settings-search`, `kit.switch.settings-notifications`, `kit.button.settings-locked-open`, `kit.empty.settings-locked`, `kit.switch.settings-force-web-<route>` (cùng dạng `kit.<kind>.<name>` với win; kind `row` cho nav / hit giả định theo `list_row` của win, chưa đối chiếu scenario vì chưa có file).
- `lock` chưa gọi FFI: core-vm chưa lộ qua `ffi-swift`; khi lộ thì thay thân `SettingsGate.lock` / `visible`.
- `forceWeb` chỉ lưu pref, chưa có router mac gọi `renderer` (giống win). `NativeRoutes` tạm 12 route, cần đồng bộ khi có `apps/web-host/routes.json`.
- Mac env cố định `SettingsEnv.mac` (mọi thứ bật), nên khoá chỉ được kiểm bằng test.
- Index tìm vẫn 28 mục mac, chưa chuyển sang ~190 mục core-vm.
- Chưa duyệt ảnh native (C32).
- `AppModel+Tools` và debug snapshot gán `settings.page`, nay cũng ghi pref trang nhớ.

## SET-001..SET-010
| ID | Trạng thái |
|---|---|
| SET-001 | Có sẵn: cửa sổ Settings riêng, nav trái |
| SET-002 | Xong: 11 trang, alias khớp win (`github` thành `integrations`), nhớ `ccm.settings.page` |
| SET-003 | Xong phần logic khoá / ẩn theo env (test); env cố định |
| SET-004 | Xong: tìm bỏ dấu, Enter nhảy hit đầu, lọc trang khoá |
| SET-005 | Xong: flash 1,4 s (test) |
| SET-006 | Có sẵn; focus trap chưa kiểm |
| SET-007 | Xong: locked view + nút mở General |
| SET-008 | Xong: switch ở header |
| SET-009 | Xong UI + pref + sanitize (debug only); chưa nối router |
| SET-010 | Một phần: kitID cho control mới; các trang cũ chưa gắn id |
