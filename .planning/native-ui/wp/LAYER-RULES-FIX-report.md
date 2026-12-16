# LAYER-RULES-FIX report (16/12/2026)

Kết quả: `cargo test --locked -j 3 -p layer-rules` xanh (11/11).

## 1. facade_exports_only_listed_functions
- Giữ `api_failure`, `set_look_bounds`, `look_bounds` là façade công khai (ffi `handle.rs:58,117,121` đang gọi).
- `apps/core/crates/layer-rules/tests/support/rules.rs` (`FACADE`): thêm `appearance_zoom`, `set_appearance_zoom`, `api_failure`, `set_look_bounds`, `look_bounds`.
- `.planning/native-ui/SPEC-00-architecture.md` bảng 5.3: thêm 3 dòng (zoom, `api_failure`, look bounds) + đoạn nêu các `pub use` của façade; dòng changelog cuối file `WP-LAYER-FIX`.

## 2. ffi_swift_uses_only_facade
- `host-core/src/facade.rs`: thêm `appearance_zoom(&Path) -> f64`, `set_appearance_zoom(&Path, f64) -> f64` (clamp, chỉ ghi khi đổi, giữ field khác vì dùng `Store`), và `pub use` `AppearanceStore`, `APPEARANCE_FILE`, module `autostart`, `channel`, `tray_state`, `tray_waiting`.
- `ffi-swift/src/shell.rs:4-5` import qua `host_core::facade`; `zoom_in` / `set_zoom_in` gọi façade; `channel::...` thay `host_core::channel::`.
- `ffi-swift/src/tray.rs:1-2` import qua `host_core::facade::{tray_state, tray_waiting}` (test cũng báo 2 dòng này, ngoài danh sách chủ nhân nêu).
- Hành vi giữ nguyên; test zoom ffi-swift vẫn xanh.

## 3. manifests_follow_edge_table
- `rules.rs`: `core-vm` Ext thêm `qrcode` (default-features off, chỉ tính ma trận, không IO); `core-syntax` thêm `streaming-iterator` (dep bắt buộc của tree-sitter `QueryMatches`); `apps/win` internal thêm `e2e-host`, `e2e-proto` (optional, feature `e2e`; test `e2e_crates_are_only_optional_dependencies` vẫn xanh).
- SPEC-00 mục 3 (bảng phụ thuộc cho phép) cập nhật cho `core-vm`, `core-syntax`; changelog ghi `apps/win`.

## 4. pure_crates_have_no_thread_or_io
- `std::fs::` ở `core-vm/src/fonts.rs:189` nằm trong test inline đọc `fonts.ts` (không phải code production). Dời test `fonts_catalog_matches_web_order` + helper sang `apps/core/crates/core-vm/tests/fonts_web_parity.rs`; `src/fonts.rs` không còn IO. Không cần sửa apps/win / ffi / mac.

## Test
- `-p layer-rules` xanh; `-p ffi-swift`, `-p core-vm`, `-p core-syntax` xanh; `-p host-core` 1181/1182 trong lần chạy chung, test `remote::viewer_tests::watch_events_reach_only_the_watching_device...` fail do tải (3 job song song), chạy riêng xanh (không liên quan thay đổi).
- clippy `--no-deps --all-targets -- -D warnings` cho host-core, ffi-swift, core-vm, layer-rules: sạch.
- `node scripts/index-check.mjs`: ok.
- Chưa chạy: `apps/win` build / test (không sửa source apps/win), `mac-core.mjs` + `swift test` (chữ ký FFI export không đổi). Chủ nhân tự build nếu cần.

## Index
`.code_index/{host-core-identity,mac-ffi-gaps,fonts,core-syntax}.md` + 1 dòng `_meta.md` (7805 B).
