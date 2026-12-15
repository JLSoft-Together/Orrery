# core-vm: run + devices (WP-08.P9.1)

View-model thuần cho P9 (Run pane, Devices), port từ `apps/web/src/features/{run,devices}/lib/*`, khớp TS qua golden. Không IO: host đọc / ghi prefs, gọi `ui-api`.
Report: `.planning/native-ui/wp/WP-08.P9.1-report.md`.

## run (`apps/core/crates/core-vm/src/run/`)
- `ui/{mod,types,config}.rs` (runUi: issue key, run badge, config issues / changes, env rows, project mark, run step), `history.rs` (normalize_line viết scanner tay, compare_runs, `to_fixed` làm tròn hòa lên như JS), `auto_reload.rs`, `apk.rs` (`AutoApk`, prefs `ccm.run.apkAuto`, key = `dir_key(root)`), `apk_offer.rs`.
- `multi.rs` (multiRun + phần thuần multiRunUi; `run_many` chạy tuần tự, trait `MultiDeps` sync, không có `pool`), `multi_deps.rs` (resolve_build, assemble_info, open_spec, issue_text).
- `crash/{mod,parse,files,prompt,redact}.rs` (runCrash: Android FATAL, ANR, Flutter caught / unhandled; `redact_line` + `sanitize` bằng scanner tay vì `Re` backtrack đệ quy tràn stack với dòng dài; `crash_prompt` nhận thêm `offset_min`).
- `mcp.rs` (chỉ phần thuần của mcpRun: `last_error`, `log_select` nhận closure `matches`, `clamp_lines`, `run_phase`; không port `createRunCalls` async, `compileLogMatch`), `memory_doctor.rs` (không port bridge), `i18n_report.rs`.
- `lib_versions/{ver,parse,rows}.rs` (bản core-vm của `packages/shared/src/libVersions.ts`, core-vm không dep core-desk; 4 parser toml / gradle / pubspec / package.json), `release_check.rs` (callback `describe`).

## devices (`apps/core/crates/core-vm/src/devices/`)
- `merge.rs` (merge_devices, choices; prefs `ccm.deviceMerge` `{merged, split}` max 200 mỗi list qua `choices_write` -> `PrefWrite`; `AdbDevice`, `AvdInfo`, `RemoteDevice`, `DeviceRow` giữ field lạ qua flatten), `emulators.rs`, `app_data.rs`, `dev_files.rs`, `browser.rs`.
- `apk_size.rs`, `perf.rs`, `inspect.rs` (có `sanitize` / `truncate` UTF-16), `ui_test.rs`, `a11y.rs` (contrast), `actions.rs` (`row_action`, so version), `model.rs` (chỉ kiểu; `devices.ts` toàn bridge IO nên không có hàm để port).
- `PrefWrite` dùng lại `agent_tools::prefs::PrefWrite`. Helper dùng lại: `update::state::to_fixed`, `settings::bug_report::fmt_number` (đã `pub(crate)`), `collate::locale_compare`, `Re::find_all` (mới ở `js_re.rs`).

## Golden
- Target `run_*` (ui, history, auto_reload, apk, multi, multi_deps, crash, crash_prompt, mcp, memory_doctor, i18n_report, lib_versions, release_check) và `dv_*` (merge, emulators, app_data, dev_files, apk_size, perf, inspect, ui_test, a11y, actions) trong `apps/web/src/golden/targets.ts`. Runner `tests/golden_fns/run_{a,b,c,d}.rs`. Unit: `tests/run_{a_logic,b_mcp,d_devices}.rs`.
- `run_crash_prompt`: fixture `at` khoảng 1970, ICU trả +8 cho Asia/Ho_Chi_Minh; runner ép offset 480 khi `at < 100_000_000_000`.
- TS test mới cho golden: `devices/lib/deviceA11y.golden.test.ts` (canvas nhỏ thay `Uint8ClampedArray` 80k), `devices/lib/deviceActions.test.ts`.
- Không vào golden: hàm async / mock vi (`runMany`, `maybeAutoOffer`), `withCert` (so identity), `groupSort` / `groupColor` (TS không test), `browserDevices` (TS không test); đều có test Rust.
