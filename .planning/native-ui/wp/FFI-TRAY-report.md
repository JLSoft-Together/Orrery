# FFI-TRAY: export trạng thái tray cho Swift

Đóng mục "Lệch spec 1" của WP-06.8.

## File
- Mới `apps/core/crates/ffi-swift/src/tray.rs` (~170 dòng, gồm 6 test)
- Sửa `apps/core/crates/ffi-swift/src/lib.rs` (`mod tray` + `pub use`)
- host-core không sửa (mọi hàm đã `pub`)

## API Swift (UniFFI)
- `trayState(locale:waitingJson:) -> TrayStateSummaryDto` (JSON `{total,running,errors,rows:[{id,agent,project,question}]}`, JSON hỏng = rỗng)
- `trayResolve(waiting:running:errors:) -> TrayStateDto`
- `trayTooltip(locale:waiting:running:errors:) -> String`
- `trayRowLabel(agent:project:question:) -> String`
- `TrayStateDto`: `.idle .running .needs .error`
- `TrayWaitingRowDto{id, menuId, label}`; `TrayStateSummaryDto{state, waiting, running, errors, tooltip, header, rows}`

Chữ lấy catalog `host.tray.*` platform Mac; locale lạ = vi. Gate 1 s chưa export (giữ ở Swift `TrayModel`).

## Test
`cargo test --locked -j 4 -p ffi-swift` xanh (17 lib test, 6 mới: 0 chờ, có chờ, có lỗi, running, en/vi, clip label). Clippy `-D warnings` sạch.

## Việc kế (apps/mac, agent khác)
Chạy `node scripts/mac-core.mjs`, thay `TraySummary` / resolve / tooltip / row label Swift bằng gọi các hàm trên.
