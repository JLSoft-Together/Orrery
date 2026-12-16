# mac-ffi-gaps: lấp chỗ Rust mac đang treo (FFI-GAPS)

Index kế: `mac-core.md`, `host-core-identity.md`, `motion.md`.

- `ffi-swift/src/error.rs`: `OrreryError::Api { code, detail }` (code: denied / notFound / busy / cancelled / invalid / failed / unknown). `CoreHandle::ipc_dispatch` map lỗi qua `host_core::facade::api_failure` (nhận `code`, `code: detail`, JSON `{code, detail}`); không khớp code thì giữ `Unavailable` (gồm `not ported: `); args hỏng = `Api invalid`.
- Huỷ: `CoreHandle::ipc_dispatch_cancel(page, channel, args_json, Option<CancelToken>)` kiểm token trước khi chạy, huỷ thì `Api{cancelled}`; chưa huỷ giữa chừng (host-core đồng bộ).
- Bounds: `CoreHandle::set_look_bounds / look_bounds` ghi vào `HostCore.look` (RAM + file) nên save theme / locale sau đó không đè; `set_appearance_bounds(dataDir)` chỉ dùng trước khi core boot.
- `ffi-swift/src/motion.rs`: `motion_effective`, `motion_token_ms`, `motion_params`, `motion_stagger_ms`, `motion_ease_points / value`, `motion_spinner_frame`, `motion_bell_angle_deg`, `motion_check_pop`, `sky_layers`, `sky_tile_grid`, `sky_rasterize` (RGBA8, scale 1..4) bọc `core_vm::{motion, sky}`. Test `tests/api_gaps.rs`.
