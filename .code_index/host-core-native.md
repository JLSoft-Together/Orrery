# host-core-native: ipc dispatch, RoutedWorkspace, façade, ffi-swift (WP-01.11, 01.13, 01.14a, 02.0f)

Cửa chung cho mọi vỏ (Tauri hôm nay, mac / win native sau) để gọi lõi mà không qua Tauri.

## Đường vào

- `apps/core/crates/host-core/src/ipc/mod.rs::dispatch(core, CallerPage, channel, args)`: kênh `ccm:*` của trang, 1 bản cài.
- `apps/core/crates/host-core/src/facade.rs`: lối vào duy nhất của `ffi-swift` (`prepare`, `attach`, `boot` (Desk + MCP + serve nhúng), `monitor_attach` / `monitor_send` (TrustedTap), `term_hub`, `shutdown`, `vm`, `web_boot`, `mac_adopt_login_shell_path`, `log_line` + `pub use` type). WP-06.0.
- `apps/core/crates/ffi-swift/src/lib.rs`: UniFFI namespace `orrery_core`, staticlib `libffi_swift.a`.
- `scripts/mac-core.mjs`: build `OrreryCore.xcframework` + `OrreryCore.swift` (SPEC-06 mục 1.4).

## File chính

| File | Nội dung |
|---|---|
| `apps/core/crates/host-core/src/ipc/mod.rs` | `LOCAL` (16 kênh không cần cửa sổ), `CallerPage::{Main, Compact, Other}` (`of(label)`, `answers_asks` chỉ `Main`), `handles` (local + files + chat + remote + disk + preview, không gồm Desk), `dispatch` (rơi xuống `call_desk`, kênh không `ccm:` = `not ported: <c>`), `start_dir`, `endpoint_reply`, `is_web_url` |
| `apps/shell/src/ccm.rs` | vỏ chỉ còn kiểm trust + 8 kênh cửa sổ / guest / capture / drop (`LOCAL`) + `prefs`; còn lại `host_core::ipc::dispatch` trong `spawn_blocking`; test `every_shim_channel_has_a_receiver` |
| `apps/core/crates/host-core/src/workspace/routed.rs` | `Route { Native, Page }`, `Phase` P3..P11, `PHASE = P3`, `route(phase, action)` (P3: mọi action `Page`), `RoutedWorkspace` (page lấy từ `HostCore::page()`, không có page thì `Offline`) |
| `apps/core/crates/host-core/src/effects.rs::NullEffects` | `ShellKind::Page` đặt `NullEffects`; `HostCore::effects()` luôn trả 1 bản, `is_native()` |
| `apps/core/crates/host-core/src/web.rs` | `WebBoot { url, init_script }` (`Debug` = `<redacted>`), `embed_query` (`app`, `workspace`, `root`), `HostCore::web_boot`, `web_token` (64 hex, 1 lần / core) |
| `apps/core/crates/host-core/src/frames.rs` | re-export `VmHandle`, `Frame` (= `VmFrame`), `FrameSink`, `VmView` từ `monitor`; frame thật sau `boot_with`, chưa boot thì 1 frame rỗng (xem `host-core-vm.md`) |
| `apps/core/crates/host-core/tests/headless.rs` | G1 headless: `FakeUi` + `FakeWorkspace`, MCP HTTP thật (`tools/list`, `list_servers`, `todo_*`, `list_sessions`, `open_session` -> `unavailable`), chỉ `emit` tới UI, `strong_count == 1` sau `shutdown`; native không page -> `unavailable` |
| `apps/core/crates/ffi-swift/src/{handle,ui,effects,vm,monitor,term,dto,error}.rs` | `core_prepare` (async, config từ `ShellConfig::from_env`), `core_prepare_env(cfg, env, inherit)` (`facade::config_from`), `CoreHandle` (`attach`, `boot`, `monitor_attach` -> `MonitorTapFfi`, `monitor_send`, `term_hub` -> `TermHubFfi` (`open`, `owners`) -> `TermPaneFfi`, `shutdown`, `web_boot`, `vm`, `data_dir`), `HostUiCallback`, `UiEffectsCallback`, `VmObserver`, `MonitorObserver`, `TermSinkCallback`, DTO, `OrreryError` (+ `Unavailable`) |
| `apps/core/crates/host-core/src/instance.rs`, `apps/core/crates/ffi-swift/src/instance.rs` | WP-10.1 mac: façade `instance_acquire` + `Instance::publish` / `publish_headless` (ctl `quit` -> `confirm_quit`, `link` -> `links::handle`, compat socket Tauri 4.x bản release); FFI `instance_acquire(InstanceRequestDto, InstanceAskCallback)` -> `InstanceStartDto`, `InstanceFfi` (`publish(core, InstanceEventCallback)`, `release`). Chi tiết `core-instance.md` |
| `apps/core/crates/ffi-swift/src/hot.rs`, `include/orrery_term.h`, `tests/term_hot.rs`, `benches/term_hot.rs` | WP-03.9 đường nóng byte PTY (C ABI, chọn ở S2): `orrery_term_set_byte_cb(ctx, cb)` / `clear` / `pause_read(pane)` / `resume_read(pane)`, `cb(ctx, pane, ptr, len)` gọi trên IO thread của hub; `TermHubFfi::open_hot(what, cols, rows, pane_id, sink)` đưa `TermEvent::Data` qua cb, mọi event khác qua `TermSinkCallback`; `TermPaneFfi::set_read_paused`; `detach` / `kill` / drop huỷ đăng ký pane |
| `apps/core/crates/ffi-swift/tests/no_secret.rs` | Record UniFFI không có field `app_key`/`token`/`secret`/`password`/`api_key`, allowlist `WebBootDto` |
| `apps/core/crates/ffi-swift/smoke/` | SwiftPM smoke (XCTest gọi `corePrepare` / `attach` / `webBoot` / `vm`); `Frameworks/`, `Sources/OrreryFFI/` sinh bởi `mac-core.mjs`, gitignore |

## Bất biến

- Mọi kênh trong `apps/shell/src/shim.js` có người nhận: vỏ (`ccm.rs::LOCAL`, `prefs`), `host_core::ipc::handles` hoặc `Desk::channels` (`ccm:deepseek-*` chỉ có khi `CCM_DEEPSEEK_FEATURE=1`).
- Ask / reply, `orrery-ready`, badge, tray waiting, menu toast sync chỉ nhận từ `CallerPage::Main`.
- `HostUi` có thêm `set_clipboard_image(bytes)` (ảnh mã hoá, vỏ decode) và `window_background(hex)`; mọi vỏ mới phải cài.
- Vỏ không truy cập field `HostCore` qua `Shell` (đã bỏ `Deref`): luôn `shell.core.x`.
- `ffi-swift` chỉ dùng `host_core::facade` (`layer-rules::ffi_swift_uses_only_facade`); hàm façade mới phải có trong `FACADE` + SPEC-00 mục 5.3.
- `facade::prepare` mở `core_prefs::Prefs` (`HostCore::use_prefs`) và flush ở `at_stop`; vỏ Tauri vẫn tự mở prefs của nó.
- `mac-core.mjs`: stamp ghi sau cùng (build hỏng không để stamp đúng); lần 2 không đổi gì chỉ stat file, không gọi cargo.
- Đường nóng `hot.rs`: gọi cb dưới khoá của pane + `RwLock` sink, nên `clear_byte_cb` / `unregister` ở thread khác chỉ trả về khi cb đang chạy xong (sau đó Swift free ctx được); gọi từ trong cb thì hoãn tới sau cb, không chờ. `pause_read` chặn thread IO của pane (deadline chờ resume max 5s rồi tự resume); hub chỉ có 2 worker `term-hub` nên pause nhiều pane cùng lúc làm pane khác chờ. Panic trong cb bị `catch_unwind`.

## Liên kết

- Spec: `.planning/native-ui/SPEC-01-host-core.md` mục 7, WP-01.11/13/14a; `SPEC-02-ui-api-core-vm.md` WP-02.0f; `SPEC-06-mac-swiftui.md` mục 1.4, 2.1.
- Report: `.planning/native-ui/wp/WP-01.11-report.md`, `WP-01.13-report.md`, `WP-01.14a-report.md`, `WP-02.0f-report.md`.
- Index kế: `host-core.md`, `host-core-io.md`, `shell.md`.

## WP-06.0

- `host-core/src/term_hub.rs`: `TermHub` (runtime tokio 2 luồng riêng, `PtyHost::endpoint` + `term_core::PtyClient`), `TermOpen` (`Attach` own / view, `Shell` integrate, `Agent` claude / codex + model, shim), `TermEvent`, `owners_of`, `TermPane` (`input`, `resize`, `detach`, `kill`). Token / URL hub không ra khỏi Rust.
- Test: `host-core/tests/native_boot.rs` (boot serve thật cổng trống, snapshot qua tap, `PortInUse` lần 2, shutdown tắt `/health`, boot headless + frame VM có header / usage, `config_from`), `ffi-swift/tests/native_core.rs` (prepare + boot + tap + resync + frame VM + shell PTY hub `echo`, `owner_of`, `send_keys`, bookmark qua FFI; `core_prepare_env`).
- WP-VM-ENTITIES: mac lấy mọi entity qua `VmHandleFfi` (`FrameDto.entities`); `monitor_attach` / `monitor_send` còn export cho test cũ, app mac không gọi nữa.
- WP-HC-WIRE: pump dẫn xuất (header / rail / inbox / usage), TermHub marks + menu, façade `boot_with` / `config_from`: `host-core-vm.md`.
- `config_from(version, args, &get)` đọc `HOME` / `USERPROFILE` / `CLAUDE_CONFIG_DIR` / `CODEX_HOME` / `CCM_CODEX` / `CCM_DEEPSEEK` / `CCM_VERIFY_PROCESSES` chỉ qua `get` (`ShellConfig::from_lookup` -> `ServeConfig::from_vars`); test `the_monitor_sources_come_from_the_lookup_not_the_process_env`. Còn đọc env process: `CCM_KEYRING_SERVICE` (chỉ `devtools_gate`), `CCM_E2E_*` (core-desk power / agent_data), `CCM_LAYOUT_*` (`apply_layout_env` chỉ trong `from_env`), desk wire / mcp / chat_src (`Sys::from_env`, bỏ qua khi `headless`).
