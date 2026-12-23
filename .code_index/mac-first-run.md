# App mac: danh tính Dev / Real, lần mở đầu, nhập cài đặt 4.1 (MAC-A3)

| File | Vai trò |
|---|---|
| `OrreryBridge/CoreEnv.swift` | `CoreIdentity`, `identity(releaseBuild:bundleId:env:)`, `claim`, `defaults`, `processDefaults`, `ownsRealData`, `resolvedPort` |
| `OrreryBridge/LegacyWebStore.swift` | Đọc localStorage WebKit của 4.1 từ bản sao tạm (sqlite3 + `-wal` + `-shm`), thư viện hệ thống `SQLite3` |
| `AppShell/AppController+FirstRun.swift` | `claimIdentity()` rồi `firstRun() -> CoreLaunchPlan`, gọi trong `acquireInstance()` |
| `AppShell/Core/FirstRun.swift` | `ReleaseBuild.compiled`, `check` (cổng, sao lưu), `legacy`, `seed`, `stopApp` |
| `AppShell/Core/LegacySeed.swift` | Điền UserDefaults 1 lần (cờ `ccm.mac.legacySeed.v1`), chỉ key còn trống |
| `AppShell/Core/CoreLaunchPlan.swift` | `afterPrepare` (import vào `prefs.json`), `afterBoot` (`migrateBridges`), `settled` |
| `ffi-swift/src/first_run_ffi.rs` | `first_backup`, `legacy_imported`, `legacy_values`, `port_frees`, `CoreHandle::{import_legacy, migrate_bridges}` |
| `host-core/src/prefs_boot_backup.rs` | Sao lưu lần đầu, cùng marker `native-first.json` và quy tắc file với `apps/win/src/boot/first_backup.rs` |

Bất biến:
- Mặc định là Dev. Real cần đủ 3 điều: AppShell build không có `DEBUG` và `ORRERY_E2E`, bundle id là `dev.ccm.monitor` hoặc `dev.ccm.monitor.preview` (chỉ cấu hình Release trong `project.yml` có), không có env test / fixture. Cấu hình QA là loại release nên `DEBUG` một mình không đủ, bundle id chặn nó.
- Dev: `claim` ghi env của tiến trình lúc mở app, trước khi có core, vì keyring và `core-desk/accounts` đọc thẳng env. Env trỏ vào `ccm`, 4317 hoặc keyring `Orrery` bị thay bằng giá trị Dev. Real không ghi env để pane con không thừa hưởng danh tính thật.
- Thứ tự ở Real: khoá instance (4.1 đang chạy thì báo và thoát), cổng (deadline 3 s), sao lưu, đọc cài đặt cũ, rồi mới dựng `ThemeStore` (zoom ghi vào data dir) và core. Lỗi thì hộp thoại rồi thoát.
- Bản mới dùng cùng bundle id với 4.1: `InstancePolicy.legacyRunning` bỏ qua chính mình và app có `OrreryFullVersion`. App bị thay tại chỗ khi 4.1 còn chạy thì socket Tauri bắt được. Chỉ Real giữ socket đó (`hold_legacy_socket`).
- `migrate_bridges` đổi lệnh hook cũ trong `settings.json` của Claude sang bản chép `ccm/bin/orrery-bridge` trong data dir (không phải đường dẫn app). `settings.json` là symlink thì ghi vào file đích, giữ symlink (`core-desk/src/bridge/install.rs::link_target`, chỉ unix). Chỉ chạy khi app nằm ở Applications, hoặc user đã được hỏi chuyển mà app không nằm trong dmg / AppTranslocation. Có `CCM_DATA_DIR` thì không migrate, không nhập.
- File `origin` của WebKit: scheme, host, port, lặp 2 lần (top + client), chuỗi = u32 LE độ dài + 1 byte latin1. Ưu tiên cổng đang dùng, sau đó origin 127.0.0.1 có nhiều key nhất. Store hỏng thì lần mở sau thử lại.
- `legacy_values(data_dir, web)` trả `LegacyPick`: đã nhập thì lấy `prefs.json`; có marker `webstorage-imported` thì chỉ tin store WebKit (không có thì `Unreadable`, giữ cờ seed để lần sau thử lại); chưa có marker thì export rồi mới tới store.
- `acquireInstance` chạy ở đầu `applicationDidFinishLaunching` (sau sự kiện GetURL lúc mở app), kèm link đang chờ vào `args` để Rust chuyển cho bản đang chạy. `prepareLaunch` ở `applicationWillFinishLaunching` chỉ `claimIdentity` + `links.install`.

## Keychain

| File | Vai trò |
|---|---|
| `host-core/src/keychain.rs` | `VaultBridge` (HostBridge chỉ có keychain), `KeychainScope {Memory, Isolated, Real}`, `claim`, `install`, `install_os`, `isolated_service` |
| `host-core/src/facade.rs` | `prepare_secured(cfg, scope, service)`: `claim` rồi `prepare` rồi gắn bridge, trước `attach` / `boot` |
| `ffi-swift/src/handle.rs` | `KeychainDto`; `core_prepare` luôn `Memory`, `core_prepare_env` nhận tham số |
| `OrreryBridge/CoreEnv.swift` | `keychain(identity)`: Real thành `.real`, còn lại `.isolated`. `CoreHost.prepare` mặc định `.memory` (test) |

- `Real`: service `Orrery`, giải mã được token 4.1 qua `legacy::source()`. `Isolated`: `isolate_keyring` trước mọi lệnh keyring, service không bao giờ là `Orrery`, không đọc profile Electron. `Memory`: không chạm keychain hệ thống.
- Keychain bị từ chối: `available` false, seal / unseal trả lỗi, không xoá mục nào; `secret_store` thử lại sau 60 s.

Chuyển vào Applications rồi huỷ thoát (MAC-C1): `RelaunchIntent.cancel` giữ lệnh mở bản ở Applications, `AppController.quitCancelled` hỏi mở lại (`MoveDoors`, chuỗi `move.done.*`); mở lại / restart sau đó không copy lần hai, bản gốc chỉ vào Trash khi relaunch chạy thật.
Bản ở Applications chỉ được dùng khi `MoveEnv.runnable` đúng lúc chạy (`Info.plist` + file chạy có quyền thực thi, MAC-C5): mất hoặc hỏng thì không hỏi mở lại, restart bản đang chạy, không đưa gì vào Trash.
