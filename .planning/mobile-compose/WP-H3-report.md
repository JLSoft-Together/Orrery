# WP-H3 report: đường build phone sang Compose

Trạng thái: xong phần code + test script; chưa chạy build release (chủ nhân tự build). Không commit.

## Đổi

- `scripts/dist-tauri.mjs`: thêm `phoneBackend`, `phoneLayout`, `androidVersionProperties`, `propertiesVersionName`, `gradleReleaseArgs`; `buildRemoteApk(j, version, backend)`, `verifyApk(source, backend)`, `stageApk(j, version, backend)`. Compose: ghi `apps/android/version.properties`, chạy `./gradlew :app:assembleRelease --console=plain -Porrery.abis=arm64-v8a -Dorg.gradle.workers.max=<j>` trong `apps/android`, verify với `apps/android/cert.sha256`.
- `scripts/remote-apk.mjs`: theo backend, thêm `--dry`, out `apps/android/app/build/release-apk/orrery-remote.apk` (Compose).
- `scripts/qa-remote.mjs`: part `android` (node test script + tool), `--gradle` chạy thêm testDebugUnitTest + verifyRoborazziDebug (`-Porrery.skipRust=true`, cần Rust đã build trước).
- `scripts/dist-tauri.test.mjs`: +4 test.
- `.github/workflows/test.yml`: job `android` (macos-latest, goldens Roborazzi ghi trên mac): `sync-version.mjs` rồi `./gradlew -Porrery.abis=arm64-v8a :app:testDebugUnitTest :app:verifyRoborazziDebug`, upload report khi fail. KHÔNG dùng `skipRust` vì máy CI sạch cần Rust sinh binding uniffi + host dylib.
- `docs/orrery-remote.md`, `docs/env.md`, `.code_index/shell.md`, PLAN mục 7 (tick).

## Quyết định

- Mặc định vẫn Flutter (Compose chỉ phát hành khi P-H xanh + native desktop xong). Đổi mặc định ở MC-H5: sửa `return 'flutter'` trong `phoneBackend`.
- `apps/mobile` không xoá. `desktop.yml` không đổi (tải APK từ release `remote-apk-v<ver>`).

## Test đã chạy

`node --test scripts/dist-tauri.test.mjs apps/android/tool/tool.test.mjs`: 15 pass, 0 fail. `node scripts/remote-apk.mjs --dry` (flutter / --compose / env): đúng đường dẫn.

## Lệnh chủ nhân chạy

- Xem kế hoạch: `node scripts/remote-apk.mjs --dry --compose`
- Build thử Compose release: `node scripts/remote-apk.mjs --compose` (cần `apps/android/key.properties`, ANDROID_HOME có build-tools, NDK, Rust target aarch64-linux-android)
- QA: `node scripts/qa-remote.mjs --only=android` (+ `--gradle`)

## Treo

- `apps/android/cert.sha256` đã có (65 byte) nhưng con không đối chiếu với keystore; `key.properties` ở `apps/android` chưa kiểm (không đọc). MC-H5 chuyển `key.properties` từ `apps/mobile/android`.
- Job CI `android` chưa chạy thật: Roborazzi golden có thể lệch font trên runner; NDK trên macos-latest dựa vào `ANDROID_NDK_HOME`.
- `desktop.yml` / phát hành `remote-apk-v<ver>` bằng Gradle trên CI chưa làm (cần secret keystore); hiện vẫn chủ nhân build local rồi `gh release create`.
- Chưa chạy: `apps/mobile/scripts/check.mjs`, `qa-remote` đủ.
