# S0 pin GPUI (WP-05.0), REPORT

Máy: Windows 11 (20 luồng), 10/12/2026. Cặp pin: `gpui-kit =0.13.0` + `gpui-pre =0.3.16` (snapshot Zed `344bcda`, 06/12/2026). Chi tiết pin, mirror, phương án B: `apps/win/GPUI_PIN.md`.

## Kết luận

Đạt phần agent. App rỗng build xanh từ crates.io và từ mirror vendor khi tắt mạng, `cargo deny check licenses` xanh, mở cửa sổ có HWND. Cổng G0 chờ chủ nhân ghi "duyệt" câu `gpui` (X21) và 5 câu ở `GPUI_PIN.md` mục 8.

## Số đo

| Mục | Kết quả | Lệnh |
|---|---|---|
| Toolchain | Rust 1.99.0 hỏng (E0658 `trim_prefix` ở `gpui-pre-macros`); 1.100.1 và nightly 1.101 xanh; spike ghim `rust-toolchain.toml` 1.100.1 | `cargo build --locked -j 6` |
| Build nguội offline từ mirror | 315,6 s | xoá `target/`, `CARGO_NET_OFFLINE=true cargo build --locked -j 6` |
| Build lại không đổi | 2,4 s | `cargo build --locked -j 6` |
| exe debug | 57,95 MB | `target/debug/s0-pin.exe` |
| `target/` | 4 162 MB | |
| Mở cửa sổ | có HWND, tiêu đề "Orrery s0-pin", working set 66-72 MB | `Get-Process s0-pin` (MainWindowHandle, WS) |
| License | xanh; thêm `0BSD` (enum-iterator), `Apache-2.0 WITH LLVM-exception`, `MPL-2.0` (chỉ `option-ext`, proc-macro lúc biên dịch, không link vào exe) | `cargo deny check licenses` |
| Vendor | 808 crate, 1 191 MB, không có nguồn git; Cargo.lock 809 package | `cargo vendor vendor` |
| Graph Windows | 384 crate; `windows` 1 bản (0.62.2); trùng tốn nhất `jiff` 2 bản | `cargo tree -d --target x86_64-pc-windows-msvc` |

## Kiểm trong snapshot

- IME: `ImmSetCandidateWindow` có (`gpui-pre-windows` `events.rs:685`).
- a11y: `aria_label`, `accessibility_id`, `role` có (`div.rs:1356-1378`).
- Focus: `tab_index`, `tab_stop`, `focus_next`, `focus_prev` có.
- `register_url_scheme`: vẫn unimplemented trên Windows.
- Titlebar: `WindowOptions.titlebar = None` trên Windows là ẩn titlebar; titlebar hệ thống cần `Some(TitlebarOptions { appears_transparent: false, title: Some(..) })`.
- Feature `windows-manifest`: không tắt được vì `gpui-pre-platform` bật bắt buộc trên Windows; manifest GPUI đã có PerMonitorV2.

## Spec sai

- SPEC-05:82 và mục 1.2: không tắt được `windows-manifest`. Đề xuất: `build.rs` của `apps/win` chỉ nhúng icon + version resource, hoặc `[patch]` `gpui-pre-platform`.
- SPEC-05:106: titlebar hệ thống dùng `Some(TitlebarOptions { appears_transparent: false, .. })`, không phải mặc định.
- Thiếu yêu cầu toolchain: `apps/win` cần Rust >= 1.100.

## Tái tạo

1. `cargo vendor vendor` trong `spikes/native/s0-pin`.
2. Copy `.cargo/config.toml.mirror` thành `.cargo/config.toml`.
3. `CARGO_NET_OFFLINE=true cargo build --locked -j 6`.
4. `cargo deny check licenses`.

Phương án B (`zed@344bcda` qua `[patch]`) ghi ở `GPUI_PIN.md` mục 6, chưa chạy thử.

## Duyệt (chủ nhân)

- [ ] Câu `gpui` (X21), cặp pin trên:
