# shell-release: chạy, test, phát hành vỏ (`apps/shell`)

Phần chạy và phát hành của `shell.md`.

## Chạy / test / phát hành

- Dev: `npm run shell:dev` (build web + shim + `cargo run -j 4`); `cargo test -j 4` trong `apps/shell`.
- E2E: `node apps/shell/e2e/run.cjs` hoặc `npm run e2e -w @ccm/shell`; chạy tay một file: `node apps/shell/e2e/<tên>.cjs`. Hạ tầng `apps/shell/e2e/cdp.cjs` (CDP qua WebView2, log `shell.log` / `shell.err` trong `CCM_E2E_OUT`).
- Phát hành: `npm run dist` -> `scripts/dist-tauri.mjs` (NSIS Windows, dmg macOS, chỉ build trên đúng OS); APK phone: `phoneBackend` (`--compose` | `ORRERY_PHONE_BUILD`, mặc định flutter), `buildRemoteApk` / `verifyApk` / `stageApk` theo `phoneLayout(backend)` (Compose: `apps/android` gradlew assembleRelease + `version.properties` + `cert.sha256`); `scripts/remote-apk.mjs --dry`; version ở `apps/shell/package.json` (`build.rs` đưa vào `ORRERY_VERSION`).
- macOS: nhiều đoạn viết nhưng CHƯA compile trên Mac (xem `.planning/PLAN-v110-modules.md` P0.5).

