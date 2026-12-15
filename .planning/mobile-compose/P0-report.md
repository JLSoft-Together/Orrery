# P-0 report: Orrery Remote Kotlin + Compose

Ngày 2026-12-15. Plan: `.planning/PLAN-mobile-compose.md`. Chưa commit.

## Tóm tắt

| WP | Kết quả |
|---|---|
| MC-00.1 scaffold `apps/android` | Xong. `assembleDebug` pass, 49 unit test JVM pass (gồm Konsist tầng + file ≤ 400 dòng) |
| MC-00.2 `ffi-remote` (UniFFI) | Xong. Vector pair / session / transport / push khớp byte trên host JVM và trên emulator arm64 |
| MC-00.4 spike migrator (D2) | **Đạt.** Build Compose cài đè Flutter debug (cùng applicationId + debug cert), đọc được 8 / 8 khoá secure storage + `machines.json`, verdict `Migratable` |
| MC-00.3 spike terminal (D5) | **B GO.** Port Termux sang Kotlin + Canvas Compose, mọi số đo đạt mục tiêu; chi tiết `P0-terminal-spike.md` |
| Build script local | Xong: `apps/android/tool/{build,build-rust,sync-version}.mjs` + `tool.test.mjs` (4 test pass) |
| MC-00.5 arb2xml | Không làm trong đợt này (không có trong danh sách P-0 chủ nhân giao) |

## MC-00.1 Scaffold

- Gradle KTS + `gradle/libs.versions.toml`: AGP 9.1.0 (Kotlin built-in), Kotlin 2.4.0, Compose BOM 2026.12.00, Navigation 3 1.2.2, lifecycle 2.11.1, kotlinx-serialization, JNA 5.19.1, Konsist 0.18.1. Gradle 9.3.1 (wrapper chép từ `apps/mobile/android`).
- `applicationId` `dev.ccm.orrery.remote`, minSdk 26 (D3), compileSdk / targetSdk 37.0. Debug có suffix `.dev`; `-Porrery.sameId=true` bỏ suffix để thử migrator. Release ký từ `apps/android/key.properties` (gitignore, chưa có), task `validateSigningRelease` chặn khi thiếu. `cert.sha256` chép từ Flutter.
- Version: `version.properties` (4.1.1 / 40101) sinh từ `apps/shell/package.json` bằng `phoneVersionCode` của `scripts/dist-tauri.mjs`.
- Kiến trúc: `App` + `MainActivity` (edge-to-edge), `core/{di/AppGraph, nav/{AppNav,Navigator}, theme, kit, time}`, `remote/ffi/RemoteFfi`, `feature/{home,migration,terminal}/{api,domain,data,engine,ui,di}`. Mỗi feature góp entry Navigation 3 qua `feature/<f>/di/<F>Entries.kt`.
- Theme: token light / dark lấy từ `apps/mobile/lib/ui/theme/orrery_colors.dart` + shape / motion, map sang Material3. Galaxy riêng của desktop chưa có trên phone (Flutter cũng chỉ có light / dark).
- Chuỗi UI qua `values/strings.xml` + `values-vi/strings.xml`, `locales_config.xml` (per-app language).
- AGP tự cài lại "Android SDK Platform 37.0 (revision 2)" vào SDK homebrew trong lần build đầu (platform 37.0 đã có sẵn, đây là bản rev 2). Không cài toolchain nào khác. Không dùng `cargo-ndk` (chưa cài): `build-rust.mjs` gọi thẳng clang của NDK 28.2.

## MC-00.2 ffi-remote

- Crate `apps/core/crates/ffi-remote` (thêm 1 dòng vào workspace members). Export: `decode_qr`, `generate_static_key`, `static_public_key`, `pair_start` + `PairingHandshake.finish`, `session_start` + `SessionHandshake.finish`, `SecureChannel.{seal,open,is_closed}`, `push_open` (seal v2, X25519 x2 + HKDF-SHA256 + ChaCha20-Poly1305, dùng `StaticKeypair::agree` của `core-remote-proto`), `proto_version`. Feature `testkit` (chỉ debug): `testkit_pair_start_fixed`, `testkit_session_start_fixed`, `testkit_seal_raw`.
- Fixture push copy sang `ffi-remote/tests/push_seal_v2.json` để không phụ thuộc `apps/mobile` (sẽ bị xoá sau cutover).
- `layer-rules`: thêm rule `ffi-remote` (chỉ `core-remote-proto` + `uniffi`, `base64`, `chacha20poly1305`, `hkdf`, `sha2`, `zeroize`), `FFI_LEAVES` cho phép token `uniffi::`; `SPEC-00-architecture.md` §1.1 / §1.2 / §3.1 đã thêm. `cargo test -p layer-rules` 14 pass, `cargo test -p ffi-remote --features testkit` 3 pass.
- Kotlin: `FfiVectorSuite` (sharedTest) chạy trên host JVM (`.dylib`, JNA) và trên emulator arm64: 0 lỗi, 12 ms. `.so` debug 16-17 MB / ABI chưa strip (AGP strip khi đóng gói; APK debug 17 MB cả 2 ABI).

## MC-00.4 Spike migrator (D2)

Format `flutter_secure_storage` 11.2.0 (Android, option mặc định, app dùng `const FlutterSecureStorage()`):
- Giá trị: prefs `FlutterSecureStorage`, khoá `<prefix>_<key>` (prefix `VGhpcyBpcyB0aGUgcHJlZml4...`), giá trị Base64 (Android DEFAULT, có xuống dòng) của `iv(12) || AES-GCM ciphertext+tag`.
- Khoá AES 128 bit bọc RSA-OAEP (SHA-256, MGF1 SHA-1) ở prefs `FlutterSecureKeyStorage`, khoá `AESVGhp...`; RSA private ở AndroidKeyStore alias `dev.ccm.orrery.remote.FlutterSecureStoragePluginKeyOAEP`, provider `AndroidKeyStoreBCWorkaround`.
- Marker thuật toán ở `FlutterSecureStorageConfiguration:FlutterSecureStorage` (fallback prefs cũ). Chỉ hỗ trợ cặp mặc định; cặp khác trả `Unsupported` -> màn ghép lại.
- Máy đã ghép: `files/machines.json` (getApplicationSupportDirectory), không mã hoá; token relay ở secure storage `remote.relay_token.<id>`.

Chạy thật trên emulator API 37:
1. `flutter build apk --debug --target-platform android-arm64` (Flutter 3.47.4), cài, tắt app lock (emulator không có khoá màn hình), ghép với `apps/mobile/rust/examples/fake_gateway` qua `adb reverse` + intent `pairQr`. App Flutter báo CONNECTED.
2. `./gradlew :app:assembleDebug -Porrery.sameId=true`, `adb install -r` đè lên (versionCode 1 -> 40101, minSdk 24 -> 26): **Success, giữ dữ liệu**.
3. `LegacyStoreDeviceTest` (expectLegacy=true) pass + màn Migration spike: `Migratable`, store `ok 8 / 8` khoá giải mã được (`applock.enabled`, `applock.timeout`, `push.configs`, `remote.device_id`, `remote.last_machine`, `remote.static_key`, `update.found.v1`, `update.lastCheck...`), static key 32 byte -> public key qua `ffi-remote`, 1 / 1 máy, đọc 16-21 ms. GCM tag xác thực nên giải mã thành công nghĩa là đúng byte.

Chưa chứng minh trong spike (để MC-A8 / MC-H4): token relay (fake gateway không cấp; cùng cơ chế mã hoá với static key), handshake session thật bằng khoá đã chuyển, bản Flutter **release** ký key thật -> Compose release (cùng UID là bảo đảm của Android khi cùng package + cert). Spike chỉ đọc, chưa ghi `SecretStore`, chưa xoá store cũ.

## MC-00.3 Spike terminal (D5)

Xem `P0-terminal-spike.md`. Số chính (emulator swiftshader, build debug):

| Chỉ số | Kết quả | Mục tiêu |
|---|---|---|
| Parse JVM fixture | 109 MB/s | không là cổ chai |
| Parse trên máy, chunk 4 KB warm | 10.8-27.1 MB/s | >= 5 MB/s |
| Parse cold (lần replay đầu) | 2.2 MB/s | >= 5 MB/s (chưa đạt khi cold) |
| Gõ phím: parse + damage + record | p95 <= 0.035 ms | < 16 ms |
| Vẽ lại cả màn 120x40 | p50 0.29-0.57 ms, p95 1.9-2.2 ms | < 8 ms |
| Vẽ lại 1-3 dòng | p95 0.10 ms | < 8 ms |
| Cuộn 10k dòng (cả viewport) | p95 0.32 ms | < 16.6 ms |
| Replay 4 KB / khung trong app | frame 16.7 ms đều, draw p95 4.2-4.9 ms | 60 fps |
| Fling scrollback (gfxinfo) | janky 2.23%, p50 16 / p99 32 ms | 60 fps |
| Heap 10k dòng | +13.4 MB (~1.4 KB / dòng) | ghi nhận |

## Quyết định cần chủ nhân

1. **D2 đạt**: giữ hướng migrator tự động (MC-A8). Có muốn MC-A8 xoá store Flutter ngay sau khi chuyển xong hay giữ 1 bản (tombstone) tới bản sau để rollback được?
2. **D5 B GO**: bỏ hẳn dự phòng alacritty (không giữ crate UniFFI terminal)?
3. Parse cold 2.2 MB/s: chấp nhận xử lý ở MC-B2 bằng parse snapshot theo chunk ngoài main thread + baseline profile?
4. compileSdk / targetSdk 37.0 với AGP 9.1.0 (AGP mới test tới 36.1, đã đặt `android.suppressUnsupportedCompileSdk=37.0`): giữ hay hạ 36 tới khi nâng AGP?
5. Theme `galaxy` (dark mặc định desktop) chưa có trên phone: thêm ở MC-A1 hay giữ light / dark như Flutter?

## Còn lại / blocker

- Không blocker. Chưa có `apps/android/key.properties` (đúng phạm vi: không ký release).
- `armeabi-v7a` chưa build (Flutter cũng chỉ ship arm64).
- Emulator API 37 do con bật vẫn có app `dev.ccm.orrery.remote` (bản Compose debug đè Flutter) và `dev.ccm.orrery.remote.dev`.
