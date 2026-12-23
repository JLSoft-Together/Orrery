# MAC-A6: báo cáo

Trạng thái: đủ H1, H2, M1, M2, M3, L1, L2, L3. Chưa commit. `apps/mobile/pubspec.yaml` đã sửa từ trước, không thuộc gói này.

## Đã đổi

- H1: `host-core/src/keychain.rs` (`VaultBridge`, `KeychainScope`, `claim`, `install_os`, `isolated_service`), `facade.rs::prepare_secured` gắn bridge ngay sau `prepare`, trước `attach` / `boot`. `secret_store.rs::keep_in_memory` cho test. FFI `KeychainDto` ở `ffi-swift/src/handle.rs`. Swift: `CoreEnv.keychain(_:)`, `CoreHost.prepare(keychain:)` mặc định `.memory`, `CoreLifecycle` truyền theo danh tính. `prepare_secured` thêm vào `FACADE` của layer-rules.
- H2: `prefs_boot_import.rs::legacy_values` trả `LegacyPick {Values, Nothing, Unreadable}`; `FirstRun.legacy` truyền `nil` khi store không đọc được.
- M1: `AppController+Move.swift`, `MoveToApplications.offer / trashOriginal`, `RelaunchIntent.arm(_:opened:)`. Chép vào bản tạm cạnh đích rồi đổi tên, lỗi thì trả bản cũ về. Thoát qua QuitFlow, bản mới mở sau khi pid cũ chết, bản gốc vào Trash khi việc thoát được duyệt.
- M2: `scripts/mac-core.mjs::cacheKey` thêm channel, pubkey, `version.json`. Hệ quả phải sửa kèm: bước `archive` trong `dist-native.mjs` mang cùng channel / pubkey với bước `core`, nếu không pre-action của Xcode sẽ build lại core không có channel.
- M3: xin instance dời sang đầu `applicationDidFinishLaunching`; `LinkIntake.launchArgs` kèm link đang chờ để Rust chuyển cho bản đang chạy, không hỏi thoát.
- L1: `core-desk/src/bridge/install.rs::link_target` ghi vào đích của symlink, giữ symlink (chỉ unix).
- L2: `dist-native.mjs::toolEnv` bỏ `ORRERY_E2E`.
- L3: sửa câu sai và thêm mục Keychain trong `.code_index/mac-first-run.md`; cập nhật `mac-api.md`, `mac-windows.md`, `lookup.md`.

Vị trí:
- Rust (`apps/core/crates`): `host-core/src/keychain.rs:37,41,51`, `host-core/src/facade.rs:56,272`, `host-core/src/secret_store.rs:226`, `host-core/src/prefs_boot_import.rs:52,58`, `ffi-swift/src/first_run_ffi.rs:57`, `core-desk/src/bridge/install.rs:113`.
- Swift (`apps/mac/Sources`): `OrreryBridge/CoreEnv.swift:30`, `AppShell/Core/FirstRun.swift:52`, `AppShell/AppController+Move.swift:6,25`, `AppShell/Lifecycle/MoveToApplications.swift:64,88`, `AppShell/AppController.swift:38,43`, `AppShell/Links/LinkIntake.swift:35`; `apps/mac/App/AppDelegate.swift:9`.
- Script: `scripts/mac-core.mjs:92`, `scripts/dist-native.mjs:166,335`.

## Tiêu chí

| Tiêu chí | Kết quả |
|---|---|
| Gắn bridge, lưu rồi đọc lại token qua vault giả | Đạt: `keychain_tests.rs` (vault giả), `ffi-swift/tests/keychain.rs` (qua FFI, keychain trong bộ nhớ, core thứ hai đọc lại) |
| Dev / QA không ra service `Orrery` | Đạt: `isolated_service`, test FFI với env cố ý đặt `Orrery`, `CoreIdentityTests` |
| H2 đủ 4 tổ hợp | Đạt ở Rust; Swift có test store hỏng có / không marker |
| M1, M3 test logic | Đạt phần logic; chạy app thật xem CHƯA KIỂM |
| M2, L2 test node | Đạt |
| Test và lint | Đạt, số ở dưới |

Đỏ trước xanh sau: H2 (Rust), L1, M2, L2. Test Swift của H2, M1, M3 và test của H1 viết cùng lúc với code, không có lượt đỏ.

## Số test thật

- `cargo test -p host-core -p ffi-swift -p layer-rules -p core-desk`: 2513 pass, 0 fail, 5 ignored.
- `OrreryBridgeTests` 237 pass, `AppShellTests` 311 pass (build debug).
- Node (`mac-core.test.mjs`, `dist-native.test.mjs`): 31 pass.
- clippy `-D warnings` 4 crate: sạch. `lint-ui-strings`, `lint-feedback`, `native-arch-check`: 0 lỗi.
- `index-check`: 1 lỗi có sẵn, `CLAUDE.md` 7.7 KB vượt 7.5 KB, gói này không sửa file đó.

## CHƯA KIỂM

- Keychain thật: hộp hỏi quyền của macOS, giải mã token 4.1 thật, từ chối / khoá keychain trên máy thật.
- App target trong Xcode (`App/AppDelegate.swift` chỉ được sửa, `swift build` không biên dịch file này), bản Release / QA, `dist:native` thật (mới chạy `--dry`).
- Thứ tự sự kiện GetURL so với `applicationDidFinishLaunching` khi bấm link lúc app chưa mở.
- Luồng chuyển vào Applications thật (`ditto`, Trash, mở lại).
- Core sửa chung chưa build trên Windows.

## Hệ quả với user và rủi ro

- Chữ ký app mới khác 4.1 (cả hai ad-hoc) nên macOS nhiều khả năng hỏi quyền đọc keychain ở lần mở đầu, có thể vài lần và hỏi lại sau mỗi bản cập nhật. Chọn Always Allow. Từ chối thì không mất dữ liệu, app thử lại sau 60 s; riêng Telegram nhớ kết quả giải mã lỗi nên phải mở lại app. Từ chối khoá cũ có thể hiện thông báo "mất token" 1 lần. Muốn hết hỏi thì cần chữ ký Developer ID (chủ nhân quyết).
- Đã chuyển vào Applications rồi mà bấm huỷ thoát: app chạy tiếp từ bản gốc, bản mới vẫn nằm ở Applications, không hỏi lại.
- Nhiều link bấm dồn lúc mở app khi bản khác đang chạy: chỉ link mới nhất được chuyển.

## Báo Windows

- `prefs_boot.rs::read_windows` cũng ưu tiên export đã nhập, cùng lỗi H2, chưa sửa.
- `apps/win/src/host/keychain.rs` có thể chuyển sang dùng `host_core::keychain::VaultBridge` để bớt bản trùng.
- `bridge/install.rs::migrate` đổi cách ghi (sao lưu rồi ghi); nhánh symlink tắt trên Windows. `facade::legacy_values` đổi chữ ký, `apps/win` không dùng.

## Commit message đề xuất

fix(mac): attach the keychain bridge, never reuse an imported web export, clean move to Applications, keep launch links, key the core cache by channel
