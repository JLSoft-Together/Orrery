# MAC-P10.4: trang Settings general, workspace, notify, reminders, about (nửa Mac)

## Làm được
- Bảng pref dùng chung với win về nội dung: `PrefDefs.all` 50 mục (win report ghi 49, đếm thật `DEFS` là 50), khoá `ccm.*`, kiểu flag / choice / count / time, default như web (`Pages/SettingsPrefDefs.swift`). Không expose từ core-vm qua ffi-swift (core-vm đang có agent khác sửa); bảng viết lại bằng Swift, test khoá số lượng + default.
- `SettingsPrefStore` (`Pages/SettingsPrefStore.swift`): `@Observable` trên `UserDefaults`, lưu chuỗi "1" / "0" / giá trị chọn dưới đúng khoá `ccm.*`; `notifyEnable` và `clash` dùng khoá Bool cũ của mac (`Prefs.notifications`, `SettingsPrefs.clashToast`) để không có 2 nguồn; `sanitize` bỏ giá trị sai khi nạp; setter bỏ qua giá trị ngoài danh sách. `SettingsModel.prefs` (+ `touch()` trong didSet của 2 setter cũ).
- Rows (`Pages/SettingsPrefRows.swift`): `PrefFlagRow`, `PrefChoiceRow`, `PrefCountRow`, `PrefTimeRow` (bước 30 phút, vòng 24h). Id: `settings.field.<khoá>` -> `kit.switch.settings.field.ccm.minimap`, `kit.segmented.settings.field.ccm.autoSave.afterDelay`, nút giờ `...quiet.from.down|up`, checkbox bảng sự kiện `kit.checkbox.settings.field.ccm.toast.kind.waiting`. Hàng cũ notifications / clash thêm id `settings.field.ccm.notify` / `ccm.notify.clash`.
- General (`SettingsPrefPagesGeneral.swift:5`): keyHints, tips, restore (ask / auto / off). Workspace (`:22`): nhóm Click menu, Panes (dim, compactAuto, agentShim, foldMerged, devPreviewAutoOpen, freqCommands, dust, secretGuard, fileIcons), Editor (autoSave + delay, minimap, shell, shellDone + seconds), nút Mở sang Shortcuts.
- Notify (`SettingsPrefPagesNotify.swift`): toast OS, nút thử toast (`ccm:notify-test`), banner `appOff` (khi toast bật mà notifications tắt), bảng sự kiện 10 dòng (cột OS + cột trong app, `-` cho 4 loại chỉ OS), sound, quiet + giờ từ / đến, idle. Reminders (break hint 45 phút, stuck, contextWarn, costWarn, budget) nằm cuối trang Notify (alias `reminders` về Notify như win). About: thêm `bugReportNudge` (`SettingsView.swift`).
- Search: `Pages/SettingsPrefIndex.swift` thêm 28 mục (ví dụ minimap, quiet, keyHints, bugReportNudge) vào `SettingsRegistry.index`, flash đúng hàng.
- `office` và `uiGeneration` không có (test khoá).
- i18n: 112 key web (en + vi, copy từ `apps/win/i18n/p10`) vào `Localizable.xcstrings`; `{n}` đổi `%d` (riêng `settings.seconds` dùng `%@` vì có giá trị 0.5). `lint-ui-strings` 0.
- Kit: `IconButton` thêm tham số `id`, `KitCheckbox` thêm `showsLabel` (mặc định true, không đổi chỗ dùng cũ).
- Không sửa `AppModel.swift`, `AppController.swift`, core-vm, ffi-swift, apps/win, apps/web.

## File
- Mới: `apps/mac/Sources/FeatureSettings/Pages/{SettingsPrefDefs,SettingsPrefStore,SettingsPrefRows,SettingsPrefPagesGeneral,SettingsPrefPagesNotify,SettingsPrefIndex}.swift`, `apps/mac/Tests/FeatureNotifyTests/SettingsPrefsTests.swift`, `.code_index/mac-settings-prefs.md`
- Sửa: `FeatureSettings/{SettingsModel,SettingsPagesGeneral,SettingsView,SettingsRegistry}.swift`, `OrreryUI/Kit/{Button,Toggles}.swift`, `OrreryUI/Resources/Localizable.xcstrings`, `.code_index/{README,_meta}.md`

## Test
- `swift test` (apps/mac): toàn suite xanh (FeatureNotifyTests 65 ca, 0 failure; suite cuối 102 ca 0 failure). `SettingsPrefsTests` 13 ca pass: số lượng / khoá duy nhất / default như web, mọi pref lật rồi nạp lại từ `UserDefaults` khớp (roundtrip), lưu dạng chuỗi dưới `ccm.*`, notify + clash chung khoá Bool cũ, giá trị sai bị bỏ + setter bỏ qua, giờ vòng 24h, `notifyKinds` 10 dòng (6 có cột app), mọi label / hint key có bản dịch, id `kit.*.settings.field.*`, nhãn phút / giây / đô, index tìm, và `testPagesExposeFieldIds` dựng thật `SettingsView` 4 trang trong cửa sổ + đọc cây accessibility, thấy đủ id mẫu (switch, segmented value, nút giờ, checkbox, About).
- `node scripts/mac-core.mjs`: lỗi biên dịch `core-vm` (E0603) do agent khác đang sửa core-vm, không phải do thay đổi này; `swift test` chạy với lib đã sinh trước đó. Cần chạy lại khi core-vm ổn.
- `lint-ui-strings` 0; `lint-test-ids` 0 error (82 warning có sẵn); `lint-feedback` 0; `index-check` ok 129 file. `mac-arch-check` 1 vi phạm có sẵn ở `FeatureOrbit/Views/BoardCardParts.swift:22` (không thuộc WP này).
- Không chụp màn hình, không build release, không có snapshot ảnh mới (không có gì cần duyệt ảnh, C32 vẫn treo).

## Lệch / treo
- Chưa có consumer: phần lớn pref mới (minimap, dim, autoSave, shell, quiet, idle, stuck, break, budget...) mới chỉ lưu + đọc lại, engine mac chưa đọc (giống win).
- Toast OS theo loại, quiet hours, idle, stuckMin: web gửi qua `connection.updateNotify`; mac chưa có kênh nên lưu cục bộ. `ccm:notify-test` là tên kênh tạm, fixture chưa có (hub offline thì báo lỗi kênh).
- Banner `appOff` suy từ pref (toast bật, notifications tắt), chưa nhận health thật từ host; SwiftUI không có role `alert`, banner chỉ có id `kit.banner.settings-notify-health`.
- Bảng sự kiện dùng id `kit.table.settings-notify` (accessibility container), không phải bảng native.
- SET-023 accordion `advancedOpen` không dựng (rỗng khi bỏ office / uiGeneration). SET-024 badge KeepAwake ở header chưa làm. SET-021 login item giữ nguyên (LaunchAgent qua closure); `launch` (terminal mac, SET-022) chưa có trong WP này, `defaultAgent` vẫn ở trang Workspace.
- Hàng help About (whatsNew, tour, wsTour, diag, licenses) chưa dựng: overlay tương ứng chưa có.
- Khoá tips: web lưu JSON `ccm.tips`, mac + win dùng cờ `ccm.tips.enabled`.
- Win report ghi 49 pref, thực tế `DEFS` 50. Win còn lỗi nhãn: `shellDoneSeconds` đi qua `seconds_label` (đơn vị ms) nên hiện "0.0 s" cho 5 / 10 / 30 (mac tách `PrefLabels.seconds` và `PrefLabels.millis`). Đề nghị sửa nửa win (ngoài phạm vi, không đụng).
- Danh sách pref chưa dùng chung qua FFI: khi core-vm có `pref_defs` thì thay `PrefDefs.all` bằng bản FFI, giữ test roundtrip.
- Index tìm mac vẫn bảng riêng (56 mục), chưa chuyển sang ~190 mục core-vm.
- Chưa duyệt ảnh native (C32).

## SET status
| ID | Trạng thái |
|---|---|
| SET-020 | Có sẵn: language đổi ngay (segment) |
| SET-021 | Có sẵn (LaunchAgent closure) |
| SET-022 | Một phần: keyHints, tips, restore xong; `launch` chưa |
| SET-023 | Không dựng (accordion rỗng) |
| SET-024 | Awake có sẵn; badge header chưa |
| SET-025 | Xong: không có `office` / `uiGeneration` (test) |
| SET-040 | Xong |
| SET-041 | Xong (fileIcons, dust, secretGuard, link Shortcuts); savedPrompts chưa có trang Prompts trên mac |
| SET-042 | Xong UI + pref + id; áp dụng ngoài OS chờ kênh host |
| SET-043 | Nút + kênh tạm `ccm:notify-test` |
| SET-044 | Xong UI + pref (sound, quiet, idle, clash, context, budget, break, stuck) |
| SET-045 | Một phần (banner suy từ pref) |
| SET-046 | Xong UI + pref |
| SET-055 | Version / build có sẵn + `bugReportNudge`; hàng help chưa dựng |
