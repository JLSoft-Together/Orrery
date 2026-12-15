# WP MC-A8 report: migrator thật + màn "Ghép lại máy"

Ngày 2026-12-15. Trạng thái: **xong**, chạy thật trên emulator API 37 (Flutter debug 4.1.1 ghép `fake_gateway` -> cài đè Compose debug `-Porrery.sameId=true`).

## Luồng

1. `App.onCreate` -> `graph.start()` -> `BootRunner` chạy step `migration` (cap 10 s, ngoài main thread). UI hiện `BootSplash`.
2. `MigrationModule.ensure()` (Mutex, `Dispatchers.IO`) -> `SecretMigrator.run()`:
   - Tombstone đã có `state` (`done` / `none` / `failed:<reason>`) -> `Skipped`, không đọc store cũ.
   - Đọc store cũ bằng `FlutterSecureStoreReader` (spike MC-00.4).
   - `Ok`: từng key: nếu `SecretStore` đã có giá trị thì giữ (giá trị mới thắng, đếm `kept`); không thì ghi, đọc lại, so. Lệch hoặc lỗi ghi thì xoá key vừa ghi (không để lại bản hỏng bị coi là "giá trị mới").
   - Tất cả key ok và không có key giải mã hỏng -> `FlutterLegacyCleaner.delete()`: `deleteSharedPreferences` cho `FlutterSecureStorage`, `FlutterSecureKeyStorage`, `FlutterSecureStorageConfiguration:FlutterSecureStorage`, `FlutterSecureStorageConfiguration`, xoá alias Keystore `<package>.FlutterSecureStoragePluginKeyOAEP`. Rồi ghi tombstone `done` + thời điểm + `count` + `kept` (không có giá trị). Xoá thất bại vẫn ghi `done` (giá trị đã chuyển xong), log warn.
   - Lỗi tạm (`read`, `write`, `verify`, `partial`): store cũ giữ nguyên, `attempts + 1`, trả `Retry` -> boot fail, màn "Could not start" + Thử lại. Tới lần thứ 3 -> tombstone `failed:<reason>`.
   - `Unsupported` / `KeyMissing` -> `failed:unsupported` / `failed:key-missing` ngay.
   - Store rỗng: nếu có máy chưa thu hồi trong `machines.json` mà `SecretStore` chưa có static key + device id -> `failed:empty`; còn lại tombstone `none` (cài mới, hoặc lần trước đã xoá store cũ nhưng chưa kịp ghi tombstone).
   - `repair = true` khi thất bại hẳn + còn máy chưa thu hồi + chưa có identity trong `SecretStore`.
3. Xong (không phải `Retry`) -> mở `ReadyGate`, `BootState.Ready`. `AppGraph.secureKv` (gated) và `awaitReady()` mở cho lớp remote.
4. `AppNav`: `migration.needsRepair` -> màn đầu là `PairAgainRoute`, không thì `HomeRoute`.

Tombstone: SharedPreferences `orrery_migration_v1`, key `secure.state / at / count / kept / attempts / repair`, ghi `commit()`.

## Màn "Ghép lại máy" (`feature/migration/ui`)

Tiêu đề, lý do (icon `LinkOff` + chữ + viền màu `error`), danh sách máy từ `MachineRepository` (`machines.json`, bỏ máy đã thu hồi, skeleton lúc đang tải), nút "Pair again" (ghi `repair = false` rồi gọi `onPairAgain`), nút "Not now" (không ghi, lần mở sau vẫn hiện). Route pairing chưa có: `AppNav` truyền `onPairAgain = { navigator.replace(HomeRoute) }` làm chỗ giữ; lead thay bằng route pairing ở MC-A6. Chuỗi mới ở `values/strings_core.xml` + `values-vi/strings_core.xml` (11 key `migration_repair_*`).

## Bỏ spike

Xoá `MigrationSpikeRoute`, `MigrationSpikeScreen`, `MigrationSpikeViewModel`, `MigrationReport.kt` (`MigrationPlanner`), `MigrationPlannerTest`, `LegacyStoreDeviceTest`; dòng "Migration spike" ở Home. `LegacyRead` chuyển sang `domain/MigrationModels.kt`. `MigrationModule` không còn cần `RemoteFfi`.

## Test

- JVM `SecretMigratorTest` (14 case): thành công + xoá store cũ + tombstone, chạy lại thì skip không đọc store cũ, giá trị mới thắng, partial 3 lần -> `failed:partial` không xoá store cũ, lỗi đọc rồi lần sau thành công, verify lệch không xoá store cũ, lỗi ghi không để lại key dở, unsupported -> repair, key-missing không máy -> không repair, cài mới -> `none`, rỗng + máy + không identity -> repair, rỗng sau lần chạy bị ngắt -> ok, máy thu hồi không tính, cleaner fail vẫn `done`.
- JVM `MigrationModuleTest`: `ensure` chạy 1 lần, chạy lại sau `Retry`, `ackRepair`, map lý do -> chữ.
- Emulator (emulator-5560, AVD `Medium_Phone_API_37.0`, read-only, đã tắt sau test):
  1. Cài Flutter `app-debug.apk` (bản build sẵn ở main tree), tắt app lock, ghép `fake_gateway` qua `adb reverse tcp:47700` + intent `pairQr`: CONNECTED, 1 máy, store cũ 8 key.
  2. `adb install -r` Compose debug sameId: logcat `Orrery.migration: migrated written=8 kept=0 legacyDeleted=true`. `shared_prefs` chỉ còn `orrery_migration_v1`, `orrery_secret_v1` (8 entry mã hoá), file Flutter khác của app; 3 file `FlutterSecure*` đã mất. Tombstone `done`, count 8. Màn Home hiện, không màn ghép lại.
  3. Mở lại: `skipped state=done repair=false`.
  4. `am instrument -e expectLegacy true`: `MigrationDeviceTest` (tombstone `done`, static key + device id đọc được qua `secureKv`, prefs `FlutterSecure*` và alias RSA đã mất, `machines.load()` không rỗng, `keyStore.load()` ra khoá 32 byte có public key qua `ffi-remote`), `SecretStoreDeviceTest`, `OrreryDbDeviceTest`: OK 3 tests.
  5. Ghi tay tombstone `failed:key-missing` + `repair=true` -> mở app: màn "Pair your computers again", lý do key-missing, máy "Fake Desktop". Bấm "Pair again" -> về Home, tombstone `repair=false`.

## Chưa kiểm

- Relay token thật (`remote.relay_token.<id>`): fake gateway không cấp; cùng cơ chế mã hoá nên được chép như key khác.
- Handshake session thật bằng khoá đã chuyển với desktop thật.
- Flutter **release** ký key thật -> Compose release (MC-H4).
- Đường `Retry` (boot fail + Thử lại) chỉ test JVM, chưa ép lỗi trên máy.
- Màn ghép lại chưa có screenshot test Roborazzi (2 theme x en / vi): để MC-A1 / D11 thêm.

## Quyết định cho chủ nhân

- Store cũ bị xoá ngay sau khi chuyển và đọc lại khớp toàn bộ key (đúng chốt của chủ nhân); không còn bản để rollback về Flutter. Rollback về bản Flutter sau khi đã cài Compose sẽ cần ghép lại máy.
- Key giải mã hỏng (partial) tính là lỗi tạm 3 lần; sau đó `failed:partial`, giữ store cũ, chỉ hiện màn ghép lại nếu thiếu identity.
- Lỗi tạm chặn vào app (màn "Could not start" + Thử lại) thay vì cho vào với identity mới, để không mất máy đã ghép.
