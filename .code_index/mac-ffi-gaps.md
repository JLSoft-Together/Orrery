# mac-ffi-gaps: lấp chỗ Rust mac đang treo (FFI-GAPS)

Index kế: `mac-core.md`, `host-core-identity.md`, `motion.md`.

- `ffi-swift/src/error.rs`: `OrreryError::Api { code, detail }` (code: denied / notFound / busy / cancelled / invalid / failed / unknown). `CoreHandle::ipc_dispatch` map lỗi qua `host_core::facade::api_failure` (nhận `code`, `code: detail`, JSON `{code, detail}`); không khớp code thì giữ `Unavailable` (gồm `not ported: `); args hỏng = `Api invalid`.
- Huỷ: `CoreHandle::ipc_dispatch_cancel(page, channel, args_json, Option<CancelToken>)` kiểm token trước khi chạy, huỷ thì `Api{cancelled}`; chưa huỷ giữa chừng (host-core đồng bộ).
- Bounds: `CoreHandle::set_look_bounds / look_bounds` ghi vào `HostCore.look` (RAM + file) nên save theme / locale sau đó không đè; `set_appearance_bounds(dataDir)` chỉ dùng trước khi core boot.
- `ffi-swift/src/shell.rs`: thêm `appearance_zoom` / `set_appearance_zoom` (level clamp `[-3, 3]` bước 0,5). `ffi-swift/src/kit_geom.rs`: hình học kit QR / markdown / chart (`mac-kit-widgets.md`). `theme_shape(key)` (`theme.rs`) cho `ThemeShape` (`mac-appearance.md`).
- `ffi-swift/src/motion.rs`: `motion_effective`, `motion_token_ms`, `motion_params`, `motion_stagger_ms`, `motion_ease_points / value`, `motion_spinner_frame`, `motion_bell_angle_deg`, `motion_check_pop`, `sky_layers`, `sky_tile_grid`, `sky_rasterize` (RGBA8, scale 1..4) bọc `core_vm::{motion, sky}`. Test `tests/api_gaps.rs`.

## Nối phía Swift (MAC-FFI-WIRE)

- Lỗi: `IpcReply.error` map `OrreryError.Api(code, detail)` thành `ChannelError.api(AppError)` (`Channels.swift`), `AppError(channel:)` trả nguyên enum; `Unavailable` vẫn qua `ChannelError.from(text:)` (`not ported:`) và `AppError.parse` chuỗi / JSON giữ làm dự phòng. `CoreBootError` (`ErrorMap.swift`) giữ `.Api` thành `.unavailable` vì boot không trả `Api`.
- Huỷ: `Channels` có thêm `call(_, _, cancel: CancelToken?)` (mặc định chuyển về `call` cũ); `FfiChannels` luôn gọi `ipcDispatchCancel`; `ApiDomain` bọc flight trong `CancelScope.run` nên waiter cuối rời thì token bị huỷ, Rust trả `Api{cancelled}` thành `.cancelled`.
- Bounds: `CoreBoundsPort(live:)` (`LiveBoundsApi`, `FfiLiveBounds`): core đang chạy thì `lookBounds()` / `setLookBounds`, chưa boot hoặc đã `requestQuit` thì `appearanceBounds` / `setAppearanceBounds`. `CoreLifecycle.liveHandle` (Mutex, set sau `boot`, xoá trước `shutdown`).
- `GatewayChannels(base:domains:)` (`OrreryBridge`): kênh thuộc domain thì đi `ApiDomain` (coalesce đọc, huỷ), còn lại `base`. `AppController` dùng cho domain `prompts` (`PromptStore` qua `app.channels`); lỗi `notFound` thành `.notPorted`, `failed("offline")` thành `.offline`. Các domain P3 còn lại chưa chuyển.

- Layer-rules fix (16/12): `shell.rs` zoom gọi `facade::appearance_zoom` / `set_appearance_zoom`; `tray.rs` / `shell.rs` dùng `host_core::facade::{tray_state, tray_waiting, autostart, channel}`.
- WP-04.15 mac: `theme_chrome(key, custom_json, random_json)` + `theme_pane(key)` trong `ffi-swift/src/theme.rs` (DTO `ChromeDto` / `PaneDto` export qua `lib.rs`); typealias ở `OrreryBridge/ThemeBridge.swift`.
