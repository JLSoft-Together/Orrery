# R3-applied-A: áp RESOLUTIONS-R3 cho PLAN, DECISIONS, SPEC-00 đến SPEC-04

09/12/2026. Phạm vi: `PLAN-native-ui.md`, `DECISIONS.md`, `SPEC-00-architecture.md`, `SPEC-01-host-core.md`, `SPEC-02-ui-api-core-vm.md`, `SPEC-03-terminal.md`, `SPEC-04-design-system.md`, `scripts/wp-index.mjs`. Kết quả `node scripts/wp-index.mjs --quiet`: 269 WP, **0 lỗi** (sau khi các agent khác sửa xong phần của họ).

## Bảng áp

| Mục | Đã sửa | File |
|---|---|---|
| Z1 | Thêm **WP-01.S8** (P0, `spikes/native/s8-pty-keep/`, 5 bước theo R3-01, xong khi `REPORT.md` đủ 4 điều kiện S8 + chủ nhân duyệt); WP-01.17 phụ thuộc `01.S8`; PLAN mục 4, 5 và SPEC-00 mục 2.4 trỏ WP-01.S8 | SPEC-01, PLAN, SPEC-00 |
| Z2 | Mọi WP của 4 spec có cột "xong khi (agent / cổng)" dạng **Agent:** lệnh tự chạy / **Cổng:** phần chạy ở cổng; đầu mỗi bảng ghi luật `agentBuild` (mặc định cho phép riêng dự án), không chạy test nặng ngoài lệnh trong WP, không build bản phát hành. PLAN mục 4 ghi luật chung | SPEC-01 đến 04, PLAN |
| Z3 | `WorkspaceService` một chủ WP-01.14, thư mục `apps/core/crates/host-core/src/workspace/` (`mod.rs`, `page.rs`, `routed.rs`, `service/`), sửa đường dẫn ở SPEC-00 1.1 / 1.2, SPEC-01 3.4 / 5.3, SPEC-02 B5; `PageWorkspace` dời vào `host-core` (app native dùng chung); thêm **WP-01.18** (P5) bật bên thực thi 38 action. Workspace model một chủ WP-02.11 (+ 02.20). S1 / S2 / S3 một chủ ở SPEC-03, tên thư mục chuẩn. Theme runtime một chủ WP-04.2 (WP-02.15 chỉ còn `secret_mask` + `fold`). `core-syntax` một chủ WP-04.13. WP-03.13 chỉ còn phần riêng terminal, soak trỏ WP-09.8b | SPEC-00 đến 04, PLAN |
| Z4 | Bảng WP SPEC-01, 02, 03 viết lại theo cột chuẩn `id | phase | máy | tên | file chạm | bước | test | xong khi (agent / cổng) | phụ thuộc | size`; SPEC-04 mục 7 đổi từ danh sách sang bảng; bỏ dòng trống giữa bảng (SPEC-01, SPEC-02); WP-02.17a đến e tách 5 hàng; ô phụ thuộc chỉ còn id WP. Kiểm số cột bằng script: 0 hàng lệch | SPEC-01 đến 04, PLAN mục 4 |
| Z5 | DECISIONS áp R2A-24 + R3-12: thêm cột "Sửa sau review"; V1-1 pin cặp gpui-kit 0.13.0 + `gpui-pre =0.3.16` (câu `gpui`); C3 thành 7 palette next + 15 theme cũ = 22 + 4 alias (câu `themes`, `legacyShape`); C12 câu `switch`, `previewAfter`; C15 X7, Y9 câu `ram`; thêm dấu chờ cho V1-3, V1-4, C1, C8, C13, C16, C17. SPEC-00 bỏ "rev GPUI" (R3-18) | DECISIONS, SPEC-00 |
| Z6 | WP-01.15 trong lịch sử SPEC-01 đổi lời; tham chiếu WP-08.P4.0a bỏ khỏi SPEC-01; vòng WP-02.21 ↔ WP-04.13: 04.13 là chủ, bỏ cạnh 04.13 → 02.21 (widget minimap nhận `MinimapRow`); WP-01.14a dời về cuối P1 nên hết phụ thuộc ngược của WP-02.0f; WP-02.6 xếp P2 | SPEC-01, 02, 04, PLAN |
| Z7 | PLAN mục 6: `node scripts/gate.mjs G<n> --os win|mac [--part fast|night|manual]`, `docs/qa/native/gates.json`, kết quả `docs/qa/native/gates/G<n>-<os>-<yyyymmdd>.md` + `.json`, bảng ai chạy / máy theo phần; G0 lưu tổng hợp; mẫu checklist ở `.planning/native-ui/qa/`, kết quả ở file cổng (R3-20) | PLAN |
| Z9 | WP dưới 8 thuộc file này: 03.S1 (thư mục, phụ thuộc WP-05.0, công cụ đo + file CSV), 03.S2 (phụ thuộc "không", tự dựng `ffi-swift`, file `.trace` tên cố định). Đề xuất khác của R3 cho WP thuộc file này cũng áp: 01.V (ghi kết quả kiểm commit `41545980`: bước 1, 2, 5 có; bước 3, 4 chưa), 01.0, 01.7 (`scripts/jin-scripts.json`), 01.17, 02.5, 02.6 (spike fail thì dừng), 02.7 (nguồn 24 case), 02.10, 02.14, 03.2 (4 test đặt tên), 03.S3, 04.1 (`tokens-verify.mjs --cdp`), 03.10W-a, 03.10M-a, 04.9 / 04.10 thêm bước | SPEC-01 đến 04 |
| Z10 | PLAN mục 11 thành 34 câu, thêm 31 `agentBuild`, 32 `snapshotApprove`, 33 `buildCleanPhase`, 34 `gateSplit` (đề xuất mặc định lấy từ mảng `const Q` của trang r3) | PLAN |
| Z8 (phần cây) | SPEC-00 1.1 thêm `apps/web-host`, `apps/e2e-native`, `docs/qa/native/`, `docs/perf/native/`, `.planning/native-ui/qa/`, bảng thư mục spike `s0-pin` đến `s8-pty-keep` kèm WP chủ (R3-10) | SPEC-00 |

## Script

`scripts/wp-index.mjs`: nhận header bảng `id` (ngoài `WP`), đọc cột `phase` (thắng `PHASE_OVERRIDES`), cột `máy` (`win` / `mac` / `any`, ghi trường `machine` vào `wp.json` và cột `máy` ở `WP-INDEX.md`), cột `tên`, `size`, `xong khi` không phân biệt hoa thường; bảng không có cột tên / file chạm bị bỏ qua. Không comment.

## Cần main đồng bộ

- Id mới: **WP-01.S8** (P0), **WP-01.18** (P5). Spec khác trỏ `WorkspaceService` phần P5 nên trỏ WP-01.18; phần code trỏ WP-01.14.
- WP-02.15 chỉ còn `secret_mask` + `fold`; ai cần theme runtime trỏ WP-04.2.
- WP-01.14a phase P1 (cuối P1); WP-02.6 phase P2; WP-03.9, 03.11 phase P3.
- WP-03.13 phụ thuộc WP-09.8b (tên do agent SPEC-09 đặt theo Z6). PLAN mục 4 P0 trỏ WP-09.8a, 09.9.
- WP 2 nửa trong SPEC-04 (04.3, 04.4, 04.5, 04.7, 04.11, 04.12, 04.13) để máy `any`, bước ghi "Nửa win" / "Nửa mac": `EXECUTION.md` nên ghi luật giao 2 agent cùng id.

## Không áp

- Z5 phần 08a, 08b, SPEC-09, SPEC-06; Z6 phần SPEC-05 / 06 / 08a / 08b / 09 / 10; Z7 phần WP trong SPEC-09; Z8 `EXECUTION.md`: thuộc agent khác.
