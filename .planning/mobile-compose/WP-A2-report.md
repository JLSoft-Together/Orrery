# WP MC-A2 report: core (di, log, prefs, secret, db, crash, lifecycle, bootstrap)

Ngày 2026-12-15. Trạng thái: **xong**, `:app:testDebugUnitTest` 92 / 92 pass, device test pass trên emulator API 37.

## Đã làm

| Gói | File | Ghi chú |
|---|---|---|
| `core/secret` | `SecretCipher.kt`, `KeystoreSecretKey.kt`, `SecretStore.kt` | `SecretStore : SecureKv`. AES-256-GCM, khoá AndroidKeyStore alias `dev.ccm.orrery.remote.secret.v1` (không dùng alias Flutter). IV 12 byte do Keystore sinh mỗi lần ghi (`setRandomizedEncryptionRequired(true)`), lưu base64 `iv||ct+tag` vào prefs riêng `orrery_secret_v1` (commit đồng bộ). AAD = `orrery.secret.v1:<key>` nên chép giá trị sang key khác thì không giải mã được. Cipher sau interface `SecretCipher`, JVM test dùng khoá AES phần mềm. Giá trị không bao giờ vào log; key `remote.relay_token.<id>` log ở dạng che `remote.relay_token.*`. Không dùng `security-crypto` |
| `core/secret` | `GatedSecureKv`, `ReadyGate` | Mọi read / write / delete qua `AppGraph.secureKv` chờ migrator xong |
| `core/prefs` | `AppPrefs.kt` | DataStore Preferences `app_prefs`: `theme` (System / Light / Dark, lạ thì System), `textScale` (clamp 0.85-1.4). Có `ReplaceFileCorruptionHandler` (file hỏng thì về mặc định, không crash lặp) |
| `core/db` | `OrreryDb.kt`, `RoomCacheBlobStore.kt` | Room v1, bảng `machine_cache(machine_id PK, json, saved_at)`, DAO `@Upsert`, `MIGRATIONS` rỗng sẵn chỗ cho outbox / drafts. Schema `app/schemas/dev.ccm.orrery.remote.core.db.OrreryDb/1.json` |
| `core/log` | `AppLog.kt` | `AppLog` + `LogcatSink(verbose = BuildConfig.DEBUG)`: release chỉ in warn / error. Lỗi chỉ in tên class chuỗi cause, không in message |
| `core/crash` | `CrashGuard.kt` | Uncaught handler ghi `files/crash/last_crash.txt` (thời điểm, version, thread, tên class + frame, không message) rồi gọi handler cũ. Cài 1 lần (không bọc chồng) |
| `core/lifecycle` | `AppForeground.kt` | `StateFlow<Boolean>` theo `ProcessLifecycleOwner` (onStart / onStop) |
| `core/bootstrap` | `BootErrors.kt`, `BootSteps.kt`, `BootRunner.kt`, `BootScreens.kt` | Port 1:1 `boot_errors` / `boot_retry` / `boot.dart`: `BootErrorRouter` (sink lỗi không làm hỏng sink khác, chống gọi lồng), `runCapped`, `openWithRetry`, `runBootSteps`, `BootCaps`. `BootRunner` giữ `StateFlow<BootState>` (Starting / Ready / Failed) + `retry()`. UI: `BootSplash` (skeleton đúng chỗ, pulse) và `BootFailedScreen` (icon + chữ + màu lỗi, nút Thử lại) dùng chuỗi `boot_failed_title`, `boot_failed_body`, `boot_retry` có sẵn |
| `core/di` | `AppGraph.kt` | Manual DI: `secretStore`, `secureKv` (gated), `prefs`, `db`, `cacheBlobs`, `machines` (`filesDir`, cùng chỗ `machines.json` của Flutter), `keyStore` (`generateStaticKey()` của UniFFI), `lastMachine`, `foreground`, `crash`, `migration`, `boot`, `appScope` (SupervisorJob + handler đưa lỗi vào router), `awaitReady()`, `isReady`. Mọi thứ nặng là `lazy`; `App.onCreate` chỉ tạo graph, cài crash handler, launch boot trên `Dispatchers.Default` |
| `core/nav` | `AppNav.kt`, `Navigator.kt` | `AppNav` theo `BootState`: Starting -> splash, Failed -> màn lỗi + Thử lại, Ready -> NavDisplay. Thêm `Navigator.replace(key)` |
| app | `App.kt`, `MainActivity.kt` | Gắn `AppLog`, `graph.start()`; theme lấy từ `AppPrefs.theme` |

## Test

- JVM: `SecretStoreTest` (round trip, IV mới mỗi lần ghi, đổi key không giải mã, tamper / base64 hỏng / khoá khác -> null, delete, gate), `BootStepsTest` (port đủ `boot_test.dart` + runner retry + router không gọi lồng), `CrashGuardTest` (không lộ message, cause vòng, chain handler cũ 1 lần), `AppPrefsTest` (DataStore file tạm), `AppForegroundTest` (`LifecycleRegistry.createUnsafe`).
- Device (emulator API 37, arm64): `SecretStoreDeviceTest` (Keystore thật, đọc lại qua instance mới, prefs không chứa plaintext), `OrreryDbDeviceTest` (Room in-memory upsert / read / delete).
- Konsist `LayerRulesTest` + `StringsParityTest` pass.

## Quyết định / lệch

- Boot gate: migrator là `BootStep` bắt buộc (cap 10 s). Khi migrator trả `Retry` thì boot fail, hiện màn "Could not start" + Thử lại, `secureKv` vẫn khoá. Lý do: nếu mở cửa, `KeyStore.load()` sẽ sinh static key mới, lần migrate sau gặp "giá trị mới thắng" nên mất máy đã ghép.
- `BootFailedScreen(busy, onRetry)`: lúc retry, `BootState` về Starting nên UI chuyển sang splash; `busy` giữ cho tương thích với Flutter nhưng AppNav truyền `false`.
- Theme chỉ có `ThemeChoice` System / Light / Dark như `core/theme` hiện tại; galaxy chờ MC-A1.
- `textScale` mới expose, chưa áp vào UI (MC-F).
- Lần mở đầu sau khi cài đè trên emulator: `TotalTime 3610 ms` (cold, dex chưa compile, debug). Lần sau 1462 ms. Chưa đo trên build release / baseline profile.

## Ghi chú cho `.code_index/android.md` (lead cập nhật, WP này không sửa file ngoài `apps/android`)

- `core/secret`: `SecretStore` (Keystore AES-256-GCM, prefs `orrery_secret_v1`, AAD theo key), `GatedSecureKv` chờ `ReadyGate`.
- `core/bootstrap`: port boot Flutter; `AppGraph.boot` + `AppNav` gate theo `BootState`.
- `core/db`: Room `OrreryDb` v1 `machine_cache`, schema ở `app/schemas`.
- Bất biến: không ai đọc `SecureKv` trước khi migrator xong (dùng `graph.secureKv` hoặc `awaitReady()`); `graph.secretStore` thô chỉ cho migrator.
- Chuỗi `home_migration_spike*`, `migration_*` trong `values*/strings.xml` không còn dùng (spike đã bỏ), lead xoá khi tiện.
