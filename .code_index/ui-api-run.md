# ui-api: domain run + devices + preview typed (WP-02.17c)

Khung chung, bất biến: `ui-api.md`. Kiểu bọc giống `ui-api-git.md`: `bind::<Req, Resp>(desk, MODULE, channel)` (ở `git/fwd.rs`) bắt handler cũ qua `core_desk::Caller::handler` TRƯỚC khi đăng ký typed đè lên cùng kênh; manager / state (RunManager, DeviceManager, FlutterPreview, LazySvc layout) vẫn ở `core-desk`, không nhân đôi.

| File | Nội dung |
|---|---|
| `apps/core/crates/ui-api/src/pos.rs` | `pos_req!(Name { 0 field: kind, ... })`: Req từ tham số vị trí; kind `s` String, `b` bool, `u` u64, `v` Value; `to_args` luôn đủ arity (Null cho field vắng) |
| `apps/core/crates/ui-api/src/run/{mod,types}.rs` | 27 kênh `ccm:run-*`: `RunConfig` (enum tag `type`: flutter / android / custom), `RunSession`, `RunResult` (untagged Failed / Done), `RunEnv` (tag `kind`), `RunDetectResult`, `ToolchainReport`, `RunHistory*`, `RunSettings`, `RunTemplates` |
| `apps/core/crates/ui-api/src/devices/conn.rs` | 23 kênh `ccm:dev-*` (kết nối, uidump, ui-read / set / restore, manifest, launch) + `ccm:avd-*` |
| `apps/core/crates/ui-api/src/devices/data.rs` | 25 kênh: `dev-rec-*`, `devfs-*`, `perf-*`, `appdata-*` |
| `apps/core/crates/ui-api/src/devices/tools.rs` | 17 kênh: `dev-install` / `open-pair` / `reverse` / `pkg-version` / `variant` / `built-apk`, `apk-*`, `capture-*`, `phone-*` |
| `apps/core/crates/ui-api/src/devices/types{,_data,_misc}.rs` | Resp: kết quả lỗi dùng chung `wire::PreviewOutcome<T>` (`{ok:false,error,detail?}`), alias `DevResult`, `DevCapture`, `PerfMeasure`, `ApkResult`... |
| `apps/core/crates/ui-api/src/preview/{mod,types}.rs` | 19 kênh: `ccm:layout-*`, `ccm:drawable-render`, `ccm:layouts-*`, `ccm:fwp-*`; lỗi layout là `LayoutOutcome<T>` (`{ok:false,code,detail?}`, khác `error`) |
| `apps/core/crates/ui-api/tests/rd/mod.rs` | world tạm (HOME, PATH rỗng, bỏ `ANDROID_*` / `FLUTTER_ROOT`), host giả (`gate.dir`, `preview.allowed`, `devices.owner`...), `fake_adb(on)` ghi script `adb` giả vào PATH, `run_pairs` chạy cùng 1 kịch bản trên `Desk::standard` cũ và `Desk::standard` + `register` typed |
| `apps/core/crates/ui-api/tests/contract_{run,devices,preview}.rs` | so JSON cũ / typed từng bước, fixture `tests/contract/ccm_<kênh>[.fail].json` ghi bằng `UI_API_RECORD=1 cargo test -p ui-api --test contract_devices`, `inline()` là shape thành công không dựng được trong CI (session đang chạy, history, apk, perf, db) viết tay theo `packages/shared/src/{run,devices,devFiles,devPerf,appData,apk,phone,flutterPreview}.ts` |

## Bất biến

- 111 kênh desk typed: run 27, devices 65 (conn 23, data 25, tools 17), preview 19. `register(desk, env)` gọi SAU `Desk::standard` (thiếu handler cũ thì kênh trả `notFound`).
- Không process thật: test đặt `PATH` chỉ có thư mục tạm, nên adb / flutter / emulator vắng, kết quả `adb-missing`, `flutter-missing`, `emulator-missing`; kịch bản "fake adb" dùng script sh trả `devices -l`, `dumpsys package`, `install` -> `Success`. `layout-download` chỉ chạy với confirm = false (`cancelled`) để không tải kit.
- Cấu hình chạy dùng `shared: false` trong test: `shared: true` ghi vào repo chung nên desk cũ và desk typed đụng nhau.
- Kênh chạm máy (`run-env` / `run-toolchain` android, `layout-status`) chỉ so cũ / typed, không ghi fixture (đường JDK theo máy).
- Resp ép từ `Value`: field handler cũ có mà struct thiếu sẽ rơi im lặng; shape mới phải có fixture hoặc dòng `inline()`. Phần sâu để `unknown` (`viewTree`, `diagnostics`, layout đã lưu, `scope` / `request` của `devfs-*`).
- Số lớn (`size`, `at`, `bytes`) dùng `f64` + `ts(type = "number")`; số nguyên nhỏ `u32` / `i32`.
- 2 kênh shell của domain devices (`ccm:capture-guest`, `ccm:capture-rect`, `apps/shell/src/ccm.rs`) chưa typed, chờ host-core.
