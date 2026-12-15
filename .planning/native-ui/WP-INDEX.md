# WP-INDEX

Sinh tự động bởi `scripts/wp-index.mjs`, không sửa tay. Nguồn: `SPEC-*.md` (bảng WP và mục WP-04.x). Dữ liệu máy đọc: `wp.json`.

Phase của WP thuộc SPEC-08a / 08b lấy từ id (`WP-08.P<n>.<m>`); phase của các SPEC khác lấy từ cột `phase` của bảng WP, thiếu cột thì suy từ bảng `PHASE_OVERRIDES` trong script. Máy chạy lấy từ cột `máy` (`win`, `mac`, `any`). Nền tảng lấy từ cột "Nửa" hoặc cột `máy`, còn lại theo bảng `PLATFORM_OVERRIDES`.

Tổng: **296** WP, **0** lỗi.

## P0 (12 WP, cổng G0)

| id | spec | tên | cỡ | máy | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|---|
| WP-03.S1 | SPEC-03 | Spike terminal Windows (S1). Chủ duy nhất của S1 | M | win | win | 05.0 | G0 | - |
| WP-03.S2 | SPEC-03 | Spike terminal macOS (S2). Chủ duy nhất của S2 | M | mac | mac | - | G0 | - |
| WP-03.S3 | SPEC-03 | Spike IME (S3), chạy trên cả máy Windows và Mac | S | any | both | - | G0 | - |
| WP-05.0 | SPEC-05 | Chốt pin + license + mirror | S | win | win | - | G0 | - |
| WP-05.1 | SPEC-05 | Spike S4 tray / toast | M | win | win | 05.0 | G0 | - |
| WP-06.S6 | SPEC-06 | Spike UniFFI stream | M | mac | mac | - | G0 | - |
| WP-06.S7 | SPEC-06 | Spike editor | L | mac | mac | - | G0 | - |
| WP-07.0 | SPEC-07 | Spike S5 (chủ duy nhất S5, Z3) | M | both | both | 05.0 | G0 | - |
| WP-09.0 | SPEC-09 | Mốc E2E 4.1 (P0) | S | any | tool | - | G0 | - |
| WP-09.8a | SPEC-09 | Perf: sampler + soak rút gọn 1 giờ + report (baseline P0; chủ của việc đo RAM / CPU lần đầu ở P3, SPEC-05 05.1 | M | any | tool | - | G0 | - |
| WP-09.9 | SPEC-09 | Baseline Tauri + adapter CDP (dời vào P0) | M | any | tool | 09.8a | G0 | - |
| WP-09.17 | SPEC-09 | Chạy cổng: scripts/gate.mjs <G> + docs/qa/native/gates.json + lưu kết quả (R3 Z7) | M | any | tool | - | G0 | - |

## P1 (28 WP, cổng G1)

| id | spec | tên | cỡ | máy | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|---|
| WP-01.0 | SPEC-01 | Khung crate + quy tắc tầng | S | any | rust | - | G1 | - |
| WP-01.1 | SPEC-01 | Dời module (a) lá | M | any | rust | 01.0 | G1 | - |
| WP-01.2 | SPEC-01 | HostCore + TauriUi | M | any | rust | 01.1 | G1 | - |
| WP-01.3 | SPEC-01 | Đường event + Desk wiring | S | any | rust | 01.2 | G1 | - |
| WP-01.4 | SPEC-01 | WorkspaceHost + MCP + PageWorkspace | M | any | rust | 01.3 | G1 | - |
| WP-01.5 | SPEC-01 | PTY + serve + episodes | M | any | rust | 01.4 | G1 | - |
| WP-01.6 | SPEC-01 | Host methods của Desk | L | any | rust | 01.5 | G1 | - |
| WP-01.7 | SPEC-01 | Remote | L | any | rust | 01.6 | G1 | - |
| WP-01.8 | SPEC-01 | Files, chat, preview, bug report | M | any | rust | 01.6 | G1 | - |
| WP-01.9 | SPEC-01 | Disk | L | any | rust | 01.6 | G1 | - |
| WP-01.10 | SPEC-01 | Lifecycle, power, toast, menu toast, tray waiting, links | M | any | rust | 01.4, 01.6 | G1 | - |
| WP-01.11 | SPEC-01 | host_core::ipc::dispatch, ccm.rs mỏng | M | any | rust | 01.7, 01.8, 01.9, 01.10 | G1 | - |
| WP-01.12 | SPEC-01 | Tap monitor có quyền đủ | S | any | rust | 01.5 | G1 | - |
| WP-01.13 | SPEC-01 | Headless G1 | M | any | rust | 01.11, 01.12 | G1 | - |
| WP-01.14a | SPEC-01 | Khung RoutedWorkspace (cuối P1, dùng từ P3; R3-17) | S | any | rust | 01.13 | G1 | - |
| WP-01.17 | SPEC-01 | PTY đóng cùng app, khôi phục --resume (chốt C10/C22) | S | any | rust | 01.5 | G1 | - |
| WP-01.V | SPEC-01 | Sửa vault không tạo master key khi đọc Keychain lỗi (X12, R1B-01). Trạng thái kiểm 09/12/2026 (commit 41545980 | S | any | rust | - | G1 | - |
| WP-02.1 | SPEC-02 | Khung ui-api | M | any | rust | 01.0 | G1 | - |
| WP-02.2 | SPEC-02 | ts-rs + parity | S | any | rust | 02.1 | G1 | - |
| WP-02.3 | SPEC-02 | Type hoá domain P3 | M | any | rust | 02.1, 01.11 | G1 | - |
| WP-02.4 | SPEC-02 | Type hoá domain P4 | S | any | rust | 02.1 | G1 | - |
| WP-02.5 | SPEC-02 | core-prefs + Tauri | L | any | rust | - | G1 | - |
| WP-09.1 | SPEC-09 | Khung e2e-proto + crate e2e-host (server WS dùng chung) + schema | S | any | rust | 01.0 | G1 | - |
| WP-09.16 | SPEC-09 | Ma trận instance, prefs, dữ liệu chéo kênh D5 / D8 / D12 | M | any | tool | 10.1, 01.V, 01.17 | G1 | - |
| WP-10.1 | SPEC-10 | core-instance: khoá + ctl + tương thích | M | both | both | 01.10, 01.17 | G1 | - |
| WP-10.2 | SPEC-10 | Phát hành 4.2.0 prefs | S | any | tool | 02.5, 01.V, 10.1, 10.3 | G1 | - |
| WP-10.3 | SPEC-10 | Updater 4.2 hiểu prerelease, minOs, tên asset 5.x, feed nới | M | any | rust | - | G1 | - |
| WP-10.13 | SPEC-10 | Tài liệu (mở lại mỗi mốc P1, P3, G5, P12) | S | any | tool | - | G1 | - |

## P2 (25 WP, cổng G2)

| id | spec | tên | cỡ | máy | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|---|
| WP-02.0f | SPEC-02 | Khung ffi-swift + host-core::facade tối thiểu (đầu P2; Y6, R2A-08) | M | mac | mac | 01.2, 01.14a, 02.5 | G2 | - |
| WP-02.6 | SPEC-02 | Golden export (spy + viết tay) | M | any | rust | - | G2 | - |
| WP-02.7 | SPEC-02 | core-vm client + entities; pump host-core::monitor | L | any | rust | 02.6, 01.12 | G2 | - |
| WP-02.8 | SPEC-02 | Model dẫn xuất Monitor | M | any | rust | 02.7 | G2 | - |
| WP-02.9 | SPEC-02 | Rail | L | any | rust | 02.7 | G2 | - |
| WP-02.10 | SPEC-02 | Usage, pricing, recap, timeline | M | any | rust | 02.6 | G2 | - |
| WP-02.11 | SPEC-02 | Workspace model. Chủ duy nhất của core-vm::workspace (Z3); SPEC-08a WP-08.P5.1 chỉ trỏ về đây và WP-02.20 | L | any | rust | 02.6, 02.5 | G2 | - |
| WP-02.12 | SPEC-02 | Search | M | any | rust | 02.6, 02.15 | G2 | - |
| WP-02.13 | SPEC-02 | Diff + graph | M | any | rust | 02.6 | G2 | - |
| WP-02.14 | SPEC-02 | i18n runtime | M | any | rust | 04.6 | G2 | - |
| WP-02.15 | SPEC-02 | secret_mask + fold (theme runtime thuộc SPEC-04 WP-04.2, một chủ) | S | any | rust | 02.6 | G2 | - |
| WP-02.16 | SPEC-02 | Frame qua UniFFI (mở rộng slice thật) | M | mac | mac | 02.0f, 02.7, 02.8, 06.S6 | G2 | - |
| WP-03.1 | SPEC-03 | term-proto | S | any | rust | - | G2 | - |
| WP-03.2 | SPEC-03 | Client PTY WS | M | any | rust | 03.1, 01.17 | G2 | - |
| WP-03.3 | SPEC-03 | Model headless | M | any | rust | 03.1 | G2 | - |
| WP-03.4 | SPEC-03 | Click-menu | M | any | rust | 03.3, 02.6 | G2 | - |
| WP-03.5 | SPEC-03 | Marks + bookmarks + lịch sử | M | any | rust | 03.3, 02.15 | G2 | - |
| WP-03.6 | SPEC-03 | Link + copy | M | any | rust | 03.3 | G2 | - |
| WP-03.7 | SPEC-03 | Problems + search | M | any | rust | 03.3 | G2 | - |
| WP-03.8 | SPEC-03 | Fixture + term-record | M | any | rust | 03.2 | G2 | - |
| WP-04.1 | SPEC-04 | Xuất token | M | any | ? | - | G2 | - |
| WP-04.2 | SPEC-04 | ui-base::theme (chủ duy nhất của theme runtime; SPEC-02 B7 trỏ về đây) | L | any | ? | 04.1 | G2 | - |
| WP-04.6 | SPEC-04 | i18n lõi | L | any | ? | - | G2 | - |
| WP-09.2 | SPEC-09 | Golden: export + lock + bless | M | any | tool | 02.6 | G2 | - |
| WP-09.3 | SPEC-09 | Runner Node + sandbox + client | M | any | tool | 09.1 | G2 | - |

## P3 (59 WP, cổng G3)

| id | spec | tên | cỡ | máy | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|---|
| WP-03.9 | SPEC-03 | FFI mac | M | mac | mac | 03.2, 03.S2, 02.0f | G3 | - |
| WP-03.11 | SPEC-03 | Palette terminal | S | any | rust | 04.2 | G3 | - |
| WP-04.3 | SPEC-04 | Sinh Rust, Swift + adapter | M | any | ? | 04.1, 04.2, 05.3, 06.0 | G3 | - |
| WP-04.4 | SPEC-04 | Font | M | any | ? | 05.3, 06.0 | G3 | - |
| WP-04.5 | SPEC-04 | Motion + sao + Spinner | S | any | ? | 04.3 | G3 | - |
| WP-04.7 | SPEC-04 | i18n Swift + host strings | S | any | ? | 04.6, 01.11, 02.0f | G3 | - |
| WP-04.8 | SPEC-04 | Kit Windows, nhóm 1 (nguyên tử + overlay) | L | win | win | 04.3, 04.6 | G3 | - |
| WP-04.9 | SPEC-04 | Kit Windows, nhóm 2 (danh sách, cây, command, đồ thị) | L | win | win | 04.8 | G3 | - |
| WP-04.10 | SPEC-04 | Kit macOS | L | mac | mac | 04.3, 04.6, 04.7 | G3 | - |
| WP-04.11 | SPEC-04 | Registry phím + focus | M | any | ? | 02.5, 02.7 | G3 | - |
| WP-04.12 | SPEC-04 | A11y cơ bản + QA bàn phím | M | any | ? | 04.8, 04.9, 04.10, 04.11 | G3 | - |
| WP-04.14 | SPEC-04 | Shape theo theme cho 15 theme cũ (R3 C2) | M | both | both | 04.1, 04.3, 04.8, 04.10 | G3 | - |
| WP-05.3 | SPEC-05 | Khung crate + boot | M | win | win | 05.0, 01.13, 01.17, 10.1 | G3 | - |
| WP-05.4 | SPEC-05 | Cửa sổ | M | win | win | 05.3 | G3 | - |
| WP-05.5 | SPEC-05 | WinUi + WinEffects | M | win | win | 05.3, 01.2, 01.3, 01.4, 01.13 | G3 | - |
| WP-05.6 | SPEC-05 | Tray | M | win | win | 05.1, 05.5 | G3 | - |
| WP-05.7 | SPEC-05 | Toast, AUMID, badge, flash | M | win | win | 05.1, 05.5, 01.10 | G3 | - |
| WP-05.8 | SPEC-05 | Deep link, autostart, power, drop | M | win | win | 05.3, 05.5 | G3 | - |
| WP-05.9 | SPEC-05 | Root, router, WebSlot, cửa sổ Settings | L | win | win | 05.4, 07.2, 07.4, 07.5, 09.0 | G3 | - |
| WP-05.10 | SPEC-05 | VmModel + nhận frame | M | win | win | 05.3, 02.7 | G3 | - |
| WP-05.11 | SPEC-05 | Keymap, focus, a11y nền | M | win | win | 05.9, 04.8, 04.11 | G3 | - |
| WP-06.0 | SPEC-06 | Toolchain | M | mac | mac | 02.0f | G3 | - |
| WP-06.1 | SPEC-06 | AppKit lifecycle + cửa sổ | M | mac | mac | 06.0, 01.2 | G3 | - |
| WP-06.2 | SPEC-06 | Bridge lõi | M | mac | mac | 06.0, 01.13, 02.0f | G3 | - |
| WP-06.3 | SPEC-06 | Frame + store | M | mac | mac | 06.2, 02.0f, 02.7 | G3 | - |
| WP-06.4 | SPEC-06 | ApiGateway | S | mac | mac | 06.2, 02.3, 02.4 | G3 | - |
| WP-06.5 | SPEC-06 | Single instance + link | M | mac | mac | 06.1, 10.1 | G3 | - |
| WP-06.6 | SPEC-06 | Shutdown + crash | M | mac | mac | 06.2, 07.4, 01.17 | G3 | - |
| WP-06.7 | SPEC-06 | Menu bar | M | mac | mac | 06.1, 04.11 | G3 | - |
| WP-06.8 | SPEC-06 | Status item + Dock | M | mac | mac | 06.2 | G3 | - |
| WP-06.9 | SPEC-06 | Notification + login item | M | mac | mac | 06.2, 06.5 | G3 | - |
| WP-06.10 | SPEC-06 | Drop, clipboard, move, power | S | mac | mac | 06.2 | G3 | - |
| WP-06.11 | SPEC-06 | Theme, font, i18n, zoom | M | mac | mac | 04.3, 04.4, 04.7 | G3 | - |
| WP-06.12 | SPEC-06 | List AppKit + nối Kit | L | mac | mac | 06.11, 04.10 | G3 | - |
| WP-06.13 | SPEC-06 | Focus, phím, a11y | M | mac | mac | 06.12, 04.11 | G3 | - |
| WP-06.14 | SPEC-06 | Router strangler + webview embed | M | mac | mac | 06.1, 07.3, 07.4, 07.5, 09.0 | G3 | - |
| WP-07.1 | SPEC-07 | Logic thuần dùng chung | S | any | ? | 01.11 | G3 | - |
| WP-07.2 | SPEC-07 | WebHost Windows | L | win | win | 07.0, 07.1, 05.3 | G3 | - |
| WP-07.3 | SPEC-07 | WebHost macOS | L | mac | mac | 07.0, 07.1, 06.1, 06.2 | G3 | - |
| WP-07.4 | SPEC-07 | Shim native + bridge | M | both | both | 07.2, 07.3, 01.11, 02.5 | G3 | - |
| WP-07.5 | SPEC-07 | Embed mode + router nội bộ + cờ dịch vụ | M | any | ? | 07.4 | G3 | - |
| WP-07.6 | SPEC-07 | Đồng bộ theme / locale / prefs | M | any | ? | 07.5, 02.5 | G3 | - |
| WP-07.7 | SPEC-07 | Router strangler | M | both | both | 07.2, 07.3, 07.5 | G3 | - |
| WP-07.8 | SPEC-07 | Overlay (a)(b)(c) | M | both | both | 07.2, 07.3 | G3 | - |
| WP-07.9 | SPEC-07 | Focus + phím tắt | M | both | both | 07.2, 07.3, 05.11, 06.13 | G3 | - |
| WP-07.12 | SPEC-07 | Đo RAM + Diagnostics | S | both | both | 07.2, 07.3 | G3 | - |
| WP-09.4 | SPEC-09 | Bridge adapter GPUI (Win) | L | win | win | 09.1, 09.3, 05.3, 05.5, 04.8 | G3 | - |
| WP-09.5 | SPEC-09 | Bridge adapter SwiftUI (mac) | L | mac | mac | 09.1, 09.3, 06.1, 06.2, 04.10 | G3 | - |
| WP-09.7 | SPEC-09 | Snapshot: mac + Win + ui-compare | M | any | both | 09.4, 09.5, 04.1, 04.8, 04.10 | G3 | - |
| WP-09.11 | SPEC-09 | Bảng chuyển E2E + bộ smoke G3 | L | any | tool | 09.3, 09.4, 09.5, 01.7 | G3 | - |
| WP-09.13 | SPEC-09 | qa-fast native + map | M | any | tool | 09.2, 09.3 | G3 | - |
| WP-09.14 | SPEC-09 | Lint + kiểm bảo mật | S | any | tool | 09.4, 09.5 | G3 | - |
| WP-10.4 | SPEC-10 | Danh tính kênh + đường dẫn ngoài | M | both | both | 10.1, 05.3, 06.0 | G3 | - |
| WP-10.5 | SPEC-10 | Windows packaging (chủ WP; SPEC-05 mục 8 là phần Windows khớp theo) | L | win | win | 10.4, 05.7, 05.8 | G3 | - |
| WP-10.6 | SPEC-10 | Windows updater | M | win | win | 10.3, 10.5 | G3 | - |
| WP-10.7 | SPEC-10 | macOS packaging (chủ WP; SPEC-06 mục 9 là phần mac khớp theo) | L | mac | mac | 10.4, 06.0 | G3 | - |
| WP-10.8 | SPEC-10 | macOS updater tự viết (port update_host.rs, C18) | M | mac | mac | 10.7 | G3 | - |
| WP-10.9 | SPEC-10 | Preview lần đầu không có prefs.json | M | both | both | 02.5, 10.4 | G3 | - |
| WP-10.10 | SPEC-10 | CI + feed + kiểm asset | M | any | tool | 10.5, 10.7 | G3 | - |

## P4.0 (6 WP, cổng G4)

| id | spec | tên | cỡ | máy | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|---|
| WP-01.14 | SPEC-01 | WorkspaceService + route P4.0 + bảng action. Chủ duy nhất của WorkspaceService (Z3); SPEC-08a WP-08.P5.5 chỉ c | M | any | rust | 01.14a, 02.11 | G4 | - |
| WP-01.15a | SPEC-01 | Dịch vụ nền nhóm A: chuỗi notify + push | L | any | rust | 01.14, 02.8, 02.18 | G4 | - |
| WP-01.15b | SPEC-01 | Dịch vụ nền nhóm A: còn lại | M | any | rust | 01.14, 02.18 | G4 | - |
| WP-01.16 | SPEC-01 | Dịch vụ nền nhóm B, cần pane (code P4.0, bật ở WP-01.18) | L | any | rust | 01.14, 02.11, 02.18 | G4 | - |
| WP-01.19 | SPEC-01 | Ô trả lời trên notification (ngoại lệ #10, R3 C6) | M | any | rust | 01.15a, 01.14 | G4 | - |
| WP-02.18 | SPEC-02 | Model P4.0 | M | any | rust | 02.6, 02.8, 02.11 | G4 | - |

## P4 (31 WP, cổng G4)

| id | spec | tên | cỡ | máy | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|---|
| WP-02.19 | SPEC-02 | Model P4 Monitor còn lại | M | any | rust | 02.8, 02.9 | G4 | - |
| WP-04.15 | SPEC-04 | Elevation 3 mức + tint từ token + token pane card / pill tab / seam (O4, O5; ý tưởng từ Orca, MIT) | M | any | ? | 04.1, 04.2, 04.3, 04.14 | G4 | - |
| WP-04.16 | SPEC-04 | Quy tắc phản hồi theo thời gian (O6) thành helper Kit + lint | S | any | ? | 04.2, 04.8, 04.10 | G4 | - |
| WP-07.13 | SPEC-07 | Gỡ route theo phase (lặp mỗi cổng G4 đến G11) | S | any | ? | 08.P4.15 | G4 | - |
| WP-08.P4.1 | SPEC-08a | = WP-02.19 (SPEC-02): board, compact, command panel, sort. Chủ của model là SPEC-02 (Y11, R2A-11); ở đây chỉ c | ? | any | ? | 02.19 | G4 | - |
| WP-08.P4.2 | SPEC-08a | Rust chung: rail live, chọn, kéo, peek, snooze, mode | M | any | ? | 02.8, 02.9, 02.11 | G4 | - |
| WP-08.P4.3 | SPEC-08a | = WP-02.18 + WP-02.19 (SPEC-02): menu_queue, notify, toasts, share_mode, derive::inbox mở rộng. Chủ của model  | ? | any | ? | 02.18, 02.19, 01.2 | G4 | - |
| WP-08.P4.4 | SPEC-08a | = WP-02.8 (derive::header) + WP-02.18 (away, resources) + WP-02.19 (quota, phone_chip, cli_version, sys_sample | ? | any | ? | 02.8, 02.18, 02.19 | G4 | - |
| WP-08.P4.5 | SPEC-08a | Win: board + thẻ + done + menu thẻ | M | win | win | 08.P4.1, 04.8, 04.9 | G4 | - |
| WP-08.P4.6 | SPEC-08a | Win: compact, command panel, card focus (đổi tên, ghi chú), banner | M | win | win | 08.P4.1, 08.P4.4, 04.8, 04.9 | G4 | - |
| WP-08.P4.7 | SPEC-08a | Win: rail danh sách, hàng, menu, chọn, kéo | L | win | win | 08.P4.2, 04.8, 04.9 | G4 | - |
| WP-08.P4.8 | SPEC-08a | Win: rail phụ + chrome + footer + status | M | win | win | 08.P4.2, 08.P4.3, 08.P4.4, 08.P4.16, 05.9 | G4 | - |
| WP-08.P4.9 | SPEC-08a | Win: Inbox + toast + notification host | M | win | win | 08.P4.3, 05.5, 09.4 | G4 | - |
| WP-08.P4.10 | SPEC-08a | mac: board + thẻ + done + menu thẻ | M | mac | mac | 08.P4.1, 02.0f, 04.10 | G4 | - |
| WP-08.P4.11 | SPEC-08a | mac: compact, command panel, card focus (đổi tên, ghi chú), banner | M | mac | mac | 08.P4.1, 08.P4.4, 04.10 | G4 | - |
| WP-08.P4.12 | SPEC-08a | mac: rail danh sách, hàng, menu, chọn, kéo | L | mac | mac | 08.P4.2, 04.10 | G4 | - |
| WP-08.P4.13 | SPEC-08a | mac: rail phụ + chrome + footer + status | M | mac | mac | 08.P4.2, 08.P4.3, 08.P4.4, 08.P4.16, 06.7, 04.10 | G4 | - |
| WP-08.P4.14 | SPEC-08a | mac: Inbox + toast + notification host | M | mac | mac | 08.P4.3, 06.8, 06.9, 04.10 | G4 | - |
| WP-08.P4.15 | SPEC-08a | E2E + snapshot baseline + QA + RAM + tắt route (cổng G4) | M | any | ? | 08.P4.1, 08.P4.2, 08.P4.3, 08.P4.4, 08.P4.5, 08.P4.6, 08.P4.7, 08.P4.8, 08.P4.9, 08.P4.10, 08.P4.11, 08.P4.12, 08.P4.13, 08.P4.14, 08.P4.16, 01.14, 01.15a, 01.15b, 01.16 | G4 | - |
| WP-08.P4.16 | SPEC-08a | Rust nhỏ cho chip tài khoản: accounts::{view, pick} + ui-api::accounts list / pick (C26) | S | any | ? | 02.5, 02.6, 04.1 | G4 | - |
| WP-08.P4.17 | SPEC-08a | Rust chung: cây sidebar machine > project > worktree > session thay rail 3 mode + 3 cách gom (O1, O3) | M | any | ? | 08.P4.2, 02.19 | G4 | - |
| WP-08.P4.18 | SPEC-08a | Win: sidebar cây (O1) + chrome tối giản (O3) | L | win | win | 08.P4.17, 08.P4.7, 04.15 | G4 | - |
| WP-08.P4.19 | SPEC-08a | mac: sidebar cây (O1) + chrome tối giản (O3) | L | mac | mac | 08.P4.17, 08.P4.12, 04.15 | G4 | - |
| WP-08.P4.20 | SPEC-08a | Rust chung: model status bar dưới cùng (O2) | S | any | ? | 08.P4.4 | G4 | - |
| WP-08.P4.21 | SPEC-08a | Win: status bar dưới cùng, bỏ NextQuotaBar / HeaderStatusPopover / Resources tách rời (O2) | M | win | win | 08.P4.20, 08.P4.8, 04.15 | G4 | - |
| WP-08.P4.22 | SPEC-08a | mac: status bar dưới cùng (O2) | M | mac | mac | 08.P4.20, 08.P4.13, 04.15 | G4 | - |
| WP-08.P4.23 | SPEC-08a | Rust chung: Inbox "Cần bạn" gom theo máy + thông báo gom nhóm có giới hạn tần suất (O8, O13) | M | any | ? | 08.P4.3, 08.P4.9 | G4 | - |
| WP-08.P4.24 | SPEC-08a | Win: Inbox "Cần bạn" dạng card + toast gom nhóm (O8, O13) | M | win | win | 08.P4.23, 08.P4.9, 04.15 | G4 | - |
| WP-08.P4.25 | SPEC-08a | mac: Inbox "Cần bạn" dạng card + thông báo gom nhóm (O8, O13) | M | mac | mac | 08.P4.23, 08.P4.14, 04.15 | G4 | - |
| WP-09.12 | SPEC-09 | Checklist QA + quy trình dogfood | S | any | tool | - | G4 | - |
| WP-09.18 | SPEC-09 | Checklist QA phản hồi theo thời gian (O6) + lint | S | any | tool | 04.16, 09.12, 09.13 | G4 | - |

## P5 (33 WP, cổng G5)

| id | spec | tên | cỡ | máy | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|---|
| WP-01.18 | SPEC-01 | WorkspaceService thành bên thực thi đủ 38 action (R3-03) | M | any | rust | 01.16, 02.20 | G5 | - |
| WP-02.20 | SPEC-02 | Model P5 Workspace mở rộng (cùng chủ với 02.11) | L | any | rust | 02.11 | G5 | - |
| WP-03.10M-a | SPEC-03 | Vẽ SwiftTerm | L | mac | mac | 03.9, 03.11, 06.1, 06.2 | G5 | - |
| WP-03.10M-b | SPEC-03 | Input + overlay mac | L | mac | mac | 03.10M-a, 03.4, 03.5, 03.6, 03.7 | G5 | - |
| WP-03.10W-a | SPEC-03 | Vẽ GPUI | L | win | win | 03.3, 03.11, 05.3, 05.5 | G5 | - |
| WP-03.10W-b | SPEC-03 | Input GPUI | L | win | win | 03.10W-a, 03.S3 | G5 | - |
| WP-03.12 | SPEC-03 | Parity harness | M | any | both | 03.8, 03.10W-a, 03.10M-a, 09.4, 09.5 | G5 | - |
| WP-03.13 | SPEC-03 | Hiệu năng terminal nhiều pane: phần riêng terminal. Soak + script đo thuộc SPEC-09 WP-09.8b (một chủ, Z3) | M | any | both | 03.10W-b, 03.10M-b, 03.12, 09.8b | G5 | - |
| WP-07.10 | SPEC-07 | Browser pane native (phần WebHost) | L | both | both | 07.8, 07.9, 08.P5.7, 08.P5.12 | G5 | - |
| WP-08.P5.1 | SPEC-08a | = WP-02.11 + WP-02.20 (SPEC-02): cây layout, stage, preset, undo, hint, snap, drop compass, explorer pin. Chủ  | ? | any | ? | 02.11, 02.20 | G5 | - |
| WP-08.P5.2 | SPEC-08a | Rust: action workspace (pane, tab, group, open*, split, move, swap, detach) | L | any | ? | 08.P5.1 | G5 | - |
| WP-08.P5.3 | SPEC-08a | Rust: close, closed stack, reopen, restore, saved layouts | M | any | ? | 08.P5.2 | G5 | - |
| WP-08.P5.4 | SPEC-08a | Rust: keys, focus, overview, project switcher, launch templates, tab menu, head actions | M | any | ? | 02.11, 02.20 | G5 | - |
| WP-08.P5.5 | SPEC-08a | ui-api workspace + bật Route::Native cho 12 tool MCP (phần riêng). WorkspaceService là của WP-01.14, đường dẫn | M | any | ? | 01.14, 01.16, 08.P5.2, 08.P5.3 | G5 | - |
| WP-08.P5.6 | SPEC-08a | Rust: pane lifecycle trên term-core + menu_queue + marks / bookmarks / cmdhist model | M | any | ? | 03.2, 03.4, 03.5, 08.P5.2 | G5 | - |
| WP-08.P5.7 | SPEC-08a | Win: canvas, stage, divider, group frame, empty state | M | win | win | 08.P5.1, 08.P5.2, 08.P5.4, 05.3, 05.9 | G5 | - |
| WP-08.P5.8 | SPEC-08a | Win: drag / drop, compass, ghost, file drop, split hint, layout menu, undo toast | M | win | win | 08.P5.7, 07.0 | G5 | - |
| WP-08.P5.9 | SPEC-08a | Win: tab strip, pane header, PaneControls, SplitMenu, menu "Thao tác khác" | M | win | win | 08.P5.4, 08.P5.7 | G5 | - |
| WP-08.P5.10 | SPEC-08a | Win: launch picker, project switcher, layouts dialog, restore picker, close confirm, agent choice | M | win | win | 08.P5.3, 08.P5.4, 08.P5.5 | G5 | - |
| WP-08.P5.11 | SPEC-08a | Win: lớp phủ pane term, thanh nút menu, find, marks UI, quick shell, nhận file | L | win | win | 08.P5.6, 03.10W-a, 03.10W-b | G5 | - |
| WP-08.P5.12 | SPEC-08a | mac: canvas, stage, divider, group frame, drag / drop, compass, layout menu | L | mac | mac | 08.P5.1, 08.P5.2, 08.P5.4, 06.1, 06.3 | G5 | - |
| WP-08.P5.13 | SPEC-08a | mac: tab strip, header, menu, launch, project switcher, dialogs | L | mac | mac | 08.P5.4, 08.P5.5, 08.P5.12 | G5 | - |
| WP-08.P5.14 | SPEC-08a | mac: lớp phủ pane term, thanh nút menu, find, marks UI, quick shell, nhận file | L | mac | mac | 08.P5.6, 03.10M-a, 03.10M-b | G5 | - |
| WP-08.P5.15 | SPEC-08a | Browser pane: chỉ phần UI pane (toolbar, tab, nút devtools, handoff); phần WebHost là của WP-07.10 | L | any | ? | 07.0, 07.2, 07.3, 07.10, 08.P5.10 | G5 | - |
| WP-08.P5.16 | SPEC-08a | Drawer Explorer (vỏ) + vỏ pane viewer vùng pane web (route panes) | M | any | ? | 08.P5.7, 08.P5.12, 07.2, 07.3 | G5 | - |
| WP-08.P5.17 | SPEC-08a | E2E, snapshot, QA tay nhóm Workspace + terminal | M | any | ? | 08.P5.7, 08.P5.8, 08.P5.9, 08.P5.10, 08.P5.11, 08.P5.12, 08.P5.13, 08.P5.14, 08.P5.15, 08.P5.16, 09.4, 09.5, 09.6 | G5 | - |
| WP-08.P5.18 | SPEC-08a | Hiệu năng và soak 6 pane, cổng G5: chỉ chạy WP-09.8b với nhóm workspace, không viết script đo riêng (R3 Z3) | M | any | ? | 08.P5.17, 09.8b, 03.13 | G5 | - |
| WP-09.6 | SPEC-09 | Terminal: terminal.* + parity | M | any | both | 09.4, 09.5, 03.3, 03.8, 03.12 | G5 | - |
| WP-09.8b | SPEC-09 | Perf: soak 8 giờ 2 lượt Q / R + soak-print + 6 điều kiện pass (chủ soak đầy đủ; SPEC-03 03.13 và WP-08.P5.18 c | L | any | tool | 09.8a, 09.3, 09.4, 09.5 | G5 | - |
| WP-09.10 | SPEC-09 | Latency + throughput + startup | M | any | both | 09.4, 09.5, 03.10W-a, 03.10M-a | G5 | - |
| WP-09.19 | SPEC-09 | Bench hiệu năng kiểu Orca: idle CPU, main-thread jank, cold park terminal ẩn (O14; ý tưởng từ Orca, MIT) | M | any | tool | 09.8a, 09.10 | G5 | - |
| WP-10.11 | SPEC-10 | G5 handoff | M | both | both | 10.5, 10.8 | G5 | - |
| WP-10.14 | SPEC-10 | Công cụ rollback | M | any | tool | 10.10, 07.7 | G5 | - |

## P6 (16 WP, cổng G6)

| id | spec | tên | cỡ | máy | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|---|
| WP-02.17a | SPEC-02 | Type hoá JIT: files + tools + chat (47 kênh = 28 desk + 19 shell) | M | any | rust | 02.1 | G6 | - |
| WP-02.21 | SPEC-02 | Model P6 Files | L | any | rust | 02.12, 04.13 | G6 | - |
| WP-04.13 | SPEC-04 | Code editor, minimap, code view ảo chỉ đọc (X19). Chủ duy nhất của crate core-syntax; không chờ SPEC-02 WP-02. | L | any | ? | 04.8, 04.10, 06.S7 | G6 | - |
| WP-08.P6.1 | SPEC-08a | Type hoá ui-api::files + ui-api::tools | M | any | ? | 02.17a, 08.P5.18 | G6 | - |
| WP-08.P6.2 | SPEC-08a | core-vm::explorer + core-vm::file_icons + script sinh icon | M | any | ? | 08.P6.1 | G6 | - |
| WP-08.P6.3 | SPEC-08a | core-vm search_view, todo_view, checks, nav, quick open | M | any | ? | 08.P6.1 | G6 | - |
| WP-08.P6.4 | SPEC-08a | core-vm::editor + core-syntax | M | any | ? | 08.P6.1 | G6 | - |
| WP-08.P6.5 | SPEC-08a | core-vm markdown, json_tree, http_file, file_links, hover | M | any | ? | 08.P6.1 | G6 | - |
| WP-08.P6.6 | SPEC-08a | Win: Explorer (tree, tab, menu, dialog, drag) | L | win | win | 08.P6.2, 08.P6.3, 04.8, 04.9 | G6 | - |
| WP-08.P6.7 | SPEC-08a | Win: quick open, nav, outline picker, search / todo / checks / changes view | M | win | win | 08.P6.3, 08.P6.6 | G6 | - |
| WP-08.P6.8 | SPEC-08a | Win: FilePane viewer, toolbar, banner, find, trạng thái, side panel | L | win | win | 08.P6.4, 08.P6.5, 08.P6.7 | G6 | - |
| WP-08.P6.9 | SPEC-08a | Win: editor engine (gpui-component code editor) + minimap | L | win | win | 08.P6.4, 08.P6.8, 03.S3 | G6 | - |
| WP-08.P6.10 | SPEC-08a | mac: Explorer + pickers + 5 view | L | mac | mac | 08.P6.2, 08.P6.3, 04.10 | G6 | - |
| WP-08.P6.11 | SPEC-08a | mac: FilePane viewer, toolbar, banner, side panel | L | mac | mac | 08.P6.4, 08.P6.5, 08.P6.10 | G6 | - |
| WP-08.P6.12 | SPEC-08a | mac: editor engine, CÓ ĐIỀU KIỆN theo S7 (C8) | L | mac | mac | 08.P6.4, 08.P6.11, 06.S7 | G6 | - |
| WP-08.P6.13 | SPEC-08a | Nghiệm thu G6 | M | any | ? | 08.P6.6, 08.P6.7, 08.P6.8, 08.P6.9, 08.P6.10, 08.P6.11, 08.P6.12 | G6 | - |

## P7 (21 WP, cổng G7)

| id | spec | tên | cỡ | máy | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|---|
| WP-02.17b | SPEC-02 | Type hoá JIT: git + wt (56 kênh) | M | any | rust | 02.1 | G7 | - |
| WP-02.22 | SPEC-02 | Model P7 Git | L | any | rust | 02.13 | G7 | - |
| WP-08.P7.1 | SPEC-08a | Rust chung A: git_view (diff opts, group / tree changes, stage state, imports, blame, image sides, stash name, | M | any | ? | 02.6, 02.13, 02.17b | G7 | - |
| WP-08.P7.2 | SPEC-08a | Rust chung B: git_refs, merge, pr | M | any | ? | 02.6, 02.17b | G7 | - |
| WP-08.P7.3 | SPEC-08a | Rust chung C: worktree, diff_comments, fixture git-repo, 10 diff thật | M | any | ? | 02.13, 02.17b, 03.2 | G7 | - |
| WP-08.P7.4 | SPEC-08a | Widget DiffView inline (Win) | M | win | win | 08.P7.1, 04.9 | G7 | - |
| WP-08.P7.5 | SPEC-08a | Widget DiffView inline (mac) | M | mac | mac | 08.P7.1, 04.10 | G7 | - |
| WP-08.P7.6 | SPEC-08a | SplitDiff + HunkPopup + ChangeRuler (Win) | M | win | win | 08.P7.4 | G7 | - |
| WP-08.P7.7 | SPEC-08a | SplitDiff + HunkPopup + ChangeRuler (mac) | M | mac | mac | 08.P7.5 | G7 | - |
| WP-08.P7.8 | SPEC-08a | ChangesPane + CommitBox + Discard + Stash dialog + Review with Codex (Win) | L | win | win | 08.P7.1, 08.P7.4, 08.P7.6, 08.P5.7, 08.P5.9 | G7 | - |
| WP-08.P7.9 | SPEC-08a | ChangesPane + CommitBox + Discard + Stash dialog + Review with Codex (mac) | L | mac | mac | 08.P7.1, 08.P7.5, 08.P7.7, 08.P5.12, 08.P5.13 | G7 | - |
| WP-08.P7.10 | SPEC-08a | ConflictView + ImageCompare + TextCompare + LocalHistory (cả hai nửa) | M | any | ? | 08.P7.1, 08.P7.2, 08.P7.4, 08.P7.5 | G7 | - |
| WP-08.P7.11 | SPEC-08a | Log: bảng, graph cell, filter bar, chi tiết, file tree, diff panel (Win) | L | win | win | 08.P7.2, 08.P7.4, 04.9 | G7 | - |
| WP-08.P7.12 | SPEC-08a | Log (mac) | L | mac | mac | 08.P7.2, 08.P7.5, 04.10 | G7 | - |
| WP-08.P7.13 | SPEC-08a | Refs tree + toolbar + Push + New branch + StashMenu + account picker | M | any | ? | 08.P7.2, 08.P7.11, 08.P7.12 | G7 | - |
| WP-08.P7.14 | SPEC-08a | PR panel + Create + Merge + CI chip + toast CI + Issue open | M | any | ? | 08.P7.2, 08.P7.13, 08.P4.7, 08.P4.12 | G7 | - |
| WP-08.P7.15 | SPEC-08a | Worktree: menu, tạo / xoá, merge, cleanup, compare, config, checklist, sweep | L | any | ? | 08.P7.3, 08.P7.4, 03.2, 08.P5.6 | G7 | - |
| WP-08.P7.16 | SPEC-08a | Checkpoints + Turn changes + Diff comments + đóng G7 | M | any | ? | 08.P7.4, 08.P7.5, 08.P7.6, 08.P7.7, 08.P7.8, 08.P7.9, 08.P7.10, 08.P7.11, 08.P7.12, 08.P7.13, 08.P7.14, 08.P7.15 | G7 | - |
| WP-08.P7.17 | SPEC-08a | Rust chung: ghi chú theo dòng trên diff gom thành prompt điền sẵn vào composer (O10) | S | any | ? | 08.P7.3 | G7 | - |
| WP-08.P7.18 | SPEC-08a | Win: gutter thêm ghi chú trên DiffView + nút "Gửi cho agent" điền composer (O10) | M | win | win | 08.P7.17, 08.P7.4, 08.P7.6 | G7 | - |
| WP-08.P7.19 | SPEC-08a | mac: gutter thêm ghi chú trên DiffView + nút "Gửi cho agent" điền composer (O10) | M | mac | mac | 08.P7.17, 08.P7.5, 08.P7.7 | G7 | - |

## P8 (15 WP, cổng G8)

| id | spec | tên | cỡ | máy | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|---|
| WP-08.P8.1 | SPEC-08b | Prefs + logic agent_tools trong core-vm | L | any | ? | 02.5, 02.6 | G8 | - |
| WP-08.P8.2 | SPEC-08b | core-vm palette, prompts, chat, secret, deepseek gate | M | any | ? | 02.12, 02.15 | G8 | - |
| WP-08.P8.3 | SPEC-08b | Type hoá kênh P8 trong ui-api | M | any | ? | 02.17a | G8 | - |
| WP-08.P8.4 | SPEC-08b | Palette | L | any | ? | 08.P8.2, 04.9, 04.10, 04.11 | G8 | - |
| WP-08.P8.5 | SPEC-08b | Prompts: settings, editor, picker, ; | M | any | ? | 08.P8.2, 08.P8.3, 08.P8.4 | G8 | - |
| WP-08.P8.6 | SPEC-08b | Turn review, turn card, commit footer | L | any | ? | 08.P8.1, 08.P7.4, 08.P7.5 | G8 | - |
| WP-08.P8.7 | SPEC-08b | Queue, attachments, notes | M | any | ? | 08.P8.1, 08.P8.5 | G8 | - |
| WP-08.P8.8 | SPEC-08b | Context meter + sources, perm advisor, plan board | M | any | ? | 08.P8.1, 08.P8.3, 04.9, 04.10 | G8 | - |
| WP-08.P8.9 | SPEC-08b | Handoff, compact, session tools, filter, clash, overlap, limit resume | L | any | ? | 08.P8.1, 08.P5.11, 08.P5.14 | G8 | - |
| WP-08.P8.10 | SPEC-08b | Chat view, dialog, markdown, export | L | any | ? | 08.P8.2, 08.P8.3, 04.9, 04.10 | G8 | - |
| WP-08.P8.11 | SPEC-08b | SecretGuard, DeepSeek page (AgentChoice đã chuyển P5, WP-08.P5.10 / P5.13 của SPEC-08a) | M | any | ? | 08.P8.2, 08.P8.3, 08.P7.8, 08.P7.9 | G8 | - |
| WP-08.P8.12 | SPEC-08b | Nghiệm thu G8 | M | any | ? | 08.P8.1, 08.P8.2, 08.P8.3, 08.P8.4, 08.P8.5, 08.P8.6, 08.P8.7, 08.P8.8, 08.P8.9, 08.P8.10, 08.P8.11 | G8 | - |
| WP-08.P8.13 | SPEC-08b | Rust chung: chế độ chat view của cùng session + composer model (O7) | M | any | ? | 08.P8.2, 08.P8.3 | G8 | - |
| WP-08.P8.14 | SPEC-08b | Chat view + composer dưới + phím chuyển terminal / chat (O7) | L | any | ? | 08.P8.13, 08.P8.10, 04.11 | G8 | - |
| WP-08.P8.15 | SPEC-08b | Jump palette Ctrl+J nhảy session / worktree, tách khỏi Ctrl+K (O9) | M | any | ? | 08.P8.2, 08.P8.4, 04.11 | G8 | - |

## P9 (11 WP, cổng G9)

| id | spec | tên | cỡ | máy | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|---|
| WP-02.17c | SPEC-02 | Type hoá JIT: run + devices + preview (113 kênh = 111 desk + 2 shell) | L | any | rust | 02.1 | G9 | - |
| WP-08.P9.1 | SPEC-08b | core-vm::run + core-vm::devices + golden | L | any | ? | 02.6 | G9 | - |
| WP-08.P9.2 | SPEC-08b | Type hoá kênh run, devices, preview trong ui-api | L | any | ? | 02.17c | G9 | - |
| WP-08.P9.3 | SPEC-08b | Run pane, bar, log, crash, badge | L | any | ? | 08.P9.1, 08.P9.2, 08.P5.7, 08.P5.12 | G9 | - |
| WP-08.P9.4 | SPEC-08b | Run history, configs, toolchain, SDK, XML preview settings | M | any | ? | 08.P9.3 | G9 | - |
| WP-08.P9.5 | SPEC-08b | Dialog kiểm: env, i18n, strings, release, libs, scripts | L | any | ? | 08.P9.1, 08.P9.2, 08.P6.8, 08.P6.11 | G9 | - |
| WP-08.P9.6 | SPEC-08b | Run shots, APK offer, BuildClean dùng chung nối từ Run (RUN-043 đến RUN-045; DSK-035) | M | any | ? | 08.P9.3, 08.P9.9 | G9 | - |
| WP-08.P9.7b | SPEC-08b | Preview: port native Layout / Drawable / Flutter (C3, duy nhất) | L | any | ? | 08.P9.1, 08.P6.8, 08.P6.11, 04.9, 04.10 | G9 | - |
| WP-08.P9.8 | SPEC-08b | Devices view, row, connect, QR, emulators, menu | L | any | ? | 08.P9.1, 08.P9.2, 04.9, 04.10 | G9 | - |
| WP-08.P9.9 | SPEC-08b | Devices dialogs: files, app data, perf, UI test, capture, APK size | L | any | ? | 08.P9.8, 04.9, 04.10 | G9 | - |
| WP-08.P9.10 | SPEC-08b | Nghiệm thu G9 | M | any | ? | 08.P9.1, 08.P9.2, 08.P9.3, 08.P9.4, 08.P9.5, 08.P9.6, 08.P9.7b, 08.P9.8, 08.P9.9 | G9 | - |

## P10 (23 WP, cổng G10)

| id | spec | tên | cỡ | máy | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|---|
| WP-02.17d | SPEC-02 | Type hoá JIT: telegram + remote + accounts + update (58 kênh = 30 desk + 28 shell) | L | any | rust | 02.1 | G10 | - |
| WP-02.17f | SPEC-02 | Type hoá JIT: kênh desk sót ngoài 17a đến 17e (33 kênh) | M | any | rust | 02.1 | G10 | - |
| WP-08.P10.1 | SPEC-08b | core-vm settings, shortcuts, theme custom / random, accounts, remote, telegram, update, extensions + golden | L | any | ? | 02.5, 02.6, 04.1 | G10 | - |
| WP-08.P10.2 | SPEC-08b | Type hoá kênh P10 trong ui-api (30 desk của WP-02.17d + 33 của WP-02.17f + 28 shell ccm:remote-*) | L | any | ? | 02.17d, 02.17f | G10 | - |
| WP-08.P10.3 | SPEC-08b | Khung Settings, registry, tìm kiếm, flash, khoá trang, Preview forceWeb | M | any | ? | 08.P10.1, 04.8, 04.9 | G10 | - |
| WP-08.P10.4 | SPEC-08b | Pages general, workspace, notify, reminders, about | L | any | ? | 08.P10.3 | G10 | - |
| WP-08.P10.5 | SPEC-08b | Appearance + theme: 7 palette next + 15 theme cũ = 22 theme (4 alias), custom builder, random palette, font | L | any | ? | 08.P10.1, 04.4, 04.9, 04.10 | G10 | - |
| WP-08.P10.6 | SPEC-08b | Integrations, data (backup, agent data, capture), access, bug report, keep awake | L | any | ? | 08.P10.2, 08.P10.3 | G10 | - |
| WP-08.P10.7 | SPEC-08b | Setup checklist, Quick setup, Onboarding tour | M | any | ? | 08.P10.3, 08.P8.12 | G10 | - |
| WP-08.P10.8 | SPEC-08b | Telegram | L | any | ? | 08.P10.1, 08.P10.2 | G10 | - |
| WP-08.P10.9 | SPEC-08b | Remote: settings, wizard, QR, USB | L | any | ? | 08.P10.1, 08.P10.2, 04.9, 04.10 | G10 | - |
| WP-08.P10.10 | SPEC-08b | Remote: relay, push, guard, access log, phone chip, install card, phone settings | L | any | ? | 08.P10.9 | G10 | - |
| WP-08.P10.11 | SPEC-08b | Accounts (chip footer đã làm ở P4, C26) | M | any | ? | 08.P10.1, 08.P10.2, 08.P4.8, 08.P4.13 | G10 | - |
| WP-08.P10.12 | SPEC-08b | Extensions + hooks | L | any | ? | 08.P10.1, 08.P10.2, 04.8, 04.10 | G10 | - |
| WP-08.P10.13 | SPEC-08b | Update, What's new, Tips, Shortcuts dialog + rebind, menu bar mac | M | any | ? | 08.P10.1, 10.6, 10.8, 06.7 | G10 | - |
| WP-08.P10.14 | SPEC-08b | Nghiệm thu G10 | M | any | ? | 08.P10.1, 08.P10.2, 08.P10.3, 08.P10.4, 08.P10.5, 08.P10.6, 08.P10.7, 08.P10.8, 08.P10.9, 08.P10.10, 08.P10.11, 08.P10.12, 08.P10.13 | G10 | - |
| WP-11.1 | SPEC-11 | Client desktop của giao thức remote + kho máy ghép | L | any | ? | 01.7, 02.17d | G10 | - |
| WP-11.2 | SPEC-11 | Ghép: mã / QR phía máy được điều khiển, role theo máy ghép, thu hồi | M | any | ? | 11.1, 08.P10.9, 08.P10.10 | G10 | - |
| WP-11.3 | SPEC-11 | Model machines trong core-vm: nút máy trong cây, snapshot đồng bộ, stale | M | any | ? | 11.1, 08.P4.17, 08.P4.23 | G10 | - |
| WP-11.4 | SPEC-11 | Hành động chéo máy theo role: mở / đóng pane, gõ, git, file | L | any | ? | 11.1, 11.2, 11.3 | G10 | - |
| WP-11.5 | SPEC-11 | Win: dialog ghép, hàng máy trong cây, role chip, xem pane máy ghép | L | win | win | 11.3, 11.4, 08.P4.18, 08.P10.10 | G10 | - |
| WP-11.6 | SPEC-11 | mac: dialog ghép, hàng máy trong cây, role chip, xem pane máy ghép | L | mac | mac | 11.3, 11.4, 08.P4.19, 08.P10.10 | G10 | - |
| WP-11.7 | SPEC-11 | Nghiệm thu ghép desktop: 2 instance, role, bảo mật, mất mạng | M | any | ? | 11.5, 11.6, 08.P10.14 | G10 | - |

## P11 (13 WP, cổng G11)

| id | spec | tên | cỡ | máy | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|---|
| WP-02.17e | SPEC-02 | Type hoá JIT: disk + agent data (66 kênh = 15 desk + 51 shell) | L | any | rust | 02.1 | G11 | - |
| WP-08.P11.1 | SPEC-08b | core-vm disk, history, quota, resources + golden | L | any | ? | 02.6, 02.10, 08.P4.4 | G11 | - |
| WP-08.P11.2 | SPEC-08b | Type hoá 66 kênh disk + agent data (15 desk + 51 shell) | L | any | ? | 02.17e | G11 | - |
| WP-08.P11.3 | SPEC-08b | Disk lõi: tree, scan bar, search, results, actions, history, badge | L | any | ? | 08.P11.1, 08.P11.2, 04.9, 04.10 | G11 | - |
| WP-08.P11.4 | SPEC-08b | Disk clean + one-tap (BuildClean dùng bản của WP-08.P9.6) | L | any | ? | 08.P11.3, 08.P9.6 | G11 | - |
| WP-08.P11.5 | SPEC-08b | Disk organize + dupes + move | L | any | ? | 08.P11.3 | G11 | - |
| WP-08.P11.6 | SPEC-08b | Disk apps + leftovers + RAM | M | any | ? | 08.P11.3 | G11 | - |
| WP-08.P11.7 | SPEC-08b | Treemap / sunburst port native (C9) | M | any | ? | 08.P11.3 | G11 | - |
| WP-08.P11.8 | SPEC-08b | Usage | L | any | ? | 08.P11.1, 04.9, 04.10 | G11 | - |
| WP-08.P11.9 | SPEC-08b | History + Recap | L | any | ? | 08.P11.1, 04.9, 04.10 | G11 | - |
| WP-08.P11.10 | SPEC-08b | Resources, DevTools, Diagnostics, PortConflictBar | M | any | ? | 08.P11.1, 08.P11.2 | G11 | - |
| WP-08.P11.11 | SPEC-08b | Quota forecast | S | any | ? | 08.P11.1, 08.P4.8, 08.P4.13 | G11 | - |
| WP-08.P11.12 | SPEC-08b | Nghiệm thu G11 và soak tổng | M | any | ? | 08.P11.1, 08.P11.2, 08.P11.3, 08.P11.4, 08.P11.5, 08.P11.6, 08.P11.7, 08.P11.8, 08.P11.9, 08.P11.10, 08.P11.11, 09.8b | G11 | - |

## P12 (3 WP, cổng G12)

| id | spec | tên | cỡ | máy | nền tảng | phụ thuộc | cổng | thiếu |
|---|---|---|---|---|---|---|---|---|
| WP-07.14 | SPEC-07 | Gỡ fallback | M | any | ? | 07.13 | G12 | - |
| WP-09.15 | SPEC-09 | Cổng G12 | M | any | both | 09.8b, 09.11, 09.14, 09.16, 09.17 | G12 | - |
| WP-10.12 | SPEC-10 | Cắt Tauri | L | both | both | 07.14 | G12 | - |

## Thống kê

- Mỗi phase: P0: 12; P1: 28; P2: 25; P3: 59; P4.0: 6; P4: 31; P5: 33; P6: 16; P7: 21; P8: 15; P9: 11; P10: 23; P11: 13; P12: 3
- Mỗi spec: SPEC-01: 23; SPEC-02: 28; SPEC-03: 19; SPEC-04: 16; SPEC-05: 11; SPEC-06: 17; SPEC-07: 14; SPEC-08a: 75; SPEC-08b: 51; SPEC-09: 21; SPEC-10: 14; SPEC-11: 7
- Mỗi cỡ: M: 168; S: 32; L: 92; (trống): 4
- Mỗi nền tảng: win: 43; mac: 48; both: 20; tool: 18; rust: 60; (trống): 107
- Mỗi máy: win: 43; mac: 48; any: 192; both: 13

## Đường găng

Trọng số S=1, M=2, L=4 (thiếu cỡ tính 2). Tính trên đồ thị phụ thuộc đã bỏ cạnh tạo vòng.

- Tới G5 (phase P0 đến P5): 25 WP, tổng trọng số 59
  01.0(S,P1) -> 01.1(M,P1) -> 01.2(M,P1) -> 01.3(S,P1) -> 01.4(M,P1) -> 01.5(M,P1) -> 01.6(L,P1) -> 01.7(L,P1) -> 01.11(M,P1) -> 01.13(M,P1) -> 01.14a(S,P1) -> 02.0f(M,P2) -> 06.0(M,P3) -> 06.1(M,P3) -> 07.3(L,P3) -> 07.4(M,P3) -> 07.5(M,P3) -> 05.9(L,P3) -> 05.11(M,P3) -> 07.9(M,P3) -> 07.10(L,P5) -> 08.P5.15(L,P5) -> 08.P5.17(M,P5) -> 08.P5.18(M,P5) -> 10.11(M,P5)
- Tới G12 (toàn bộ): 33 WP, tổng trọng số 83
  01.0(S,P1) -> 01.1(M,P1) -> 01.2(M,P1) -> 01.3(S,P1) -> 01.4(M,P1) -> 01.5(M,P1) -> 01.6(L,P1) -> 01.7(L,P1) -> 01.11(M,P1) -> 01.13(M,P1) -> 01.14a(S,P1) -> 02.0f(M,P2) -> 06.0(M,P3) -> 06.1(M,P3) -> 07.3(L,P3) -> 07.4(M,P3) -> 07.5(M,P3) -> 05.9(L,P3) -> 05.11(M,P3) -> 07.9(M,P3) -> 07.10(L,P5) -> 08.P5.15(L,P5) -> 08.P5.17(M,P5) -> 08.P5.18(M,P5) -> 08.P6.1(M,P6) -> 08.P6.2(M,P6) -> 08.P6.6(L,P6) -> 08.P6.7(M,P6) -> 08.P6.8(L,P6) -> 08.P6.9(L,P6) -> 08.P6.13(M,P6) -> 07.14(M,P12) -> 10.12(L,P12)

## Lỗi cần sửa

Tổng 0: không có.
