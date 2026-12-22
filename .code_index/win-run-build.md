# win-run-build: nhập cấu hình, kiểm bản build, so APK (X6, 22/12)

Đường vào: hàng công cụ Run pane (`run/render.rs`), `RunTool::{Import,BuildCheck,ApkCompare}` -> `app/root_sheets.rs`. Chuỗi: `apps/win/i18n/x6/`, chữ kết quả dùng lại catalog `ui-base` (`buildCheck.* / buildCompare.* / apkSize.*`) qua `base_args`.

| File (`apps/win/src/`) | Vai trò |
|---|---|
| `features/run/import.rs` `ImportSheet` | 2 bước `ccm:run-configs` rồi `ccm:run-config-import [root,"scan"]` (không ghi); chọn rồi mới gửi `[root,[ids]]` |
| `vm/run_import.rs` | `classify` (đã nhập theo id, trùng tên), `summary` / `mask_command` che env + define + token |
| `features/run/build_check.rs` + `build_rows.rs` | tab Kết quả / Bản đã kiểm / So sánh: `ccm:build-pick|check|skip|history|compare`; `skip` 1 confirm (core không hỏi) |
| `features/run/apk_compare.rs` + `apk_rows.rs` | `ccm:apk-pick` x2, `ccm:apk-compare` 2 lượt (đảo chiều) để có manifest cả hai; quyền thêm / bỏ tính ở app, thiếu manifest thì không hiện |
| `vm/run_build.rs` | đổi đơn vị, trạng thái, xu hướng |

## Core
`ccm:run-config-import` nhận tham số 2 `pick`: null = nhập tất cả như cũ, `"scan"` = chỉ trả config tìm được, mảng id = chỉ nhập id đó; id đã có không bị ghi đè (`core-desk/src/run/{ipc,manager}.rs`, `ui-api/src/run/mod.rs` `RunImportReq`).

## Cố ý không nối
- `ccm:run-emulators` / `run-launch-emulator`: Devices đã có danh sách AVD + mở; Run pane chỉ dẫn sang (`RunUiEvent::Emulators`). `start_avd` bỏ lần bấm khi đang bận.
- `ccm:build-scan|clean|cancel`: Disk clean có sẵn mục `node_modules` / `build` (`host-core/src/disk/clean_dev.rs`); nút "Dọn thư mục build" mở Disk clean.

## Bất biến
- Sheet có `timeout()` nên trả lời của lượt cũ bị bỏ.
- Sheet nhập không bao giờ gọi `run-start`; config `imp-` còn qua `trust-config` khi chạy.

Test: `tests/run_x6.rs` (suite), `tests/run_x6_core.rs` (`[[test]]` riêng, core thật, thư mục tạm).
