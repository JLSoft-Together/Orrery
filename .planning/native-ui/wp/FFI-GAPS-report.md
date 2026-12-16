# FFI-GAPS: báo cáo

Ngày 2026-12-16. Chưa commit. Chỉ Rust (`ffi-swift`, `host-core`); không đụng `apps/mac`, `apps/win`. Không chạy `scripts/mac-core.mjs` (agent mac đang dùng xcframework; main chạy sau).

## Làm được
1. Lỗi Api: `OrreryError::Api { code: String, detail: Option<String> }`. `host_core::facade::api_failure(&str)` đọc `code`, `code: detail` hoặc JSON `{code, detail}` (7 mã khớp `AppError` Swift). `ipc_dispatch`: khớp mã thì `Api`; không khớp (gồm `not ported: ...`) giữ `Unavailable`; args JSON hỏng = `Api{invalid}`.
2. Bounds: `facade::set_look_bounds / look_bounds` (ghi `HostCore.look` rồi save, nên save theme / locale sau đó mang bounds mới, không đè). FFI `CoreHandle.set_look_bounds(BoundsDto)` / `look_bounds()`. Test host-core + ffi: set bounds, gửi `ccm:appearance` + `ccm:locale`, bounds còn nguyên cả RAM lẫn file.
3. Huỷ: `CoreHandle.ipc_dispatch_cancel(page, channel, argsJson, cancel: CancelToken?)`; token đã huỷ thì trả `Api{cancelled}` và không chạy (test: file appearance không được tạo). Huỷ giữa chừng chưa có (facade đồng bộ). `ipc_dispatch` cũ giữ nguyên chữ ký.
4. Motion / sky (`ffi-swift/src/motion.rs`): enum `MotionModeDto`, `MotionTokenDto`, `MotionEaseDto`; record `MotionParamsDto`, `SpinnerFrameDto`, `CheckPopDto`, `SkyLayerDto`, `SkyTileDto {width, height, rgba}`, `SkyGridDto`; hàm `motion_effective`, `motion_token_ms`, `motion_params`, `motion_stagger_ms`, `motion_ease_points`, `motion_ease_value`, `motion_spinner_frame`, `motion_bell_angle_deg`, `motion_check_pop`, `sky_layers`, `sky_tile_grid`, `sky_rasterize` (scale kẹp 1..4).

## API cho Swift nối
- `IpcReply.error` (`OrreryBridge/FfiChannels.swift:18`): thêm `if let e = error as? OrreryError, case .Api(let code, let detail) = e { return .failed(...) }`; hoặc map thẳng `AppError(code: code, detail: detail)` ở nơi gọi. Hiện `.Api` rơi xuống nhánh cuối `.failed(String(describing:))`. Nếu có `switch` exhaustive trên `OrreryError` (`ErrorMap.swift`, `CoreLifecycle.swift:99` có `case .start / .config / .unavailable`) thì thêm `.Api`.
- Bounds: `CoreBoundsPort` gọi `handle.setLookBounds(bounds:)` khi core đang chạy (trước boot vẫn ghi file qua `setAppearanceBounds`); đọc `handle.lookBounds()`.
- Huỷ: `CancelScope.run` truyền `CancelToken` vào `handle.ipcDispatchCancel(page:channel:argsJson:cancel:)`, bắt `.Api("cancelled", _)` -> `AppError.cancelled`.
- Motion / sky: `motionEffective(stored:osReduced:)`, `motionTokenMs(mode:token:)`, `motionParams(mode:)`, `motionSpinnerFrame(mode:elapsedMs:)`, `motionEaseValue(ease:t:)`, `skyLayers(starsOn:dark:)`, `skyRasterize(layer:scale:)` -> bytes RGBA straight alpha (`CGImage` + `CGDataProvider`, tile lặp theo `skyTileGrid`).

## Lệch / lưu ý
- Giữ `Unavailable` cho `not ported:` để `ChannelError.notPorted` vẫn chạy.
- `ipc_dispatch_cancel` mới thêm thay vì đổi `ipc_dispatch`, nên Swift cũ còn biên dịch.
- Binding Swift + xcframework chưa sinh lại (main chạy `node scripts/mac-core.mjs` sau).

## Test
- `cargo test --locked -j 4 -p ffi-swift`: xanh (25 unit gồm 4 test motion / sky, `tests/api_gaps.rs` 3 test mới).
- `cargo test --locked -j 4 -p host-core`: xanh (1155 unit, thêm 2 test facade).
- `cargo clippy --locked --no-deps --all-targets -p ffi-swift -p host-core -- -D warnings`: sạch.
- `node scripts/index-check.mjs`: xem dòng cuối lần chạy trước khi giao.
