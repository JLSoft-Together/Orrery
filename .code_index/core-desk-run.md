# core-desk-run: Run pane, Layout / Drawable / Flutter preview

Đường vào: `apps/core/crates/core-desk/src/run/ipc.rs` (`register`, kênh `ccm:run-*`), `layout/ipc.rs` (`ccm:layout-*`), `flutter_preview/ipc.rs`.

## File chính

| File | Vai trò |
|---|---|
| `apps/core/crates/core-desk/src/run/manager.rs` | `new_manager`, state các lần chạy (`Live`, `State`) |
| `apps/core/crates/core-desk/src/run/android/mod.rs` | build / install / launch Android (Gradle, adb) |
| `apps/core/crates/core-desk/src/run/flutter/mod.rs` | `flutter run`, hot reload |
| `apps/core/crates/core-desk/src/run/configs.rs` | run config lưu theo project, import từ IDE |
| `apps/core/crates/core-desk/src/run/settings.rs` | SDK path, toolchain |
| `apps/core/crates/core-desk/src/run/parse.rs` | phân tích log: crash, ANR, lỗi build |
| `apps/core/crates/core-desk/src/run/sessions.rs` | session chạy, phát `ccm:run-event` |
| `apps/core/crates/core-desk/src/run/history.rs` | lịch sử log mỗi lần chạy `CCM_DATA_DIR/runs/<hash root>/<id>.log` + `index.json` (JSON mỗi dòng, che secret, 20 lần / project, tổng max 50 MB, max 25 MB / lần, lần ghim không bị xoá); kênh `ccm:run-history-list/read/pin/delete` ở `ipc.rs::on_history` |
| `apps/core/crates/core-desk/src/layout/daemon.rs` | daemon layoutlib (JSON-RPC stdio) |
| `apps/core/crates/core-desk/src/layout/install.rs` | cài kit pin ở `apps/layout-daemon/kit.json` |
| `apps/core/crates/core-desk/src/layout/model.rs` | model dự án Gradle cho preview |
| `apps/core/crates/core-desk/src/layout/ipc_render.rs` | render XML / drawable |
| `apps/core/crates/core-desk/src/flutter_preview/service.rs` | widget preview live |
| `apps/core/crates/core-desk/src/flutter_preview/host_template.dart` | host Dart chạy widget |

Host: `apps/core/crates/host-core/src/hosts/run.rs` (owner, confirm, `run.adbUse`), `resources.rs` (`apply_layout_env`).

## Bất biến

- Daemon layout không bật sẵn từ lúc mở app; chỉ warmup khi có tín hiệu XML Android (xem memory "No always-on JVM").
- Config chạy lạ (`trust-config`) và cài lại (`reinstall`) phải qua confirm native / confirm trên điện thoại.
- Kit layout tải về chỉ khi sha 64 hex + size khớp; JDK 17-24 khi build kit (`scripts/kit-release.mjs`).

## Liên kết

- Plan: `.planning/PLAN-v31-*.md`, `PLAN-v32-*.md`. E2E: `run-pane`, `layout-speed`, `flutter-preview`, `drawable-preview`.

## Kiểm file build + so 2 bản (G15, G20)

`apps/core/crates/core-desk/src/build_check/` (kênh `ccm:build-pick|check|skip|history|compare`, `buildCheck` bridge):

| File | Vai trò |
|---|---|
| `parse.rs` | thuần: `find_test_ads` (UTF-8 + UTF-16LE, id `ca-app-pub-3940256099942544...`), `evaluate` -> 4 dòng (manifest, debuggable, testAds, cert), `overall` (fail > warn > unknown > ok) |
| `scan.rs` | đọc manifest, `*.dex`, resources.arsc/pb trong zip (max 64 MB / entry, 512 MB tổng); quá max thì `None` = unknown, không đoán |
| `store.rs` | `CCM_DATA_DIR/build-check/<sha1 root>.json`: `certs{appId}`, `skips[key]` (max 50), `history` (max 30, 1500 file lớn nhất / bản) |
| `delta.rs` | thuần: `compare` -> dòng metric (before/after/delta/trend worse/better/same/na), diff permission, file mới / bỏ; `same_machine` |
| `mod.rs` | `run_check` = `analyze_apk` + scan + chứng chỉ (reuse `release_check::sign`: apksigner.jar qua java cho APK, keytool cho AAB) |

- Không có JDK / apksigner => cert `unknown`; không dùng apkanalyzer/aapt2/bundletool (manifest đọc bằng parser AXML có sẵn của `apk/`).
- Test ad id: bản debuggable chỉ `warn`, bản thường `fail`. Cert: khác lần trước `fail`; lần đầu ghi nhớ (không ghi debug key).
- `build-skip` = bỏ qua đúng 1 bản (key = path|size|mtime) và ghi nhớ cert mới. Chặn nút Gửi chỉ ở web (`apkOffer.ts`, `RunApkOffer.vue`), không đụng `shell/remote`.
- So sánh chỉ khi 2 bản cùng `machine` (`os:hostname`) và máy hiện tại; không lưu số perf thiết bị (không có liên kết build).

## Build release, gửi file, review store, checklist QA (G14, G16, G22, G23)

`apps/core/crates/core-desk/src/release_build/` (module `releaseBuild`, đăng ký từ `run/ipc.rs::register` vì cần `RunManager`):

| File | Vai trò |
|---|---|
| `plan.rs` | thuần: preflight 4 dòng (keystore, googleServices, admobTest, version) từ finding của `release_check::scan_app`, `is_green` (không dòng `fail`), dò NO ADS (`bool.fromEnvironment('*NO_ADS*')` / product flavor `noAds`), lệnh `flutter build apk|appbundle --release [--dart-define=X=true]` / `gradlew :app:assemble|bundle<Flavor>Release` + `--max-workers` / `-Xmx` từ `JIN_MAX_THREADS` / `JIN_MAX_MEM_MB`, `pick_output`, `previous_entry` (lịch sử `build_check`), timeout 45 phút |
| `facts.rs` | IO: `key_fact` (chỉ đọc `storeFile` trong key.properties, không đọc mật khẩu), `noads_of`, `list_outputs`, `file_sha256` |
| `runner.rs` | Runner kind `release` (factory ở `run/sessions.rs`), log stream `build`, stop / timeout kill, xong set `apk` patch => `RunBuildCheck` + `RunApkOffer` tự chạy |
| `send.rs` | `ccm:release-send`: Telegram qua `desk:tg-report` (file trong root, chặn tên secret, caption max 1000), USB qua `ccm:dev-install` (chỉ .apk) |
| `review.rs` | trạng thái review nhập tay `CCM_DATA_DIR/release-review/<sha1 root>.json` (uploaded / inReview / approved / rejected, `since` đổi khi đổi trạng thái, max 60) |
| `mod.rs` | kênh `ccm:release-build-plan|start|info`, `ccm:release-review-list|set`; `start` chạy lại preflight phía core, không xanh => `preflight` |

- `Inner::start_release` (`run/sessions.rs`): 1 build / app, session `type` = kind thật + `release: true`, configId `release-build-<hash>`.
- Ngoại lệ 12 / 13 `docs/core-principle.md`: chỉ build khi chủ nhân bấm, không tự build.
- `apps/core/crates/core-desk/src/qa_checklist/` (module `qaChecklist`): `.jin/qa/checklist.json` (hoặc `.md`: `## Màn`, `- [ads] bước => kỳ vọng`), thiếu file => mẫu ads / IAP; `ccm:qa-fail` chụp `ccm:dev-screencap` vào `.jin/qa/runs/<stamp>/<id>.png` + todo qua `preview::checklist::add`; `ccm:qa-export` ghi `.jin/qa/runs/<stamp>/QA.md`.

Bảng Release G13 gói các panel này: `release-board.md`.
- `buildOnly` (W3, `run/build_only.rs`, `manager.start_build`): không đụng thiết bị, key phiên thêm `#build`, hash trust như config thường (hộp hỏi hiện lệnh build). Android dừng sau `find_apk`. Flutter qua release runner: `beforeLaunch`, biến thay như Run (log che env), bỏ cờ chỉ của `flutter run`, mode / flavor trong `args` quyết định variant; APK cũ đổi tên `.previous` rồi trả lại nếu build không tạo APK mới.
- W9 adb watch trên Windows: `adb track-devices -l` ra stdout kiểu text, mỗi \n thành \r\n nên độ dài frame (đếm \n) lệch, frame thứ 2 trở đi hỏng và list thiết bị đứng yên (kết nối Wi-Fi không hiện). `run/parse.rs::drop_cr_before_lf` bỏ \r đứng trước \n (giữ \r cuối chunk), `android/adb_watch.rs::track_once` gọi trước khi ghép frame; test `parse::tests::adb_track_frames_survive_crlf_translation`.
