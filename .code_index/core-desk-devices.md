# core-desk-devices: adb, emulator, APK, capture, phone

Đường vào: `apps/core/crates/core-desk/src/devices/ipc.rs` (`register`, kênh `ccm:dev-*`), `devices/manager.rs::DeviceManager`.

## File chính

| File | Vai trò |
|---|---|
| `apps/core/crates/core-desk/src/devices/adb.rs` | gọi adb (timeout, parse) |
| `apps/core/crates/core-desk/src/devices/manager.rs` | danh sách thiết bị, connect USB / Wi-Fi / QR / mDNS, nhớ thiết bị |
| `apps/core/crates/core-desk/src/devices/qr.rs` | QR pair Wi-Fi |
| `apps/core/crates/core-desk/src/devices/install.rs` | `ccm:dev-install` (`.apk` hoặc bundle), reverse, pkg-version; `clean_apk` chỉ `.apk` (reinstall), `clean_package` thêm bundle |
| `apps/core/crates/core-desk/src/devices/bundle.rs`, `bundle_plan.rs`, `bundle_select.rs`, `bundle_toc.rs` | XAPK / APKS / APKM: kiểm zip (đường dẫn, link, mã hoá, trùng, max 4096 entry, max 4 GiB), chọn split theo ABI / mật độ / SDK, asset pack install-time (còn lại nêu tên ở `skipped`) |
| `apps/core/crates/core-desk/src/devices/bundle_stage.rs`, `bundle_session.rs`, `bundle_install.rs` | thư mục tạm (quota, chỗ trống đĩa, dọn khi Drop, dọn sót lúc khởi động), session `pm install-*` có abandon, timeout theo dung lượng, OBB chỉ `Android/obb/<package>`; `ccm:dev-bundle-info` đọc base APK trước khi hỏi; test `bundle_tests.rs`, `bundle_install_tests.rs` (adb giả). So với jin-tools: `.planning/COMPARE-adb-jin-tools.md` |
| `apps/core/crates/core-desk/src/devices/emulators.rs`, `avd.rs` | AVD |
| `apps/core/crates/core-desk/src/devices/recorder.rs` | quay màn hình |
| `apps/core/crates/core-desk/src/devices/devfs.rs`, `files.rs` | file trên máy (pull / push / xoá) |
| `apps/core/crates/core-desk/src/devices/appdata.rs`, `sqlguard.rs` | dữ liệu app (SQLite chỉ đọc an toàn) |
| `apps/core/crates/core-desk/src/devices/appdata_io.rs`, `appdata_tar.rs` | `ccm:appdata-export {id, pkg}` (run-as `tar -cf -` shared_prefs / databases / files, host `devfs.pickFolder`, ghi `<pkg>-appdata-<ngày>-<giờ>.tar`, entry đầu `orrery-appdata.json` = format 1, pkg, versionCode, createdAt; chỉ file thường + thư mục, bỏ link / path lạ) và `ccm:appdata-import {id, pkg, device}` (host `devfs.pickFiles`, manifest phải khớp pkg, đường dẫn `..` / tuyệt đối / link bị từ chối `unsafe-archive`, LUÔN `devices.confirm` kind `appdata-import`, force-stop, xoá `-wal/-shm/-journal` của db có trong file, `run-as tar -xf -`). Max 512 MiB, timeout 300 s mỗi lệnh, không log nội dung. Lỗi: `not-debuggable`, `bad-archive`, `unsafe-archive`, `pkg-mismatch`, `empty`, `too-large`, `write-failed`, `timeout`, `cancelled` |
| `apps/core/crates/core-desk/src/devices/perf.rs`, `ui_tester.rs`, `uidump.rs` | perf, UI test, dump giao diện |
| `apps/core/crates/core-desk/src/devices/qa_actions.rs` | G21: `ccm:dev-open-app` (resolve launcher + `am start`), `ccm:dev-clear-data` (`pm clear`, confirm `clear-data`), `ccm:dev-reinstall` (uninstall, app chưa cài coi như xong, rồi install; confirm `reinstall`); test `qa_actions_tests.rs` |
| `apps/core/crates/core-desk/src/apk/analyze.rs` | APK size, manifest (`axml.rs`) |
| `apps/core/crates/core-desk/src/capture/mod.rs` | thư mục lưu ảnh / video, `capture.json` |
| `apps/core/crates/core-desk/src/phone/send.rs` | gửi push tới điện thoại (episode) |

Host: `apps/core/crates/host-core/src/hosts/devices.rs` (`devices.confirm`, `devices.owner`, `device_used`, `devfs.progress`, `capture.*`), `capture.rs`, `shot.rs`, `native.rs` (chụp WebView).

Chụp, dump và điều khiển qua agent: `core-desk-device-agent.md`.

## Bất biến

- Thao tác phá huỷ (gỡ thiết bị, wipe, xoá / ghi đè file, ghi prefs, `perf-cold`) qua `devices.confirm` native; kind lạ trả `false`, không mở dialog.
- Serial chỉ `[A-Za-z0-9._:-]{1,64}`; `device.used` throttle 15 s mỗi serial.
- Thiết bị đang dùng bởi owner nào thì giữ theo `<label webview>:<key>`, nhả khi trang reload.

## Liên kết

- Plan: `.planning/PLAN-v61-adb-devices.md`. E2E: `devices`, `v97-device`, `v101-*` không liên quan.

## QA lab: kịch bản, case, theo dõi crash (G17, G18, G19)

`apps/core/crates/core-desk/src/qa_lab/` (module `qaLab`, đăng ký từ `devices/ipc.rs::register` vì cần `DeviceManager`; event `ccm:qa-lab-event` với `kind` scenario / case / watch):

| File | Vai trò |
|---|---|
| `apps/core/crates/core-desk/src/qa_lab/crash_sig.rs` | thuần: `row_of` (threadtime / brief / epoch), `crashes` (Android FATAL, ANR, Flutter unhandled), `key_of` = cùng chuỗi với `features/run/lib/runCrash.ts::keyOf` (loại + exception + 3 frame), `top_lines`, `group`, `split_carry` |
| `apps/core/crates/core-desk/src/qa_lab/scenario.rs`, `scn_run.rs` | G17: liệt kê `.jin/qa/*.yaml|yml|json` (bỏ `checklist.*`), chạy `~/.claude/jin/scripts/qa-run.mjs` qua `node -e DRIVER` (import `runFlow`, không viết lại engine, argv[1] = đường node để `main()` của script không tự chạy), PATH thêm thư mục adb; kết quả che secret, `orrery-run.json` trong `.jin/qa/runs/<stamp>/`, giữ 5 lần chạy có marker; `ccm:qa-scn-image` chỉ PNG trong `.jin/qa`; `ccm:qa-scn-export` ghi `.planning/qa/<ngày>/QA.md` (có rồi thì `QA-<stamp>.md`) |
| `apps/core/crates/core-desk/src/qa_lab/case_plan.rs`, `case_rec.rs` | G18: screenrecord đoạn 180 s nối tiếp (max 10 đoạn), logcat threadtime vào ring 60 000 dòng (giờ máy tính), `gfxinfo reset` lúc Ghi + `parse_gfxinfo` lúc Stop, `dumpsys package` lấy version; Stop ghi `.jin/qa/cases/<stamp>/` `video-N.mp4`, `log.txt` (che secret), `case.json`, `case.md`; max 2 case cùng lúc; `ccm:qa-case-send` = `desk:tg-report` với `case.md` |
| `apps/core/crates/core-desk/src/qa_lab/watch_state.rs`, `watch.rs` | G19: `adb logcat -v threadtime -T 1 *:E` mỗi máy chỉ khi bật (max 4), gom 1.5 s, chữ ký lưu `CCM_DATA_DIR/crash-watch.json` (max 100, đếm + tên máy, dòng đã che); push qua `desk:phone-episode` reason `note` (`PushGate`: max 1 tin / 60 s gộp nhiều chữ ký, 1 chữ ký / 30 phút), tên máy từ trang, không gửi serial |

- Bất biến: không tự bật watch (không lưu trạng thái bật, app thoát / rút máy là dừng); không đọc ảnh bằng AI (diff pixel của `qa-run.mjs`); "Gửi cho agent" chỉ `run.fillAgent` (điền sẵn).
- Test `qa_lab/tests.rs` (fixture logcat), web `features/qalab/lib/qaLab.test.ts` (cùng fixture, khớp key).
