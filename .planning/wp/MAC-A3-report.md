# MAC-A3: báo cáo

## Dấu hiệu chọn Real
Mặc định là Dev. Real cần đủ cả 3 (`apps/mac/Sources/OrreryBridge/CoreEnv.swift:24`):
1. `ReleaseBuild.compiled`: AppShell biên dịch không có `DEBUG` và `ORRERY_E2E` (`AppShell/Core/FirstRun.swift`).
2. Bundle id là `dev.ccm.monitor` hoặc `dev.ccm.monitor.preview`, chỉ cấu hình Release trong `project.yml` có. QA là loại release nên điều 1 không đủ nếu thiếu env `ORRERY_E2E` lúc build; bundle id `dev.ccm.orrery.shell` chặn nó.
3. Không có env test (`ORRERY_E2E*`, `ORRERY_SNAPSHOT_DIR`, `CCM_E2E_ISOLATED`, XCTest) và nguồn là core.

## Đã đổi
- `CoreEnv.swift` (tách khỏi `CoreHost.swift`): Dev / Real, thư mục, cổng, keyring.
- `AppController.swift:39,44`, `AppController+FirstRun.swift`: nhận danh tính, khoá instance, cổng (deadline 3 s), sao lưu, đọc cài đặt cũ, tất cả trước `ThemeStore` và core.
- `Core/{FirstRun,LegacySeed,CoreLaunchPlan}.swift`, `Core/CoreLifecycle.swift`: import vào `prefs.json` sau prepare, `migrateBridges` sau boot.
- `Core/{InstanceGate,InstancePolicy}.swift`: bản cũ kiểm bundle id `dev.ccm.monitor` mà không loại chính mình, nên bản Stable sẽ luôn tự báo "4.x đang chạy" rồi thoát. Đã sửa.
- `LegacyWebStore.swift`: đọc sqlite bằng `SQLite3` của hệ thống, không thêm crate.
- Core: `prefs_boot_backup.rs` (mới), `prefs_boot_import.rs::{import_entries, legacy_values}`, `webstorage.rs::keep_ccm`, `facade.rs` (6 hàm), `ffi-swift/first_run_ffi.rs` (mới), `InstanceRequestDto.hold_legacy_socket`, layer-rules.
- `Links/LinkHandlerRegistrar.swift`: bản Dev không còn đăng ký làm app mở link `agent-monitor`.
- Ngoài danh sách phạm vi: 2 key `firstRun.*` trong `OrreryUI/Resources/Localizable.xcstrings` (rules.md buộc chuỗi UI ở đó), `.code_index` (`mac-first-run.md`, `mac-core.md`, `lookup.md`).

## Khác Windows, cần main biết
- Dev thay cả env trỏ thẳng vào `ccm` hoặc keyring `Orrery` (trước đây chỉ cổng). "Dev không bao giờ chạm dữ liệu thật" được ưu tiên hơn "env thắng". Real thì env thắng.
- Dev ghi env của tiến trình lúc mở app, nên pane con của bản Dev thừa hưởng `CCM_DATA_DIR`, `CCM_PORT`, `CCM_KEYRING_SERVICE` của Dev. Lý do: keyring và `core-desk/accounts` đọc thẳng env. Trước đây QA (core release) dùng keyring thật khi không đặt env.
- `migrate_bridges` không chạy khi app nằm trong dmg / AppTranslocation, hoặc ngoài Applications mà user chưa được hỏi chuyển: đường dẫn ghi vào `settings.json` sẽ chết khi app bị chuyển. Lần mở sau chạy.
- Có `CCM_DATA_DIR` ở bản Real: vẫn sao lưu thư mục đó, không migrate, không nhập từ 4.1.
- Dev không còn từ chối mở khi 4.1 đang chạy, không giữ socket Tauri.

## Audit
| Tình huống | Kết quả |
|---|---|
| Mất điện giữa lúc sao lưu | Còn `.partial`, chưa có marker; lần sau dọn đúng `native-first-*.partial` rồi chép lại. Từng file được sync trước marker |
| 4.1 đang chạy | Thoát với hộp thoại trước khi đụng dữ liệu (bundle id, thêm socket Tauri khi app bị thay tại chỗ) |
| Cổng bị giữ | Chờ max 3 s, hộp thoại có số cổng, thoát, chưa sao lưu |
| Đĩa đầy | Hộp thoại, thoát, không marker, xoá bản chép dở |
| Chưa có thư mục `ccm` | Chỉ tạo marker |
| Chạy lần 2 | Không sao lưu, không nhập lại |
| User đã đổi prefs ở bản native | Giữ nguyên, chỉ điền key trống; theme và theo hệ thống xét chung |
| Store WebKit hỏng | Bỏ qua, app chạy, lần sau thử lại |

## Tiêu chí
1. Đạt ở mức test. CHƯA KIỂM trên app Release đã build: bị cấm chạy, và chưa biên dịch cấu hình Release.
2. Đạt (test Rust gồm đĩa đầy, mất điện, chép thiếu; test Swift dùng FFI thật). Hộp thoại CHƯA KIỂM bằng mắt.
3. Đạt ở mức logic. CHƯA KIỂM với 4.1 thật đang chạy: cấm mở app.
4. Đã nối, chỉ Real, sau boot. CHƯA KIỂM lời gọi thật: nó ghi `settings.json` của Claude; chỉ có test cho điều kiện chạy.
5. Đạt với sqlite tự tạo. CHƯA KIỂM với store thật: dạng file `origin` dựa theo hiểu biết về mã WebKit và cỡ 52 byte của 1 file thật (không đọc nội dung). Nếu sai thì cài đặt cũ không được nhập, app vẫn chạy.
6. Đạt.

## Test
- `cargo test --locked -p host-core -p ffi-swift -p layer-rules`: 1532 pass, 0 fail, 3 ignored.
- `swift test`: OrreryBridgeTests + AppShellTests 542 pass; các target còn lại 1903 pass, 2 skip; 0 fail.
- clippy 3 crate `-D warnings`: sạch. `mac-core.mjs`: xong (arm64, debug). lint-ui-strings, lint-feedback, native-arch-check: 0 lỗi.
- `index-check`: 2 lỗi có từ trước (`CLAUDE.md`, `_meta.md` vượt cỡ), không do gói này.

## Kiểm tay trước khi phát hành
Trên user macOS khác hoặc máy có bản sao dữ liệu: cài 4.1.1, đặt tiếng Việt + theme, mở bản Release khi 4.1 đang chạy, thoát 4.1, mở lại, xem locale / theme / `backups/native-first-*`, rồi so `settings.json`.

## Máy Windows cần biết
- Core chỉ thêm API. `import_into` tách phần ghi sang `import_entries`, hành vi như cũ. CHƯA biên dịch / test trên Windows.
- `prefs_boot::backup` trùng logic với `apps/win/src/boot/first_backup.rs` (gói này cấm sửa `apps/win`). Nên cho Windows chuyển sang bản core rồi xoá bản riêng.
