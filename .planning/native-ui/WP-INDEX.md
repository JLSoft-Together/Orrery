# WP-INDEX

Sinh tự động bởi `scripts/wp-index.mjs`, không sửa tay. Nguồn: `SPEC-*.md` (bảng WP và mục WP-04.x). Dữ liệu máy đọc: `wp.json`.

Phase của WP thuộc SPEC-08a / 08b lấy từ id (`WP-08.P<n>.<m>`); phase của các SPEC khác suy từ bảng `PHASE_OVERRIDES` trong script (theo PLAN mục 4, không có cột phase trong spec). Nền tảng lấy từ cột "Nửa" nếu có, còn lại theo bảng `PLATFORM_OVERRIDES`.

Tổng: **267** WP, **31** lỗi.

## P0 (13 WP, cổng G0)

| id | spec | tên | cỡ | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|
| WP-03.S1 | SPEC-03 | Spike Windows | M | win | - | G0 | - |
| WP-03.S2 | SPEC-03 | Spike mac | M | mac | - | G0 | - |
| WP-03.S3 | SPEC-03 | Spike IME | S | both | 03.S1, 03.S2 | G0 | - |
| WP-05.0 | SPEC-05 | Chốt pin + license + mirror | S | win | - | G0 | - |
| WP-05.1 | SPEC-05 | Spike S4 tray / toast | M | win | 05.0 | G0 | - |
| WP-05.2 | SPEC-05 | Spike S1 khung + S5 Windows | M | win | 05.0 | G0 | - |
| WP-06.S5 | SPEC-06 | Spike WKWebView mac | S | mac | - | G0 | - |
| WP-06.S6 | SPEC-06 | Spike UniFFI stream | M | mac | - | G0 | - |
| WP-06.S7 | SPEC-06 | Spike editor | L | mac | - | G0 | - |
| WP-07.0 | SPEC-07 | Spike S5 | M | both | - | G0 | - |
| WP-09.0 | SPEC-09 | Mốc E2E 4.1 (P0) | S | tool | - | G0 | tests |
| WP-09.8 | SPEC-09 | Perf: sampler + soak + soak-print + report (sampler + soak rút gọn làm ở P0, X8) | L | tool | 09.3, 03.13 | G0 | tests |
| WP-09.9 | SPEC-09 | Baseline Tauri + adapter CDP (dời vào P0) | M | tool | 09.8 | G0 | tests |

## P1 (25 WP, cổng G1)

| id | spec | tên | cỡ | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|
| WP-01.0 | SPEC-01 | Khung crate + quy tắc tầng | S | rust | - | G1 | - |
| WP-01.1 | SPEC-01 | Dời module (a) lá | M | rust | 01.0 | G1 | - |
| WP-01.2 | SPEC-01 | HostCore + TauriUi | M | rust | 01.1 | G1 | - |
| WP-01.3 | SPEC-01 | Đường event + Desk wiring | S | rust | 01.2 | G1 | - |
| WP-01.4 | SPEC-01 | WorkspaceHost + MCP | M | rust | 01.3 | G1 | - |
| WP-01.5 | SPEC-01 | PTY + serve + episodes | M | rust | 01.4 | G1 | - |
| WP-01.6 | SPEC-01 | Host methods của Desk | L | rust | 01.5 | G1 | - |
| WP-01.7 | SPEC-01 | Remote | L | rust | 01.6 | G1 | - |
| WP-01.8 | SPEC-01 | Files, chat, preview, bug report | M | rust | 01.6 | G1 | - |
| WP-01.9 | SPEC-01 | Disk | L | rust | 01.6 | G1 | - |
| WP-01.10 | SPEC-01 | Lifecycle, power, toast, menu toast, tray waiting, links | M | rust | 01.4, 01.6 | G1 | - |
| WP-01.11 | SPEC-01 | host_core::ipc::dispatch, ccm.rs mỏng | M | rust | 01.7, 01.8, 01.9, 01.10 | G1 | - |
| WP-01.12 | SPEC-01 | Tap monitor có quyền đủ | S | rust | 01.5 | G1 | - |
| WP-01.13 | SPEC-01 | Headless G1 | M | rust | 01.11, 01.12 | G1 | - |
| WP-01.17 | SPEC-01 | Chế độ giữ session PTY (X1, Y2) | M | rust | 01.5 | G1 | - |
| WP-01.V | SPEC-01 | Sửa vault không tạo master key khi đọc Keychain lỗi (X12, R1B-01). Trạng thái: XONG phần code, commit 41545980 | S | rust | - | G1 | - |
| WP-02.1 | SPEC-02 | Khung ui-api | M | rust | - | G1 | - |
| WP-02.2 | SPEC-02 | ts-rs + parity | S | rust | 02.1 | G1 | - |
| WP-02.3 | SPEC-02 | Type hoá domain P3 | M | rust | 02.1 | G1 | - |
| WP-02.4 | SPEC-02 | Type hoá domain P4 | S | rust | 02.1 | G1 | - |
| WP-02.5 | SPEC-02 | core-prefs + Tauri | L | rust | - | G1 | - |
| WP-02.6 | SPEC-02 | Golden export (spy + viết tay) | M | rust | - | G1 | - |
| WP-10.1 | SPEC-10 | core-instance: khoá + ctl + tương thích | M | rust | 01.10, 01.17 | G1 | - |
| WP-10.2 | SPEC-10 | Phát hành 4.2.0 prefs | S | tool | 02.5, 01.V, 10.1, 10.3 | G1 | - |
| WP-10.3 | SPEC-10 | Updater 4.2 hiểu prerelease, minOs, tên asset 5.x, feed nới | M | rust | - | G1 | - |

## P2 (25 WP, cổng G2)

| id | spec | tên | cỡ | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|
| WP-02.0f | SPEC-02 | Khung ffi-swift + host-core::facade tối thiểu (P2, sớm; Y6, R2A-08) | M | rust | 01.2, 01.14a, 02.5 | G2 | - |
| WP-02.7 | SPEC-02 | core-vm client + entities; pump host-core::monitor | L | rust | 02.6, 01.12 | G2 | - |
| WP-02.8 | SPEC-02 | Model dẫn xuất Monitor | M | rust | 02.7 | G2 | - |
| WP-02.9 | SPEC-02 | Rail | L | rust | 02.7 | G2 | - |
| WP-02.10 | SPEC-02 | Usage, pricing, recap, timeline | M | rust | 02.6 | G2 | - |
| WP-02.11 | SPEC-02 | Workspace model | L | rust | 02.6, 02.5 | G2 | - |
| WP-02.12 | SPEC-02 | Search | M | rust | 02.6 | G2 | - |
| WP-02.13 | SPEC-02 | Diff + graph | M | rust | 02.6 | G2 | - |
| WP-02.14 | SPEC-02 | i18n runtime | M | rust | - | G2 | - |
| WP-02.15 | SPEC-02 | Theme runtime + secret_mask + fold | M | rust | - | G2 | - |
| WP-02.16 | SPEC-02 | Frame qua UniFFI (mở rộng slice thật) | M | rust | 02.0f, 02.7, 02.8 | G2 | - |
| WP-03.1 | SPEC-03 | term-proto | S | rust | - | G2 | - |
| WP-03.2 | SPEC-03 | Client PTY WS | M | rust | 03.1, 01.17 | G2 | - |
| WP-03.3 | SPEC-03 | Model headless | M | rust | 03.1 | G2 | - |
| WP-03.4 | SPEC-03 | Click-menu | M | rust | 03.3 | G2 | - |
| WP-03.5 | SPEC-03 | Marks + bookmarks + lịch sử | M | rust | 03.3, 02.15 | G2 | - |
| WP-03.6 | SPEC-03 | Link + copy | M | rust | 03.3 | G2 | - |
| WP-03.7 | SPEC-03 | Problems + search | M | rust | 03.3 | G2 | - |
| WP-03.8 | SPEC-03 | Fixture + term-record | M | rust | 03.2 | G2 | - |
| WP-03.9 | SPEC-03 | FFI mac | M | mac | 03.2, 03.S2 | G2 | - |
| WP-03.11 | SPEC-03 | Palette terminal | S | rust | - | G2 | - |
| WP-04.1 | SPEC-04 | Xuất token | M | both | - | G2 | - |
| WP-04.2 | SPEC-04 | ui-base::theme | L | rust | 04.1 | G2 | - |
| WP-04.6 | SPEC-04 | i18n lõi | L | rust | - | G2 | - |
| WP-09.2 | SPEC-09 | Golden: export + lock + bless | M | tool | - | G2 | tests |

## P3 (61 WP, cổng G3)

| id | spec | tên | cỡ | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|
| WP-01.14a | SPEC-01 | Khung RoutedWorkspace cho app native (P3) | S | rust | 01.13 | G3 | - |
| WP-04.3 | SPEC-04 | Sinh Rust, Swift + adapter | M | both | 04.1, 04.2 | G3 | - |
| WP-04.4 | SPEC-04 | Font | M | both | - | G3 | - |
| WP-04.5 | SPEC-04 | Motion + sao + Spinner | S | both | 04.3 | G3 | - |
| WP-04.7 | SPEC-04 | i18n Swift + host strings | S | mac | 04.6 | G3 | - |
| WP-04.8 | SPEC-04 | Kit Windows, nhóm 1 (nguyên tử + overlay) | L | win | 04.3, 04.6 | G3 | - |
| WP-04.9 | SPEC-04 | Kit Windows, nhóm 2 (danh sách, cây, command, đồ thị) | L | win | 04.8 | G3 | steps |
| WP-04.10 | SPEC-04 | Kit macOS | L | mac | 04.3, 04.6, 04.7 | G3 | steps |
| WP-04.11 | SPEC-04 | Registry phím + focus | M | both | 04.2 | G3 | - |
| WP-04.12 | SPEC-04 | A11y cơ bản + QA bàn phím | M | both | 04.8, 04.9, 04.10, 04.11 | G3 | - |
| WP-05.3 | SPEC-05 | Khung crate + boot | M | win | 05.0, 10.1 | G3 | - |
| WP-05.4 | SPEC-05 | Cửa sổ | M | win | 05.3 | G3 | - |
| WP-05.5 | SPEC-05 | WinUi + WinEffects | M | win | 05.3, 01.2, 01.3, 01.4 | G3 | - |
| WP-05.6 | SPEC-05 | Tray | M | win | 05.1, 05.5 | G3 | - |
| WP-05.7 | SPEC-05 | Toast, AUMID, badge, flash | M | win | 05.1, 05.5, 01.10 | G3 | - |
| WP-05.8 | SPEC-05 | Deep link, autostart, power, drop | M | win | 05.3, 05.5 | G3 | - |
| WP-05.9 | SPEC-05 | Root, router, WebSlot, cửa sổ Settings | L | win | 05.4 | G3 | - |
| WP-05.10 | SPEC-05 | VmModel + nhận frame | M | win | 05.3, 02.7 | G3 | - |
| WP-05.11 | SPEC-05 | Keymap, focus, a11y nền | M | win | 05.9 | G3 | - |
| WP-06.0 | SPEC-06 | Toolchain | M | mac | 02.0f | G3 | - |
| WP-06.1 | SPEC-06 | AppKit lifecycle + cửa sổ | M | mac | 06.0, 01.2 | G3 | - |
| WP-06.2 | SPEC-06 | Bridge lõi | M | mac | 06.0 | G3 | - |
| WP-06.3 | SPEC-06 | Frame + store | M | mac | 06.2, 02.0f, 02.7 | G3 | - |
| WP-06.4 | SPEC-06 | ApiGateway | S | mac | 06.2 | G3 | - |
| WP-06.5 | SPEC-06 | Single instance + link | M | mac | 06.1, 10.1 | G3 | - |
| WP-06.6 | SPEC-06 | Shutdown + crash | M | mac | 06.2 | G3 | - |
| WP-06.7 | SPEC-06 | Menu bar | M | mac | 06.1 | G3 | - |
| WP-06.8 | SPEC-06 | Status item + Dock | M | mac | 06.2 | G3 | - |
| WP-06.9 | SPEC-06 | Notification + login item | M | mac | 06.2, 06.5 | G3 | - |
| WP-06.10 | SPEC-06 | Drop, clipboard, move, power | S | mac | 06.2 | G3 | - |
| WP-06.11 | SPEC-06 | Theme, font, i18n, zoom | M | mac | - | G3 | - |
| WP-06.12 | SPEC-06 | Kit + list AppKit | L | mac | 06.11 | G3 | - |
| WP-06.13 | SPEC-06 | Focus, phím, a11y | M | mac | 06.12 | G3 | - |
| WP-06.14 | SPEC-06 | Router strangler + webview embed | M | mac | 06.1 | G3 | - |
| WP-07.1 | SPEC-07 | Logic thuần dùng chung | S | rust | 01.11 | G3 | - |
| WP-07.2 | SPEC-07 | WebHost Windows | L | win | 07.0, 07.1 | G3 | - |
| WP-07.3 | SPEC-07 | WebHost macOS | L | mac | 07.0, 07.1 | G3 | - |
| WP-07.4 | SPEC-07 | Shim native + bridge | M | both | 07.2, 07.3, 01.11, 02.5 | G3 | - |
| WP-07.5 | SPEC-07 | Embed mode + router nội bộ + cờ dịch vụ | M | web | 07.4 | G3 | - |
| WP-07.6 | SPEC-07 | Đồng bộ theme / locale / prefs | M | web | 07.5, 02.5 | G3 | - |
| WP-07.7 | SPEC-07 | Router strangler | M | both | 07.2, 07.3, 07.5 | G3 | - |
| WP-07.8 | SPEC-07 | Overlay (a)(b)(c) | M | both | 07.2, 07.3 | G3 | - |
| WP-07.9 | SPEC-07 | Focus + phím tắt | M | both | 07.2, 07.3 | G3 | - |
| WP-07.11 | SPEC-07 | Entry widget | M | web | 07.4, 07.5 | G3 | - |
| WP-07.12 | SPEC-07 | Đo RAM + Diagnostics | S | both | 07.2, 07.3 | G3 | - |
| WP-09.1 | SPEC-09 | Khung e2e-proto + crate e2e-host (server WS dùng chung) + schema | S | rust | 01.0 | G3 | tests |
| WP-09.3 | SPEC-09 | Runner Node + sandbox + client | M | tool | 09.1 | G3 | tests |
| WP-09.4 | SPEC-09 | Bridge adapter GPUI (Win) | L | win | 09.1, 09.3 | G3 | tests |
| WP-09.5 | SPEC-09 | Bridge adapter SwiftUI (mac) | L | mac | 09.1, 09.3 | G3 | tests |
| WP-09.7 | SPEC-09 | Snapshot: mac + Win + ui-compare | M | both | 09.4, 09.5 | G3 | tests |
| WP-09.11 | SPEC-09 | Bảng chuyển E2E + bộ smoke G3 | L | tool | 09.3, 09.4, 09.5, 01.7 | G3 | tests |
| WP-09.13 | SPEC-09 | qa-fast native + map | M | tool | 09.2, 09.3 | G3 | tests |
| WP-09.14 | SPEC-09 | Lint + kiểm bảo mật | S | tool | 09.4, 09.5 | G3 | tests |
| WP-09.16 | SPEC-09 | Ma trận instance, prefs, dữ liệu chéo kênh D5 / D8 / D12 | M | tool | - | G3 | tests |
| WP-10.4 | SPEC-10 | Danh tính kênh + đường dẫn ngoài | M | rust | 10.1 | G3 | - |
| WP-10.5 | SPEC-10 | Windows packaging (chủ WP; SPEC-05 mục 8 là phần Windows khớp theo) | L | win | 10.4, 05.7, 05.8 | G3 | - |
| WP-10.6 | SPEC-10 | Windows updater | M | win | 10.3, 10.5 | G3 | - |
| WP-10.7 | SPEC-10 | macOS packaging (chủ WP; SPEC-06 mục 9 là phần mac khớp theo) | L | mac | 10.4, 06.0 | G3 | - |
| WP-10.8 | SPEC-10 | macOS Sparkle | M | mac | 10.7 | G3 | - |
| WP-10.9 | SPEC-10 | Preview lần đầu không có prefs.json | M | both | 02.5, 10.4 | G3 | - |
| WP-10.10 | SPEC-10 | CI + feed + kiểm asset | M | tool | 10.5, 10.7 | G3 | - |

## P4.0 (5 WP, cổng G4)

| id | spec | tên | cỡ | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|
| WP-01.14 | SPEC-01 | WorkspaceService + route P4.0 + bảng action | M | rust | 01.14a, 02.11 | G4 | - |
| WP-01.15a | SPEC-01 | Dịch vụ nền nhóm A: chuỗi notify + push (P4.0) | L | rust | 01.14, 02.8, 02.18 | G4 | - |
| WP-01.15b | SPEC-01 | Dịch vụ nền nhóm A: còn lại (P4.0) | M | rust | 01.14, 02.18 | G4 | - |
| WP-01.16 | SPEC-01 | Dịch vụ nền nhóm B, cần pane (code P4.0, bật P5) | L | rust | 01.14, 02.11, 02.18 | G4 | - |
| WP-02.18 | SPEC-02 | Model P4.0 | M | rust | 02.6, 02.8, 02.11 | G4 | - |

## P4 (17 WP, cổng G4)

| id | spec | tên | cỡ | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|
| WP-02.19 | SPEC-02 | Model P4 Monitor còn lại | M | rust | 02.8, 02.9 | G4 | - |
| WP-08.P4.1 | SPEC-08a | = WP-02.19 (SPEC-02): board, compact, command panel, sort. Chủ của model là SPEC-02 (Y11, R2A-11); ở đây chỉ c | ? | rust | 02.19 | G4 | - |
| WP-08.P4.2 | SPEC-08a | Rust chung: rail live, chọn, kéo, peek, snooze, mode | M | rust | - | G4 | - |
| WP-08.P4.3 | SPEC-08a | = WP-02.18 + WP-02.19 (SPEC-02): menu_queue, notify, toasts, share_mode, derive::inbox mở rộng. Chủ của model  | ? | rust | 02.18, 02.19 | G4 | - |
| WP-08.P4.4 | SPEC-08a | = WP-02.18 (away, resources) + WP-02.19 (quota, phone_chip) (SPEC-02). Phần derive::header, cli_version, sys_s | ? | rust | 02.18, 02.19 | G4 | - |
| WP-08.P4.5 | SPEC-08a | Win: board + thẻ + done + menu thẻ | M | win | 08.P4.1 | G4 | - |
| WP-08.P4.6 | SPEC-08a | Win: compact, command panel, session detail, banner | ? | ? | - | G4 | tests, done |
| WP-08.P4.7 | SPEC-08a | Win: rail danh sách, hàng, menu, chọn, kéo | L | win | 08.P4.2 | G4 | - |
| WP-08.P4.8 | SPEC-08a | Win: rail phụ + chrome + footer + status | M | win | 08.P4.2, 08.P4.3, 08.P4.4 | G4 | - |
| WP-08.P4.9 | SPEC-08a | Win: Inbox + toast + notification host | M | win | 08.P4.3 | G4 | - |
| WP-08.P4.10 | SPEC-08a | mac: board + thẻ + done + menu thẻ | M | mac | 08.P4.1 | G4 | - |
| WP-08.P4.11 | SPEC-08a | mac: compact, command panel, session detail, banner | M | mac | 08.P4.1, 08.P4.4 | G4 | - |
| WP-08.P4.12 | SPEC-08a | mac: rail danh sách, hàng, menu, chọn, kéo | L | mac | 08.P4.2 | G4 | - |
| WP-08.P4.13 | SPEC-08a | mac: rail phụ + chrome + footer + status | M | mac | 08.P4.2, 08.P4.3, 08.P4.4 | G4 | - |
| WP-08.P4.14 | SPEC-08a | mac: Inbox + toast + notification host | M | mac | 08.P4.3 | G4 | - |
| WP-08.P4.15 | SPEC-08a | E2E + snapshot baseline + QA + RAM + tắt route (cổng G4) | M | both | 08.P4.1, 08.P4.2, 08.P4.3, 08.P4.4, 08.P4.5, 08.P4.6, 08.P4.7, 08.P4.8, 08.P4.9, 08.P4.10, 08.P4.11, 08.P4.12, 08.P4.13, 08.P4.14 | G4 | - |
| WP-09.12 | SPEC-09 | Checklist QA + quy trình dogfood | S | tool | - | G4 | tests |

## P5 (30 WP, cổng G5)

| id | spec | tên | cỡ | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|
| WP-02.20 | SPEC-02 | Model P5 Workspace mở rộng | L | rust | 02.11 | G5 | - |
| WP-03.10M-a | SPEC-03 | Vẽ SwiftTerm | L | mac | 03.9, 03.11 | G5 | - |
| WP-03.10M-b | SPEC-03 | Input + overlay mac | L | mac | 03.10M-a, 03.4, 03.5, 03.6, 03.7 | G5 | - |
| WP-03.10W-a | SPEC-03 | Vẽ GPUI | L | win | 03.3, 03.11 | G5 | - |
| WP-03.10W-b | SPEC-03 | Input GPUI | L | win | 03.10W-a, 03.S3 | G5 | - |
| WP-03.12 | SPEC-03 | Parity harness | M | both | 03.8, 03.10W-a, 03.10M-a | G5 | - |
| WP-03.13 | SPEC-03 | Hiệu năng + nhiều pane | M | both | - | G5 | - |
| WP-07.10 | SPEC-07 | Browser pane native | L | both | 07.8, 07.9 | G5 | - |
| WP-08.P5.1 | SPEC-08a | Rust: cây layout, stage, preset, undo, hint, snap, drop compass, explorer pin | M | rust | - | G5 | - |
| WP-08.P5.2 | SPEC-08a | Rust: action workspace (pane, tab, group, open*, split, move, swap, detach) | L | rust | 08.P5.1 | G5 | - |
| WP-08.P5.3 | SPEC-08a | Rust: close, closed stack, reopen, restore, saved layouts | M | rust | 08.P5.2 | G5 | - |
| WP-08.P5.4 | SPEC-08a | Rust: keys, focus, overview, project switcher, launch templates, tab menu, head actions | M | rust | - | G5 | - |
| WP-08.P5.5 | SPEC-08a | Rust: ui-api workspace + WorkspaceService (X4) + 12 tool MCP | L | rust | 08.P5.2, 08.P5.3 | G5 | - |
| WP-08.P5.6 | SPEC-08a | Rust: pane lifecycle trên term-core + menu_queue + marks / bookmarks / cmdhist model | M | rust | 03.2, 03.4, 03.5, 08.P5.2 | G5 | - |
| WP-08.P5.7 | SPEC-08a | Win: canvas, stage, divider, group frame, empty state | M | win | 08.P5.1, 08.P5.2, 08.P5.4 | G5 | - |
| WP-08.P5.8 | SPEC-08a | Win: drag / drop, compass, ghost, file drop, split hint, layout menu, undo toast | M | win | 08.P5.7 | G5 | - |
| WP-08.P5.9 | SPEC-08a | Win: tab strip, pane header, PaneControls, SplitMenu, menu "Thao tác khác" | M | win | 08.P5.4, 08.P5.7 | G5 | - |
| WP-08.P5.10 | SPEC-08a | Win: launch picker, project switcher, layouts dialog, restore picker, close confirm, agent choice | M | win | 08.P5.3, 08.P5.4, 08.P5.5 | G5 | - |
| WP-08.P5.11 | SPEC-08a | Win: lớp phủ pane term, thanh nút menu, find, marks UI, quick shell, nhận file | L | win | 08.P5.6, 03.10W-a, 03.10W-b | G5 | - |
| WP-08.P5.12 | SPEC-08a | mac: canvas, stage, divider, group frame, drag / drop, compass, layout menu | L | mac | 08.P5.1, 08.P5.2, 08.P5.4 | G5 | - |
| WP-08.P5.13 | SPEC-08a | mac: tab strip, header, menu, launch, project switcher, dialogs | L | mac | 08.P5.4, 08.P5.5, 08.P5.12 | G5 | - |
| WP-08.P5.14 | SPEC-08a | mac: lớp phủ pane term, thanh nút menu, find, marks UI, quick shell, nhận file | L | mac | 08.P5.6, 03.10M-a, 03.10M-b | G5 | - |
| WP-08.P5.15 | SPEC-08a | Browser pane: guest WebHost + toolbar native, handoff, picker | L | both | 08.P5.10 | G5 | - |
| WP-08.P5.16 | SPEC-08a | Drawer Explorer (vỏ) + vỏ pane viewer vùng pane web (route panes) | M | both | 08.P5.7, 08.P5.12 | G5 | - |
| WP-08.P5.17 | SPEC-08a | E2E, snapshot, QA tay nhóm Workspace + terminal | M | both | 08.P5.7, 08.P5.8, 08.P5.9, 08.P5.10, 08.P5.11, 08.P5.12, 08.P5.13, 08.P5.14, 08.P5.15, 08.P5.16 | G5 | - |
| WP-08.P5.18 | SPEC-08a | Hiệu năng và soak 6 pane, cổng G5 | M | both | 08.P5.17, 03.13 | G5 | - |
| WP-09.6 | SPEC-09 | Terminal: terminal.* + parity | M | both | 09.4, 09.5, 03.3, 03.8, 03.12 | G5 | tests |
| WP-09.10 | SPEC-09 | Latency + throughput + startup | M | both | 09.4, 09.5, 03.10W-a, 03.10M-a | G5 | tests |
| WP-10.11 | SPEC-10 | G5 handoff | M | both | 10.5, 10.8 | G5 | - |
| WP-10.14 | SPEC-10 | Công cụ rollback | M | tool | 10.10 | G5 | - |

## P6 (16 WP, cổng G6)

| id | spec | tên | cỡ | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|
| WP-02.17a | SPEC-02 | Type hoá JIT theo phase | L | rust | 02.1 | G6 | - |
| WP-02.21 | SPEC-02 | Model P6 Files | L | rust | 02.12, 04.13 | G6 | - |
| WP-04.13 | SPEC-04 | Code editor, minimap, code view ảo chỉ đọc | L | both | 04.8, 04.10, 02.21 | G6 | - |
| WP-08.P6.1 | SPEC-08a | Type hoá ui-api::files + ui-api::tools | M | rust | 02.17a | G6 | - |
| WP-08.P6.2 | SPEC-08a | core-vm::explorer + core-vm::file_icons + script sinh icon | M | rust | 08.P6.1 | G6 | - |
| WP-08.P6.3 | SPEC-08a | core-vm search_view, todo_view, checks, nav, quick open | M | rust | 08.P6.1 | G6 | - |
| WP-08.P6.4 | SPEC-08a | core-vm::editor + core-syntax | M | rust | 08.P6.1 | G6 | - |
| WP-08.P6.5 | SPEC-08a | core-vm markdown, json_tree, http_file, file_links, hover | M | rust | 08.P6.1 | G6 | - |
| WP-08.P6.6 | SPEC-08a | Win: Explorer (tree, tab, menu, dialog, drag) | L | win | 08.P6.2, 08.P6.3, 04.8 | G6 | - |
| WP-08.P6.7 | SPEC-08a | Win: quick open, nav, outline picker, search / todo / checks / changes view | M | win | 08.P6.3, 08.P6.6 | G6 | - |
| WP-08.P6.8 | SPEC-08a | Win: FilePane viewer, toolbar, banner, find, trạng thái, side panel | L | win | 08.P6.4, 08.P6.5, 08.P6.7 | G6 | - |
| WP-08.P6.9 | SPEC-08a | Win: editor engine (gpui-component code editor) + minimap | L | win | 08.P6.4, 08.P6.8 | G6 | - |
| WP-08.P6.10 | SPEC-08a | mac: Explorer + pickers + 5 view | L | mac | 08.P6.2, 08.P6.3, 04.8 | G6 | - |
| WP-08.P6.11 | SPEC-08a | mac: FilePane viewer, toolbar, banner, side panel | L | mac | 08.P6.4, 08.P6.5, 08.P6.10 | G6 | - |
| WP-08.P6.12 | SPEC-08a | mac: editor engine, CÓ ĐIỀU KIỆN theo S7 (C8) | L | mac | 08.P6.4, 08.P6.11 | G6 | - |
| WP-08.P6.13 | SPEC-08a | Nghiệm thu G6 | M | both | - | G6 | - |

## P7 (18 WP, cổng G7)

| id | spec | tên | cỡ | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|
| WP-02.17b | SPEC-02 | Type hoá JIT theo phase | L | rust | 02.1 | G7 | - |
| WP-02.22 | SPEC-02 | Model P7 Git | L | rust | 02.13 | G7 | - |
| WP-08.P7.1 | SPEC-08a | Rust chung A: git_view (diff opts, group / tree changes, stage state, imports, blame, image sides, stash name, | M | rust | 02.6, 02.13, 02.17b | G7 | - |
| WP-08.P7.2 | SPEC-08a | Rust chung B: git_refs, merge, pr | M | rust | 02.6, 02.17b | G7 | - |
| WP-08.P7.3 | SPEC-08a | Rust chung C: worktree, diff_comments, fixture git-repo, 10 diff thật | M | rust | 02.13, 02.17b | G7 | - |
| WP-08.P7.4 | SPEC-08a | Widget DiffView inline (Win) | M | win | 08.P7.1 | G7 | - |
| WP-08.P7.5 | SPEC-08a | Widget DiffView inline (mac) | M | mac | 08.P7.1 | G7 | - |
| WP-08.P7.6 | SPEC-08a | SplitDiff + HunkPopup + ChangeRuler (Win) | M | win | 08.P7.4 | G7 | - |
| WP-08.P7.7 | SPEC-08a | SplitDiff + HunkPopup + ChangeRuler (mac) | M | mac | 08.P7.5 | G7 | - |
| WP-08.P7.8 | SPEC-08a | ChangesPane + CommitBox + Discard + Stash dialog + Review with Codex (Win) | L | win | 08.P7.1, 08.P7.4, 08.P7.6 | G7 | - |
| WP-08.P7.9 | SPEC-08a | ChangesPane + CommitBox + Discard + Stash dialog + Review with Codex (mac) | L | mac | 08.P7.1, 08.P7.5, 08.P7.7 | G7 | - |
| WP-08.P7.10 | SPEC-08a | ConflictView + ImageCompare + TextCompare + LocalHistory (cả hai nửa) | M | both | 08.P7.1, 08.P7.2, 08.P7.4, 08.P7.5 | G7 | - |
| WP-08.P7.11 | SPEC-08a | Log: bảng, graph cell, filter bar, chi tiết, file tree, diff panel (Win) | L | win | 08.P7.2, 08.P7.4 | G7 | - |
| WP-08.P7.12 | SPEC-08a | Log (mac) | L | mac | 08.P7.2, 08.P7.5 | G7 | - |
| WP-08.P7.13 | SPEC-08a | Refs tree + toolbar + Push + New branch + StashMenu + account picker | M | both | 08.P7.2, 08.P7.11, 08.P7.12 | G7 | - |
| WP-08.P7.14 | SPEC-08a | PR panel + Create + Merge + CI chip + toast CI + Issue open | M | both | 08.P7.2, 08.P7.13 | G7 | - |
| WP-08.P7.15 | SPEC-08a | Worktree: menu, tạo / xoá, merge, cleanup, compare, config, checklist, sweep | L | both | 08.P7.3, 08.P7.4 | G7 | - |
| WP-08.P7.16 | SPEC-08a | Checkpoints + Turn changes + Diff comments + đóng G7 | M | both | 08.P7.4, 08.P7.5, 08.P7.6, 08.P7.7, 08.P7.8, 08.P7.9, 08.P7.10, 08.P7.11, 08.P7.12, 08.P7.13, 08.P7.14, 08.P7.15 | G7 | - |

## P8 (12 WP, cổng G8)

| id | spec | tên | cỡ | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|
| WP-08.P8.1 | SPEC-08b | Prefs + logic agent_tools trong core-vm | L | rust | - | G8 | - |
| WP-08.P8.2 | SPEC-08b | core-vm palette, prompts, chat, secret, deepseek gate | M | rust | - | G8 | - |
| WP-08.P8.3 | SPEC-08b | Type hoá kênh P8 trong ui-api | M | rust | 02.17a | G8 | - |
| WP-08.P8.4 | SPEC-08b | Palette | L | both | 08.P8.2 | G8 | - |
| WP-08.P8.5 | SPEC-08b | Prompts: settings, editor, picker, ; | M | both | 08.P8.2, 08.P8.3, 08.P8.4 | G8 | - |
| WP-08.P8.6 | SPEC-08b | Turn review, turn card, commit footer | L | both | 08.P8.1 | G8 | - |
| WP-08.P8.7 | SPEC-08b | Queue, attachments, notes | M | both | 08.P8.1, 08.P8.5 | G8 | - |
| WP-08.P8.8 | SPEC-08b | Context meter + sources, perm advisor, plan board | M | both | 08.P8.1, 08.P8.3 | G8 | - |
| WP-08.P8.9 | SPEC-08b | Handoff, compact, session tools, filter, clash, overlap, limit resume | L | both | 08.P8.1 | G8 | - |
| WP-08.P8.10 | SPEC-08b | Chat view, dialog, markdown, export | L | both | 08.P8.2, 08.P8.3 | G8 | - |
| WP-08.P8.11 | SPEC-08b | SecretGuard, DeepSeek page (AgentChoice đã chuyển P5, WP-08.P5.10 / P5.13 của SPEC-08a) | M | both | 08.P8.2, 08.P8.3 | G8 | - |
| WP-08.P8.12 | SPEC-08b | Nghiệm thu G8 | M | both | - | G8 | - |

## P9 (12 WP, cổng G9)

| id | spec | tên | cỡ | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|
| WP-02.17c | SPEC-02 | Type hoá JIT theo phase | L | rust | 02.1 | G9 | - |
| WP-08.P9.1 | SPEC-08b | core-vm::run + core-vm::devices + golden | L | rust | - | G9 | - |
| WP-08.P9.2 | SPEC-08b | Type hoá kênh run, devices, preview trong ui-api | L | rust | 02.17c | G9 | - |
| WP-08.P9.3 | SPEC-08b | Run pane, bar, log, crash, badge | L | both | 08.P9.1, 08.P9.2 | G9 | - |
| WP-08.P9.4 | SPEC-08b | Run history, configs, toolchain, SDK, XML preview settings | M | both | 08.P9.3 | G9 | - |
| WP-08.P9.5 | SPEC-08b | Dialog kiểm: env, i18n, strings, release, libs, scripts | L | both | 08.P9.1, 08.P9.2 | G9 | - |
| WP-08.P9.6 | SPEC-08b | Run shots, APK offer, build clean nối | M | both | 08.P9.3, 08.P9.9 | G9 | - |
| WP-08.P9.7a | SPEC-08b | Preview: giữ webview (phương án A) | S | both | - | G9 | - |
| WP-08.P9.7b | SPEC-08b | Preview: port native (phương án B) | L | both | 08.P9.1 | G9 | - |
| WP-08.P9.8 | SPEC-08b | Devices view, row, connect, QR, emulators, menu | L | both | 08.P9.1, 08.P9.2 | G9 | - |
| WP-08.P9.9 | SPEC-08b | Devices dialogs: files, app data, perf, UI test, capture, APK size | L | both | 08.P9.8 | G9 | - |
| WP-08.P9.10 | SPEC-08b | Nghiệm thu G9 | M | both | - | G9 | - |

## P10 (15 WP, cổng G10)

| id | spec | tên | cỡ | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|
| WP-02.17d | SPEC-02 | Type hoá JIT theo phase | L | rust | 02.1 | G10 | - |
| WP-08.P10.1 | SPEC-08b | core-vm settings, shortcuts, theme custom / random, accounts, remote, telegram, update, extensions + golden | L | rust | - | G10 | - |
| WP-08.P10.2 | SPEC-08b | Type hoá 85 kênh trong ui-api | L | rust | 02.17d | G10 | - |
| WP-08.P10.3 | SPEC-08b | Khung Settings, registry, tìm kiếm, flash, khoá trang, Preview forceWeb | M | both | 08.P10.1 | G10 | - |
| WP-08.P10.4 | SPEC-08b | Pages general, workspace, notify, reminders, about | L | both | 08.P10.3 | G10 | - |
| WP-08.P10.5 | SPEC-08b | Appearance + theme: 8 palette, 22 theme, custom builder, random palette, font | L | both | 08.P10.1 | G10 | - |
| WP-08.P10.6 | SPEC-08b | Integrations, data (backup, agent data, capture), access, bug report, keep awake | L | both | 08.P10.2, 08.P10.3 | G10 | - |
| WP-08.P10.7 | SPEC-08b | Setup checklist, Quick setup, Onboarding tour | M | both | 08.P10.3 | G10 | - |
| WP-08.P10.8 | SPEC-08b | Telegram | L | both | 08.P10.1, 08.P10.2 | G10 | - |
| WP-08.P10.9 | SPEC-08b | Remote: settings, wizard, QR, USB | L | both | 08.P10.1, 08.P10.2 | G10 | - |
| WP-08.P10.10 | SPEC-08b | Remote: relay, push, guard, access log, phone chip, install card, phone settings | L | both | 08.P10.9 | G10 | - |
| WP-08.P10.11 | SPEC-08b | Accounts + footer chip | M | both | 08.P10.1, 08.P10.2 | G10 | - |
| WP-08.P10.12 | SPEC-08b | Extensions + hooks | L | both | 08.P10.1, 08.P10.2 | G10 | - |
| WP-08.P10.13 | SPEC-08b | Update, What's new, Tips, Shortcuts dialog + rebind, menu bar mac | M | both | 08.P10.1 | G10 | - |
| WP-08.P10.14 | SPEC-08b | Nghiệm thu G10 | M | both | - | G10 | - |

## P11 (13 WP, cổng G11)

| id | spec | tên | cỡ | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|
| WP-02.17e | SPEC-02 | Type hoá JIT theo phase | L | rust | 02.1 | G11 | - |
| WP-08.P11.1 | SPEC-08b | core-vm disk, history, quota, resources + golden | L | rust | - | G11 | - |
| WP-08.P11.2 | SPEC-08b | Type hoá 66 kênh disk + agent data | L | rust | 02.17e | G11 | - |
| WP-08.P11.3 | SPEC-08b | Disk lõi: tree, scan bar, search, results, actions, history, badge | L | both | 08.P11.1, 08.P11.2 | G11 | - |
| WP-08.P11.4 | SPEC-08b | Disk clean + build clean + one-tap | L | both | 08.P11.3 | G11 | - |
| WP-08.P11.5 | SPEC-08b | Disk organize + dupes + move | L | both | 08.P11.3 | G11 | - |
| WP-08.P11.6 | SPEC-08b | Disk apps + leftovers + RAM | M | both | 08.P11.3 | G11 | - |
| WP-08.P11.7 | SPEC-08b | Treemap / sunburst qua webview | M | both | 08.P11.3, 07.11 | G11 | - |
| WP-08.P11.8 | SPEC-08b | Usage | L | both | 08.P11.1 | G11 | - |
| WP-08.P11.9 | SPEC-08b | History + Recap | L | both | 08.P11.1 | G11 | - |
| WP-08.P11.10 | SPEC-08b | Resources, DevTools, Diagnostics, PortConflictBar | M | both | 08.P11.1, 08.P11.2 | G11 | - |
| WP-08.P11.11 | SPEC-08b | Quota forecast | S | both | 08.P11.1 | G11 | - |
| WP-08.P11.12 | SPEC-08b | Nghiệm thu G11 và soak tổng | M | both | - | G11 | - |

## P12 (3 WP, cổng G12)

| id | spec | tên | cỡ | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|
| WP-07.14 | SPEC-07 | Gỡ fallback (P12) | M | rust | - | G12 | - |
| WP-09.15 | SPEC-09 | Cổng G12 | M | both | - | G12 | tests |
| WP-10.12 | SPEC-10 | Cắt Tauri (P12) | L | both | - | G12 | - |

## Không có phase (2 WP)

| id | spec | tên | cỡ | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|
| WP-07.13 | SPEC-07 | Gỡ route theo phase | S | web | - | - | - |
| WP-10.13 | SPEC-10 | Tài liệu | S | tool | - | - | - |

## Thống kê

- Mỗi phase: P0: 13; P1: 25; P2: 25; P3: 61; P4.0: 5; P4: 17; P5: 30; P6: 16; P7: 18; P8: 12; P9: 12; P10: 15; P11: 13; P12: 3; (trống): 2
- Mỗi spec: SPEC-01: 21; SPEC-02: 27; SPEC-03: 19; SPEC-04: 13; SPEC-05: 12; SPEC-06: 18; SPEC-07: 15; SPEC-08a: 62; SPEC-08b: 49; SPEC-09: 17; SPEC-10: 14
- Mỗi cỡ: M: 148; S: 27; L: 88; (trống): 4
- Mỗi nền tảng: win: 38; mac: 43; both: 75; tool: 14; rust: 92; web: 4; (trống): 1

## Đường găng

Trọng số S=1, M=2, L=4 (thiếu cỡ tính 2). Tính trên đồ thị phụ thuộc đã bỏ cạnh tạo vòng.

- Tới G5 (phase P0 đến P5): 17 WP, tổng trọng số 38
  01.0(S,P1) -> 01.1(M,P1) -> 01.2(M,P1) -> 01.3(S,P1) -> 01.4(M,P1) -> 01.5(M,P1) -> 01.6(L,P1) -> 01.7(L,P1) -> 01.11(M,P1) -> 01.13(M,P1) -> 05.3(M,P3) -> 05.5(M,P3) -> 05.7(M,P3) -> 10.5(L,P3) -> 10.10(M,P3) -> 10.14(M,P5) -> 10.11(M,P5)
- Tới G12 (toàn bộ): 18 WP, tổng trọng số 42
  01.0(S,P1) -> 01.1(M,P1) -> 01.2(M,P1) -> 01.3(S,P1) -> 01.4(M,P1) -> 01.5(M,P1) -> 01.6(L,P1) -> 01.7(L,P1) -> 01.11(M,P1) -> 01.13(M,P1) -> 05.3(M,P3) -> 05.5(M,P3) -> 05.7(M,P3) -> 10.5(L,P3) -> 10.10(M,P3) -> 10.14(M,P5) -> 10.11(M,P5) -> 10.12(L,P12)

## Lỗi cần sửa

Tổng 31: tham chiếu không tồn tại 6; vòng phụ thuộc 1; phụ thuộc ngược 3; không có phase 2; thiếu tests 18; thiếu done 1.

| id | spec | loại | chi tiết |
|---|---|---|---|
| WP-02.21 | SPEC-02 | vòng phụ thuộc | WP-02.21 -> WP-04.13 -> WP-02.21 |
| WP-08.P4.6 | SPEC-08a | thiếu done | thiếu điều kiện xong |
| WP-01.15 | SPEC-01 | tham chiếu không tồn tại | SPEC-01-host-core.md:683 nhắc WP-01.15, không có định nghĩa |
| WP-01.15 | SPEC-08a | tham chiếu không tồn tại | SPEC-08a-feature-port-p4-p7.md:54 nhắc WP-01.15, không có định nghĩa |
| WP-03.10 | SPEC-05 | tham chiếu không tồn tại | SPEC-05-win-gpui.md:42 nhắc WP-03.10, không có định nghĩa |
| WP-03.10 | SPEC-06 | tham chiếu không tồn tại | SPEC-06-mac-swiftui.md:18 nhắc WP-03.10, không có định nghĩa |
| WP-08.P4.0a | SPEC-01 | tham chiếu không tồn tại | SPEC-01-host-core.md:583 nhắc WP-08.P4.0a, không có định nghĩa |
| WP-08.P4.0a | SPEC-08a | tham chiếu không tồn tại | SPEC-08a-feature-port-p4-p7.md:409 nhắc WP-08.P4.0a, không có định nghĩa |
| WP-08.P4.6 | SPEC-08a | thiếu tests | thiếu mục test |
| WP-09.0 | SPEC-09 | thiếu tests | thiếu mục test |
| WP-09.1 | SPEC-09 | thiếu tests | thiếu mục test |
| WP-09.2 | SPEC-09 | thiếu tests | thiếu mục test |
| WP-09.3 | SPEC-09 | thiếu tests | thiếu mục test |
| WP-09.4 | SPEC-09 | thiếu tests | thiếu mục test |
| WP-09.5 | SPEC-09 | thiếu tests | thiếu mục test |
| WP-09.6 | SPEC-09 | thiếu tests | thiếu mục test |
| WP-09.7 | SPEC-09 | thiếu tests | thiếu mục test |
| WP-09.8 | SPEC-09 | thiếu tests | thiếu mục test |
| WP-09.9 | SPEC-09 | thiếu tests | thiếu mục test |
| WP-09.10 | SPEC-09 | thiếu tests | thiếu mục test |
| WP-09.11 | SPEC-09 | thiếu tests | thiếu mục test |
| WP-09.12 | SPEC-09 | thiếu tests | thiếu mục test |
| WP-09.13 | SPEC-09 | thiếu tests | thiếu mục test |
| WP-09.14 | SPEC-09 | thiếu tests | thiếu mục test |
| WP-09.15 | SPEC-09 | thiếu tests | thiếu mục test |
| WP-09.16 | SPEC-09 | thiếu tests | thiếu mục test |
| WP-07.13 | SPEC-07 | không có phase | không suy ra được phase |
| WP-10.13 | SPEC-10 | không có phase | không suy ra được phase |
| WP-02.0f | SPEC-02 | phụ thuộc ngược | WP-02.0f (P2) phụ thuộc WP-01.14a (P3) ở phase sau |
| WP-09.8 | SPEC-09 | phụ thuộc ngược | WP-09.8 (P0) phụ thuộc WP-09.3 (P3) ở phase sau |
| WP-09.8 | SPEC-09 | phụ thuộc ngược | WP-09.8 (P0) phụ thuộc WP-03.13 (P5) ở phase sau |
