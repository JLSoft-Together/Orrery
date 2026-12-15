# WIN-HC-WIRE: apps/win trên host-core mới

## Kết quả

- `apps/win` build lại được. Nguyên nhân chính là `aws-lc-sys` (cần `windows.h`) do `ureq 3.6.0`: đã `cargo update -p ureq --precise 3.5.1` (`apps/win/Cargo.lock`).
- Code win đã dùng sẵn `TermEvent::Resized` / `Marks`, `monitor_attach` còn tương thích nên không lỗi biên dịch khác.

## Đổi

- `src/vm/core_env.rs`: bỏ `dev_core_bin`, `newest`, `apply_defaults` (và `set_var`); thêm `lookup(key)` (default Win đè env).
- `src/vm/core_source.rs`: `host_config` = `facade::config_from(version, &[], &core_env::lookup)`; `CoreSource::headless()` + `boot_with(&core, options)`.
- `src/main.rs`: bỏ gọi `apply_defaults`.
- `src/term/remote.rs`: `PaneHost::send_keys(owner, bytes)` (mặc định false).
- `src/term/hub.rs`: `owner` dùng `TermHub::owner_of(pid)`, `send_keys` dùng `TermHub::send_keys`.
- `src/term/pane_input.rs`: trả lời / ghi chú gõ qua `send_keys`, bỏ attach view + `VIEW_WAIT`.
- `tests/core_host.rs`: boot bằng `.headless()`.

## Test

- `cargo test -j 2`: 429 pass, 0 fail (trước 430; bỏ test `dev_core_bin`).
- `cargo clippy --all-targets --no-deps -D warnings`: sạch (chỉ 1 cảnh báo deprecated trong host-core `remote/relay.rs`, ngoài phạm vi).
- `node scripts/index-check.mjs`: ok.

## Còn lại

- `menu_choices` / `answer_menu` chưa nối: UI win trả lời bằng ký tự phím (qua `send_keys`, chỉ khi chủ nhân bấm), chưa map sang index item.
- `facade::VmFrame` / `Monitor::pump` chưa dùng: win vẫn nhận frame qua `monitor_attach` + `parse_frame`.
- `isolate()` trong `tests/core_host.rs` vẫn `set_var` cho HOME / CLAUDE_CONFIG_DIR (cần để cô lập nguồn monitor).
- Chưa chạy được cross-check `x86_64-pc-windows-msvc` trên máy này.
