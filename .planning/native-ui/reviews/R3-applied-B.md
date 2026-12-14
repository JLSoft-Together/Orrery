# R3 đã áp: agent B (SPEC-05, SPEC-06, SPEC-07, SPEC-10)

Ngày 09/12/2026. Theo `RESOLUTIONS-R3.md` (Z1 đến Z10), `R3-readiness.md`, mục "Lỗi cần sửa" của `WP-INDEX.md`. Chỉ sửa 4 spec trên, không đụng file khác (trừ file này).

## Đã áp

| Mục | SPEC-05 | SPEC-06 | SPEC-07 | SPEC-10 |
|---|---|---|---|---|
| Z1 S8 | mục 4.7a, R11, WP-05.3 trỏ WP-01.S8 / 01.17 | WP-06.6 phụ thuộc WP-01.S8 + WP-01.17; R3a; đầu file | | |
| Z2 xong khi 2 dòng | mọi WP | mọi WP | mọi WP | mọi WP (ghi người chạy cổng) |
| Z3 một chủ | 05.2 thành hàng trỏ (S1 → WP-03.S1, S5 → WP-07.0); mục 9.1, 9.4 ghi chủ; 05.14 → WP-09.8b | 06.S5 → WP-07.0, 06.S2 → WP-03.S2; mục 7.1, 7.4 ghi chủ; 06.17 → WP-09.8b | WP-07.0 chủ S5 Win + mac, REPORT ở `spikes/native/s5-webview/REPORT.md` | |
| Z4 cột chuẩn | có | có | có (cột Nửa gộp vào `máy`), 07.13 phase P4 | có, 10.13 phase P1 |
| Z5 | "rev pin" → cặp pin WP-05.0 (4 chỗ) | 06.S2 phụ thuộc "không" | "rev GPUI" / "rev pin" → cặp pin WP-05.0 (4 chỗ) | |
| Z6 | WP-03.10W → 03.10W-a / b | WP-03.10M → 03.10M-a / b | | |
| Z9 (dưới 8) | 05.1, 05.2 | 06.S2, 06.4 | 07.0 | 10.12 |
| Thêm (8 đến 10) | 05.3 phụ thuộc | 06.0, 06.3, 06.S6, 06.S7 | 07.2, 07.3 phụ thuộc | |
| R3-08 phụ thuộc chỉ id WP | 05.9, 05.11 | 06.2, 06.7, 06.11, 06.12, 06.14 | 07.9, 07.10, 07.13, 07.14 | 10.4, 10.7, 10.12, 10.13, 10.14 |
| R3-10 tên thư mục spike | `s1-term-win`, `s4-tray-win` | mục 7 bảng tên | `s5-webview/{win,mac}` | |

Việc thêm của main: đường dẫn Windows trong SPEC-07 đổi theo SPEC-05 mục 1.2: `apps/win/src/web/*` → `app/web/*`, `src/router.rs` → `app/router.rs`, `src/overlay/*` → `app/overlay/*`, `src/panes/browser/*` và `web/browser.rs` → `features/browser/*`. SPEC-05 mục 1.2 thêm 2 dòng `app/web/{host,pool,slot,region,bridge,keys,stats}.rs` và `app/overlay/*.rs` (trước đó cây không có chỗ cho WebHost Windows); `EXECUTION.md` cần thêm 2 dòng này nếu liệt kê cây.

## Còn treo, cần main

1. `node scripts/wp-index.mjs`: 0 lỗi thuộc 4 file của agent B (WP-05.14, 06.17 trỏ `WP-09.8b`, SPEC-09 đã định nghĩa). Toàn bộ còn 4 lỗi `missing_ref` ở file khác.
2. Cột `máy` dùng giá trị `win, mac` cho WP 2 nửa (07.0, 07.4, 07.7 đến 07.10, 07.12, 10.1, 10.4, 10.9, 10.11, 10.12): script hiện chỉ nhận `win`, `mac`, `any` nên các WP này có `machine = null`. Đề xuất: script nhận `win, mac` thành `both`, hoặc main chốt tách WP 2 nửa thành 2 hàng.
3. Trùng phạm vi WP-07.10 (Browser pane native) và SPEC-08a WP-08.P5.15 (guest WebHost + toolbar native, handoff, picker): không nằm trong 5 việc của Z3. WP-07.10 tạm giữ phần WebHost (guest, console, chụp, picker), ghi chờ main chốt.
4. SPEC-06 WP-06.12 thu hẹp về list AppKit, Kit macOS thuộc SPEC-04 WP-04.10; WP-05.11 bỏ `ui/kit/*` (Kit Windows thuộc WP-04.8, a11y Kit WP-04.12). SPEC-04 không cần đổi.
5. Câu `agentBuild` vẫn [chờ chủ nhân]; mọi WP viết theo mặc định đề xuất (cho phép build debug / QA + E2E của WP).
