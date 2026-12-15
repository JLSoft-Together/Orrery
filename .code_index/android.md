# android: Orrery Remote Kotlin + Compose (`apps/android`)

App điện thoại viết lại (plan `.planning/PLAN-mobile-compose.md`, P-0 xong 2026-12-15, report `.planning/mobile-compose/P0-report.md`). Flutter `apps/mobile` vẫn là bản ship tới cutover.

## Đường vào

- Build local (không CI): `node apps/android/tool/build.mjs [debug|test|device|rust|all] [--skip-rust] [--same-id] [--abis=arm64-v8a]`. Không có `--release` (release đi qua `scripts/dist-tauri.mjs` ở MC-H3).
- Gradle trực tiếp: `cd apps/android && ./gradlew :app:assembleDebug` (task `buildRust` chạy trước `preBuild`; `-Porrery.skipRust=true` bỏ qua khi `.so` đã có).
- Version: `apps/android/version.properties` sinh bởi `apps/android/tool/sync-version.mjs` từ `apps/shell/package.json`, dùng `phoneVersionCode` của `scripts/dist-tauri.mjs` (maj*10000+min*100+pat).
- Test: `./gradlew :app:testDebugUnitTest` (JVM, gồm vector FFI chạy với `.dylib` host qua `jna.library.path`), `:app:connectedDebugAndroidTest` (emulator), `node --test apps/android/tool/tool.test.mjs`.

## File chính

| Path | Vai trò |
|---|---|
| `apps/android/gradle/libs.versions.toml` | Version catalog (AGP 9.1 built-in Kotlin, Kotlin 2.4, Compose BOM, Navigation 3, JNA, Konsist) |
| `apps/android/app/build.gradle.kts` | applicationId `dev.ccm.orrery.remote`, minSdk 26, compileSdk / targetSdk 37.0, debug suffix `.dev` (tắt bằng `-Porrery.sameId=true`), signing từ `key.properties`, `validateSigningRelease`, task `buildRust`, `copyFfiVectors` |
| `apps/android/tool/build-rust.mjs` | cargo build `ffi-remote` cho `arm64-v8a` / `x86_64` bằng clang NDK (không cần cargo-ndk), host lib, sinh binding Kotlin UniFFI vào `app/build/generated/uniffi/kotlin` |
| `apps/core/crates/ffi-remote/src/` | UniFFI façade: `keys.rs` (`decode_qr`, static key), `handshake.rs` (pair / session), `channel.rs::SecureChannel`, `push.rs::push_open` (seal v2), `testkit.rs` (feature `testkit`, chỉ debug) |
| `app/src/main/kotlin/dev/ccm/orrery/remote/App.kt`, `MainActivity.kt` | `Application` giữ `AppGraph`, edge-to-edge, `OrreryTheme` |
| `.../core/di/AppGraph.kt` | DI tay (D6): dispatcher, clock, `RemoteFfi`, module feature lazy |
| `.../core/nav/{AppNav,Navigator}.kt` | Navigation 3 `NavDisplay` + back stack `rememberNavBackStack`; mỗi feature góp `EntryProviderScope.<f>Entries` từ `feature/<f>/di` |
| `.../core/theme/{OrreryColors,OrreryTheme,OrreryTokens}.kt` | Token light / dark như `apps/mobile/lib/ui/theme/orrery_colors.dart`, shape + motion, map sang Material3 |
| `.../core/kit/` | `OrreryPage`, `OrreryRow` |
| `.../remote/ffi/RemoteFfi.kt` | Bọc binding sinh ra (`dev.ccm.orrery.ffi`) |
| `.../feature/migration/` | D2: `domain/FlutterSecureFormat` (format flutter_secure_storage 11.2), `domain/LegacyMachines`, `domain/MigrationPlanner`, `data/FlutterSecureStoreReader` (RSA-OAEP Keystore unwrap + AES-GCM), `data/LegacyMachinesFile` (`files/machines.json`) |
| `.../feature/terminal/` | D5 spike: `engine/` (port Termux, Kotlin thuần), `ui/` (Canvas Compose); chi tiết `.planning/mobile-compose/P0-terminal-spike.md` |
| `app/src/sharedTest/.../FfiVectorSuite.kt` | Vector `core-remote-proto/tests/vectors.json` + `ffi-remote/tests/push_seal_v2.json`, dùng chung JVM test và device test |
| `app/src/test/.../arch/LayerRulesTest.kt` | Konsist: `domain` / `engine` không import Android, feature chỉ chạm feature khác qua `api`, file ≤ 400 dòng |

## Bất biến

- Không comment trong code (mọi loại). "Tại sao" ghi ở đây hoặc `.planning/mobile-compose/`.
- Cùng applicationId + cert với Flutter (`apps/android/cert.sha256` = bản của `apps/mobile/android`). Debug mặc định `.dev` để cài song song; chỉ build `--same-id` khi thử migrator.
- Migrator chỉ đọc store cũ; không tạo khoá Keystore mới khi thiếu (khác plugin), không ghi vào prefs `FlutterSecure*`. Report không bao giờ chứa giá trị secret (token che `remote.relay_token.*`).
- `testkit` của `ffi-remote` chỉ bật trong build debug (`build-rust.mjs` mặc định bật, `--no-testkit` cho release).
- `ffi-remote` là lá FFI trong `layer-rules` (`apps/core/crates/layer-rules/tests/support/rules.rs`, `FFI_LEAVES`), chỉ phụ thuộc `core-remote-proto`.

## Liên kết

Plan `.planning/PLAN-mobile-compose.md`, report P-0 `.planning/mobile-compose/P0-report.md`, hợp đồng `docs/remote-integration.md`, app cũ `apps/mobile/.code_index/mobile.md`, giao thức `protocol.md`, `rust-core.md`.
