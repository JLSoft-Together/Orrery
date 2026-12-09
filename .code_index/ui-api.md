# ui-api (native UI, P1)

Khung API có type thay kênh `ccm:*` (SPEC-02 mục A). WP-02.1 mới dựng khung + 2 kênh mẫu `ccm:cmdhist-list`, `ccm:cmdhist-add`. ts-rs và domain khác ở WP-02.2 trở đi.

## File chính

| File | Nội dung |
|---|---|
| `apps/core/crates/ui-api/src/error.rs` | `UiError { code, detail }` (alias `ApiError`), `ErrorCode` (camelCase, `#[serde(other)] Unknown`), `scrub` |
| `apps/core/crates/ui-api/src/args.rs` | `FromArgs` (tham số vị trí `&[Value]`), `nth`, `parse`, `text`, `count` |
| `apps/core/crates/ui-api/src/legacy.rs` | `Legacy::on(channel, LegacyShape, f)` đăng ký handler typed vào `core_desk::Desk`; `adapt` |
| `apps/core/crates/ui-api/src/registry.rs` | `Registry::standard()` đọc `apps/core/crates/ui-api/src/channels.tsv` (404 kênh invoke của shim, `typed` / `legacy`) |
| `apps/core/crates/ui-api/src/cmdhist.rs` | domain mẫu: `CmdHistService`, `register_legacy`, `register`, `CHANNELS` |
| `apps/core/crates/ui-api/tests/inventory.rs` | shim = registry (404), ratchet `inventory.lock`, kênh `ccm:` của `Desk::standard` đều có, typed khớp module |
| `apps/core/crates/ui-api/tests/contract.rs` | fixture `tests/contract/*.json` `{args, output}`, `same()`, so handler typed với handler cũ |

## Bất biến

- `detail` của `UiError` đi qua `scrub`: path tuyệt đối thành `<path>`, `KEY=value` thành `KEY=<redacted>`, max 200 ký tự. Dùng `with_detail` / `invalid` / `failed`, không gán field tay.
- `LegacyShape::Plain`: lỗi thành `DeskError::Failed(<code>)`; `OkError`: `{"ok": false, "error": <code>}` (hình dạng cũ ở `preview/ipc_git.rs`).
- Chuyển 1 kênh: sửa dòng kênh trong `channels.tsv` sang `typed`, thêm vào `CHANNELS` của module, giảm `tests/inventory.lock` cho khớp (test bắt cả 2 chiều).
- `ui-api` phụ thuộc `core-desk`, nên `core_desk::Desk::standard` KHÔNG tự gọi `ui_api::*::register`. Bên nào dựng Desk (apps/win, `ffi-swift`, hoặc glue ở WP-02.3) gọi `ui_api::cmdhist::register` SAU `Desk::standard`; `Desk::on` ghi đè handler, danh sách kênh theo module không trùng.
- `ccm:cmdhist-remove` còn ở `core-desk/src/cmdhist.rs` với Mutex riêng; khi cả 2 bên cùng đăng ký thì add / remove không chung lock. Chuyển nốt remove ở WP-02.3.
- Request không `deny_unknown_fields`; `FromArgs` lenient giống handler cũ (tham số sai kiểu thành chuỗi rỗng / `None`, handler trả `[]` hoặc `false`).

## Liên kết

- Spec: `.planning/native-ui/SPEC-02-ui-api-core-vm.md` mục A4, A5, A7; `SPEC-00-architecture.md` mục 3.1, 6.
- `host-core.md` (layer-rules, `RULES` đã có cạnh `ui-api`).
