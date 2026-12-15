# shell-disk: host Disk (Rust, nay trong host-core)

Đường vào: `apps/core/crates/host-core/src/disk/mod.rs` (`handles`, `dispatch` cho mọi kênh `ccm:disk-*` + `ccm:sys-sample`, `start` / `stop`, `EVENTS`), engine ở `apps/core/crates/core-disk` (xem `core-disk.md`). WP-01.9 dời từ `disk_*.rs` của vỏ; vỏ chỉ gọi `host_core::disk::dispatch(&core, ..)` ở `apps/shell/src/ccm.rs`.

## File chính (`apps/core/crates/host-core/src/disk/`)

| File | Vai trò |
|---|---|
| `disk/host.rs` | chạy `orrery-core disk` |
| `disk/map.rs` | scan, index, search, treemap / sunburst; `home_of`, `keep_of`, `app_dirs` qua `HostUi::user_dir` |
| `disk/clean.rs`, `clean_dev.rs`, `clean_sys.rs` | Clean up: rác dev, hệ thống, SDK / emulator, Docker; `AppDeps` giữ `Weak<HostCore>` |
| `disk/clean_text.rs` | chuỗi dialog; `ask_buttons`: 2 nút qua `ask_ok`, N nút qua `HostCore::confirm` |
| `disk/organize.rs`, `organize_rules.rs`, `organize_log.rs` | Organize Downloads + Undo |
| `disk/moves.rs`, `move_tree.rs` | dời thư mục sang ổ khác, để lại junction (`moves` vì `move` là từ khoá) |
| `disk/apps.rs`, `apps_reg.rs`, `apps_left.rs` | Apps: danh sách, gỡ, phần dư |
| `disk/ram.rs`, `sys_sample.rs` | RAM theo process, mẫu CPU / RAM |
| `disk/snap.rs`, `snap_report.rs` | snapshot so sánh, báo cáo Telegram |
| `disk/guard.rs` | chặn đường dẫn xoá (canonical, không gốc ổ / hệ thống) |
| `disk/agent.rs` | MCP `disk_search`, `disk_usage`, `disk_propose_delete` (`mcpDesk.disk` ở `hosts::call`) |
| `disk/pick.rs`, `disk/tests.rs` | chọn thư mục; test confirm OK / huỷ, MCP propose |

## Bất biến

- Mọi xoá qua `disk/guard.rs` + `HostCore::confirm`, Recycle Bin / Trash mặc định; core đã huỷ thì coi như huỷ, không xoá.
- State nằm ở `HostCore::disk` (`DiskSlots`, mỗi dịch vụ 1 `OnceLock`), không `static`.
- Rescan nền khi idle chạy ở mức `light`; test không chạm ổ thật (thư mục tạm dưới `~/Library/Caches` trên mac vì guard coi `/private/var` là hệ thống).

## Liên kết

- Web: `web-disk.md`. Plan: `.planning/PLAN-v101-disk-manager.md`. E2E: `v101-*.cjs`. Báo cáo: `.planning/native-ui/wp/WP-01.9-report.md`.
