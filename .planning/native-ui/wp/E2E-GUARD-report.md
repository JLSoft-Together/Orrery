# E2E-GUARD: chặn feature e2e ở kênh preview / stable

## Làm được
- `apps/win/build.rs` (sửa) và `apps/core/crates/ffi-swift/build.rs` (mới): `rerun-if-env-changed=ORRERY_CHANNEL`, `rustc-check-cfg=cfg(orrery_release_channel)`, emit cfg khi kênh là preview hoặc stable.
- `apps/win/src/lib.rs` và `apps/core/crates/ffi-swift/src/lib.rs` đầu file: `#[cfg(all(feature = "e2e", orrery_release_channel))] compile_error!(...)`.
- `layer-rules/tests/e2e_rules.rs`: `GUARD_PENDING` rỗng.
- Kênh qa, dev, để trống: build bình thường (`dist-native.mjs` chỉ đặt preview / stable).

## Test
- `cargo test --locked -j 3 -p layer-rules`: xanh (5 + 11).
- ffi-swift `--features e2e`: stable FAIL compile_error; qa và để trống PASS.
- apps/win `--features e2e`: stable FAIL; qa PASS.
- clippy -D warnings: apps/win sạch (1 warning deprecated rustls có sẵn ở host-core); ffi-swift bị chặn bởi 3 lỗi clippy có sẵn ở core-transcript, ngoài phạm vi.
