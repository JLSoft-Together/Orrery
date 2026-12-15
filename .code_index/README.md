# .code_index

Index kiến trúc gọn cho agent. Cách dùng: đọc `lookup.md` (việc -> `path::Symbol`; native UI: `lookup-native.md`), rồi 1-2 file module (mỗi file tối đa 8 KB). Không đọc `archive/` khi làm task (lịch sử, đường dẫn có thể đã chết).

- Module: `rust-core.md` + `core-*.md` (Rust `apps/core`), `shell*.md` (Tauri `apps/shell`), `web-*.md` (`apps/web`), `pwa.md`, `relay.md`, `protocol.md`, `office.md`, `tokens-export.md` (script xuất token theme sang JSON). App điện thoại: `apps/mobile/.code_index/mobile.md` + `mobile-inbox.md` (Hộp thư v119); bản Kotlin Compose đang viết: `android.md` + `android-features.md`. App macOS SwiftUI native (khung sớm): `mac.md`, kit OrreryUI: `mac-kit.md`, core Rust qua FFI: `mac-core.md`. App Windows GPUI (khung sớm): `win.md`, kit + syntax: `win-kit.md`, board / banner / rail P4 / workspace P5: `win-monitor.md`, core thật in-process (host-core, TermHub, HostUi): `win-host.md`.
- Terminal Rust (`apps/core/crates/term-core`): `term-core.md`, `term-core-features.md` (links, problems, search), `term-core-marks.md` (marks, bookmark, lịch sử).
- View-model Rust thuần (monitor state, client, diff, commit graph, golden harness): `core-vm.md` (`apps/core/crates/core-vm`), model dẫn xuất (groups, header, inbox, inbox_answer, status, usage, recap): `core-vm-derive.md`, rail + secret_mask + fold: `core-vm-rail.md`, workspace model (layout, preset, undo, stage, persist): `core-vm-workspace.md`.
- Tính năng: `features.md` (1 dòng mỗi tính năng). Thay đổi gần đây: `_meta.md`.
- Mẫu 1 file module: tiêu đề, "Đường vào", bảng "File chính", "Bất biến" (chỉ điều không được phá), "Liên kết" (plan, E2E, file index kế). Không kể lịch sử v-số (chỉ link plan), mỗi dòng có `path` hoặc `path::Symbol`.
- Sau mỗi task: sửa file module bị ảnh hưởng + thêm 1 dòng `_meta.md`; "tại sao" ghi ở đây hoặc `.planning/`, không ghi vào source. Chạy `node scripts/index-check.mjs` (0 đường chết, file module tối đa 8 KB).
