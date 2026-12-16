# FFI-SHELL

File: `apps/core/crates/ffi-swift/src/shell.rs` (mới, ~170 dòng gồm test), `src/lib.rs` (mod + pub use). host-core không sửa.

Export UniFFI:
- `BoundsDto` (x: i32, y: i32, width: u32, height: u32, maximized: bool; px vật lý như Tauri)
- `appearance_bounds(data_dir) -> BoundsDto?`, `set_appearance_bounds(data_dir, bounds)`
- `appearance_hidden_notice_shown(data_dir) -> bool`, `appearance_mark_hidden_notice(data_dir)`
- `launch_agent_state() -> bool`, `launch_agent_enable() throws`, `launch_agent_disable() throws` (LaunchAgents thật, exe hiện tại; lỗi = `OrreryError.Unavailable`)
- `channel_version() -> String`, `channel_name() -> String`

Lệch yêu cầu: bounds nhận `data_dir` (Swift lấy từ `CoreHandle.dataDir()`), vì không có API host-core resolve data dir mà không dựng cả ShellConfig (random key, port). Lưu ý: nếu core đang chạy giữ `look` trong bộ nhớ (HostCore.look), ghi file ngoài có thể bị ghi đè khi core save; win xử lý bằng LookStore + slot.

Test: 5 test trong `shell::tests` (round trip, giữ field khác, hidden notice, vòng LaunchAgent trong thư mục tạm, channel). `cargo test -p ffi-swift` xanh (11 + các file tests), clippy -D warnings sạch, `node scripts/mac-core.mjs --force` build xcframework OK.
