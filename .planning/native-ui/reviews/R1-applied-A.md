# R1 applied, agent A (PLAN, SPEC-00 đến SPEC-04)

Ngày 09/12/2026. Chuẩn: `RESOLUTIONS-R1.md`. Phạm vi file: `PLAN-native-ui.md`, `SPEC-00-architecture.md`, `SPEC-01-host-core.md`, `SPEC-02-ui-api-core-vm.md`, `SPEC-03-terminal.md`, `SPEC-04-design-system.md`. "Ngoài phạm vi" = finding chỉ chạm file của agent B (SPEC-05, 06, 07, 10) hoặc C (SPEC-08a, 08b, 09); file của A đã viết theo RESOLUTIONS nên khớp khi B / C sửa.

## 1. Dòng RESOLUTIONS

| X | Kết quả | File + mục |
|---|---|---|
| X1 | Áp | PLAN mục 1, 2, 5 (S8), 6 (G1, G5), 8, 11; SPEC-00 A4, 2.4, 5.2, 6, 8, 9, 12, 13; SPEC-01 mục 1, WP-01.17; SPEC-03 2.2, WP-03.2, 8 |
| X2 | Áp | SPEC-00 A1, A5, A11, A13, 1.1, 1.2, 2.3, 3.1 (bảng chuẩn), 3.2; SPEC-02 D4, D8, B1, B3, B4, B6, B7, WP-02.7, 02.14, 02.15; SPEC-03 2.6, 3.7, WP-03.5, 03.11; SPEC-04 đầu file, 1.6 đến 1.8, 4.2, 4.6, WP-04.2, 04.3, 04.6, 04.7; PLAN mục 2 |
| X3 | Áp | SPEC-01 mục 13 (22 dịch vụ D1 đến D22, chủ module, nhóm, phase, test), WP-01.14 đến 01.16; SPEC-02 B1b, WP-02.18; PLAN mục 2, 3, 4 (P4.0), 6 (G4); SPEC-00 F9 |
| X4 | Áp | SPEC-00 A12, F4, 9, 10; SPEC-01 4.1 (`UiEffects`), 5.3 (`WorkspaceService`, `RoutedWorkspace`), 6; SPEC-02 B5; PLAN mục 2 |
| X5 (phần prefs) | Áp | SPEC-02 D6, C3; SPEC-00 2.5; PLAN mục 2, 3, 8 |
| X6 | Nhắc (thuộc SPEC-07, 08a) | PLAN mục 3, P4 |
| X7 | Áp | PLAN mục 1 (định nghĩa + ngưỡng chờ chủ nhân), 11; SPEC-03 2.3, 3.8, 4.6 (pane mac 20 MiB, trỏ SPEC-09) |
| X8 | Áp | PLAN mục 4 (P0 baseline + sampler + mốc E2E, P3 chỉ chờ WP cần), 5 (spike tự đủ), 8; SPEC-02 thứ tự WP; SPEC-03 WP-03.S3 |
| X9 | Nhắc | PLAN mục 5 S5, G0 |
| X10, X11 | Nhắc (thuộc SPEC-10) | PLAN mục 3, G12 |
| X12 | Áp | SPEC-01 WP-01.V, mục 1, 3.1, 9, 10; SPEC-00 9; PLAN mục 4 (P1), 6 (G1), 8 |
| X13 | Áp | PLAN mục 6 (G1, G3, G4 đến G11), 7 (L4); SPEC-04 WP-04.8 |
| X14 | Áp | SPEC-02 D7, D1 đến D4, WP-02.6; PLAN mục 6 (G2), 7 (L1) |
| X15 | Áp | SPEC-02 C3 (flush, 4 MB, `rev`), C4, C5, C6 (190 key, kill -9); SPEC-00 5.2; PLAN G1, mục 8 |
| X16 | Nhắc | PLAN mục 7 (L5), 11 |
| X17 | Áp | SPEC-00 A3, 1.1; SPEC-03 WP-03.10M-a / b; SPEC-04 đầu file, WP-04.4 |
| X19 | Áp | SPEC-02 B1b (module P4.0 đến P7), WP-02.19 đến 02.22; SPEC-04 mục 5 (code editor, minimap, code view ảo), WP-04.13; SPEC-00 A1, 1.1, 1.2, 3.1 (`core-syntax`) |
| X20 | Áp phần chạm file A | SPEC-03 F28, 2.2, 2.5 (`PaneOverview`); SPEC-02 B1b |
| X21 | Chỉ ghi chú | PLAN mục 5, 8, 11 |
| X22 | Áp | SPEC-02 C3, Q4 |
| X23 | Áp | SPEC-01 mục 13 (D10 đến D19), SPEC-02 B1b (`derive::remote_summary` P4.0), PLAN mục 2, 4 |
| X25 (phần SPEC-01) | Áp | SPEC-01 5.1 (27 chuỗi), mục 13 D22 (chip workflow); thêm SPEC-04 ZoomHud, chủ namespace i18n; SPEC-02 `derive::status` |
| X26 | Áp | PLAN (404 kênh, 190 key, Settings 10 trang, 131 E2E / 58 tên, 22 + 4 alias); SPEC-01 (25 tool, 38 action); SPEC-02 B7, WP-02.15; SPEC-03 3.7, WP-03.11; SPEC-04 mục 0, 1.8, 5, WP-04.1 đến 04.3, Q1 |
| X18, X24 | Ngoài phạm vi | SPEC-07, SPEC-08b, SPEC-09 |

## 2. R1A (kiến trúc)

| ID | Kết quả | File + mục / lý do |
|---|---|---|
| R1A-01 | Áp | X1 (như trên); tiến trình giám sát tự mở lại app: ghi câu hỏi mở SPEC-00 mục 13 câu 7 |
| R1A-02 | Áp | X2 |
| R1A-03 | Áp | X3, SPEC-01 mục 13; không dùng webview ẩn theo X23 |
| R1A-04 | Áp | X4 |
| R1A-05 | Áp phần prefs | SPEC-02 C3, D6; phần pool / LRU / `save_all` mọi slot thuộc SPEC-07 (SPEC-01 5.3 đã ghi `save_all_editors` hỏi mọi slot) |
| R1A-06 | Nhắc | PLAN mục 3, P4; bảng cấu hình màn từng phase thuộc SPEC-07 |
| R1A-07 | Áp | X7 |
| R1A-08 | Áp | X8; ước lượng tuần cho P3 / P5: **không áp** số tuần (chưa có số đo spike, đoán sẽ sai), thay bằng ghi "chốt sau G0" ở PLAN mục 4 |
| R1A-09 | Áp | PLAN S5 (đo (a) và (c), ngưỡng Ctrl+K < 50 ms), G0 |
| R1A-10 | Áp phần file A | SPEC-00 mục 10 (test id theo SPEC-09), A1 (crate E2E ngoài `host-core`), 3.1; giao thức / thư mục thuộc SPEC-05, 06, 09 |
| R1A-11 | Áp phần file A | SPEC-00 mục 8 (cờ E2E thống nhất theo SPEC-09 / 10); khoá instance thuộc SPEC-10 |
| R1A-12 | Không áp | Quyết định sản phẩm, đã có trong PROGRESS câu (i); nhắc ở PLAN mục 11 |
| R1A-13 | Áp | SPEC-00 A1, 1.1, 1.2, 3.1 (`core-prefs`, `term-proto`, crate E2E, thư mục mới); PLAN mục 2 |
| R1A-14 | Áp | SPEC-00 mục 9 (`web_boot` ngoại lệ có tên) |
| R1A-15 | Áp | SPEC-00 2.3; SPEC-02 D4, B4 (`ArcSwap<VmSnapshot>`), B8 |
| R1A-16 | Áp | SPEC-00 T4, 5.2; SPEC-01 WP-01.10 |
| R1A-17 | Áp | X19: `core-syntax` + `core-vm::editor` + WP-04.13; không lập crate `editor-core` riêng vì SPEC-08a đã đặt logic editor ở `core-vm::editor` |
| R1A-18 | Áp | SPEC-03 4.5, 2.6, WP-03.10M-b |
| R1A-19 | Nhắc | PLAN mục 8 (vendor / mirror); chi tiết thuộc SPEC-05 |
| R1A-20 | Áp | SPEC-01 4.2; SPEC-02 C3, C6 |
| R1A-21 | Nhắc | PLAN mục 8; chi tiết thuộc SPEC-10 |
| R1A-22 | Áp | SPEC-01 5.1 (bảng 12 tool), mục 13 D16; `run.*` chuyển ở P4.0 theo X3 (review đề xuất P2, RESOLUTIONS chốt P4.0) |
| R1A-23 | Áp | SPEC-01 mục 13 D17; SPEC-02 B1b, D4, WP-02.18 |
| R1A-24 | Áp | PLAN mục 3, 11 (chờ chủ nhân); không sửa DECISIONS (ngoài phạm vi) |
| R1A-25 | Áp | SPEC-00 T7, 12 |
| R1A-26 | Áp | SPEC-02 B4 (`Frame` nguồn duy nhất) |
| R1A-27 | Ngoài phạm vi | SPEC-05 |
| R1A-28 | Áp | SPEC-00 2.3, 12; SPEC-01 WP-01.12 |
| R1A-29 | Áp | SPEC-04 mục 5 quy tắc API |
| R1A-30 | Áp | SPEC-00 mục 9 |
| R1A-31 | Áp | SPEC-01 4.1, 4.2 (`font_installed`, `window_focused`, `tray_state` kiểu kéo); SPEC-04 2.5 |
| R1A-32, R1A-33, R1A-35 | Ngoài phạm vi | SPEC-05, 06, 10 |
| R1A-34 | Áp | SPEC-03 4.2 |
| R1A-36 | Áp | X17 |

## 3. R1B (test, dữ liệu, phát hành)

| ID | Kết quả | File + mục / lý do |
|---|---|---|
| R1B-01 | Áp | X12, SPEC-01 WP-01.V; test máy thật thuộc SPEC-09 / 10 |
| R1B-02 | Áp | X1 |
| R1B-03 | Nhắc | PLAN mục 3; thiết kế thuộc SPEC-10 |
| R1B-04 | Áp | SPEC-01 5.1, 5.3 (`RoutedWorkspace`, `workspace_routing_matrix`, ghim trang), mục 13; PLAN G3 đến G11 (`qa-remote`, `mcp-tools-matrix`) |
| R1B-05 | Nhắc | PLAN mục 3, G12 (X11); chi tiết SPEC-10 |
| R1B-06 | Áp | X7 |
| R1B-07 | Áp | X13; WP-09.0 và `e2e-coverage` thuộc SPEC-09 |
| R1B-08 | Áp | X14, SPEC-02 D (spy, `env`, 2 tầng, collation, `sourceHash`) |
| R1B-09 | Áp | X15 |
| R1B-10 | Nhắc | PLAN mục 7 (X16); runner thuộc SPEC-09 |
| R1B-11, 12, 13, 20, 21, 24, 25, 30 | Ngoài phạm vi | SPEC-05, 06, 10 |
| R1B-14 | Áp | SPEC-02 B3, B8; SPEC-00 2.3; tách QA-MON-11 thuộc SPEC-09 |
| R1B-15 | Áp phần file A | SPEC-00 5.2, 6 (panic hook flush prefs, crash file); E2E `app crash` thuộc SPEC-09 |
| R1B-16 | Áp | SPEC-03 S3 mục 5, 8; lệnh bridge `ime.replay` thuộc SPEC-09 |
| R1B-17, 18, 22, 23, 26, 27, 29, 31, 32 | Ngoài phạm vi | SPEC-05, 09 |
| R1B-19 | Áp | SPEC-04 mục 0 (danh sách id), 4.4 (mục 8 `i18n-no-raw-keys`) |
| R1B-28 | Áp | SPEC-02 C6 |

## 4. R1C (độ phủ)

| ID | Kết quả | File + mục / lý do |
|---|---|---|
| S1 | Áp | X3, SPEC-01 mục 13 |
| S2 | Áp | SPEC-01 5.1 (`ws.get/snapshot/patch`), mục 13 D17; SPEC-02 B1b |
| S3 | Áp | SPEC-02 `derive::status`; SPEC-01 mục 13 D22; dòng parity thuộc SPEC-08a |
| S4 | Ngoài phạm vi | SPEC-08b |
| S5 | Áp | SPEC-01 mục 13 D10; SPEC-02 B1b; dòng NTF thuộc SPEC-08a |
| S6 | Áp | SPEC-01 5.1 (27 chuỗi) + test inventory WP-01.0 |
| S7 | Ngoài phạm vi | SPEC-07, 08a |
| S8 | Áp | SPEC-04 3.4, mục 5 |
| S9 | Ngoài phạm vi | SPEC-08a |
| S10 | Áp | SPEC-04 4.4 mục 7 |
| T1 | Ngoài phạm vi | SPEC-08b, 09 (X24) |
| T2 | Áp | SPEC-02 B1b (`remote_summary` P4.0) |
| T3, T4 | Áp | SPEC-01 mục 13 D19 (Telegram inbound P4.0 / P5), D11 (nhắc báo lỗi P4.0) |
| T5 | Áp | SPEC-01 mục 13 D8 (CI toast chuyển Rust ở P4.0, không giữ webview tới P7 vì `embed=app` bỏ ở P5) |
| T6 | Áp | SPEC-02 C6 (fixture có 4 key `agent-tools`) |
| T7 | Ngoài phạm vi | SPEC-09 |
| T8 | Áp | X26 |

## 5. Mâu thuẫn / điểm cần agent B, C khớp

1. `host-core` phụ thuộc `core-vm` (một chiều) để pump và `WorkspaceService` gọi hàm thuần; R1A-02 gợi ý runtime monitor ở `ui-api`, RESOLUTIONS X2 chốt `host-core`: file A theo X2.
2. `WinWorkspace` / `MacWorkspace` bỏ; SPEC-05 / 06 cần đổi sang `WinEffects` / `MacEffects` cài `UiEffects` (SPEC-01 4.1) và callback `UiEffectsCallback` thay `WorkspaceCallback` (SPEC-00 1.2).
3. `ffi-swift` chỉ gọi `host-core::facade` (gồm `web_boot`); SPEC-06 bảng FFI cần trỏ façade này.
4. Trường `Frame` / `FrameDto` chốt ở SPEC-02 B4; SPEC-05 / 06 dùng đúng tên.
5. Tên WP SPEC-09 file A đã tham chiếu: WP-09.0 (mốc E2E 4.1), `mcp-tools-matrix`, `qa-remote` mọi cổng từ G4, `ime.replay`, `i18n-no-raw-keys`, `app crash`. Nếu agent C đặt tên khác thì cần sửa lại tham chiếu.
6. Cờ tắt composable trong webview đặt tên tạm `__ccmShell.native.<service>` (SPEC-01 mục 13); SPEC-07 có thể chốt tên khác.
