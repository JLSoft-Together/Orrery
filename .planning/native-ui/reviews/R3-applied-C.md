# R3 applied C: SPEC-08a, SPEC-08b, SPEC-09

09/12/2026. Áp RESOLUTIONS-R3 Z2 đến Z10 cho 3 file. `node scripts/wp-index.mjs --quiet`: không còn lỗi thuộc 3 file (còn 1 lỗi của SPEC-01: `SPEC-01-host-core.md:686` nhắc `WP-01.15`).

| Z | Đã làm |
|---|---|
| Z2 | 9 bảng WP (4 ở 08a, 4 ở 08b, 1 ở SPEC-09): "xong khi" tách `Agent tự kiểm` / `Cổng kiểm`; dòng quy ước đầu bảng; **[chờ chủ nhân: agentBuild]** (SPEC-09 9.3 thay luật cũ) |
| Z3 | 08.P5.1 = WP-02.11 + 02.20 (hàng trỏ); 08.P5.5 trỏ WP-01.14 (`host-core/src/workspace/`), chỉ còn `ui-api` + test MCP; 08.P5.18 chỉ chạy WP-09.8b; WP-09.8 tách 09.8a (P0 baseline, sampler, soak 1 giờ) và 09.8b (P5, soak 8 giờ 2 lượt Q / R) |
| Z4 | Mọi bảng đủ cột `id, phase, máy, tên, file chạm, bước, test, xong khi, phụ thuộc, size`; SPEC-09 có cột test; phụ thuộc chỉ còn id WP (map "P3 Kit" sang WP-04.8 / 04.9 / 04.10, "SPEC-05 khung" sang WP-05.x, ...) |
| Z5 | D1 đến D25 (08a 4 chỗ, SPEC-09 2 chỗ); WP-01.15 thành 01.15a / 01.15b; SVC-004 gắn D23, SVC-007 gắn D24, SVC-020 gắn D25; 08.P5.18, 08.P11.12 theo G5 / G11; "8 palette" thành 7 palette next + 15 theme cũ = 22 + 4 alias; `bridgeAgent` thành `e2eAgent`; SPEC-09 4.5 tên build QA + lưu ý `compile_error!`; cột `applies_embed` WP-09.0 |
| Z6 | WP-08.P4.0a bỏ; WP-08.P4.6 thiếu test / xong khi do dấu backtick lẻ trong ô bước làm gãy hàng (sửa); WP-08.P9.6 không chờ P11 (BuildClean dùng chung dời lên P9.6, `buildCleanPhase`); 08.P7.16, 08.P8.9, 08.P10.6 bỏ phụ thuộc lùi phase (ghi chú thay thế); WP-09.8a không phụ thuộc 09.3 / 03.13 |
| Z7 | WP-09.17 (`scripts/gate.mjs`, `docs/qa/native/gates.json`, `docs/qa/native/gates/<G>-<ngày>.md`); SPEC-09 mục 7.6 bảng G0 đến G12: ai chạy, máy, lệnh, ngưỡng, nơi lưu |
| Z9 | 08.P4.2, P4.4, P5.1, P5.5, P5.18, P7.3, P7.12, P8.8, P9.6, P10.14, P11.12; 09.0, 09.4, 09.8a / b, 09.9, 09.16 |
| Z10 | `buildCleanPhase` (08.P9.6, P11.4, RUN-045), `snapshotApprove`, `gateSplit`, `agentBuild`, `preview` (08.P9.7a / 7b) đánh dấu **[chờ chủ nhân]** |

Để main biết: SPEC-05 05.14 và SPEC-06 06.17 (đo lần đầu ở P3) nên trỏ WP-09.8a; SPEC-03 03.13 trỏ WP-09.8b. WP-09.17 phase P0 (gate.mjs dùng từ G0).
