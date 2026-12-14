# S2 terminal macOS (WP-03.S2)

Máy đo: Apple M5, màn 120 Hz, macOS 27.2. SwiftTerm 1.99.6, UniFFI 0.33.0, alacritty_terminal 0.26.0. Ngày 09/12/2026.

Trạng thái: đo xong phần agent. **G0: chờ chủ nhân ghi "duyệt".**

## Đề xuất (chủ nhân duyệt ở G0)

| Việc | Đề xuất | Lý do |
|---|---|---|
| Đường nóng byte output | C ABI | UniFFI `Vec<u8>` 0,025 ms / 64 KiB, C ABI 0,0009 ms (nhanh hơn 28 lần, 3 lần chạy ổn định). Cả hai < 1 ms; SPEC-06 mục 2.5 cho bỏ C ABI khi UniFFI < 0,1 ms, nhưng UniFFI bằng 33% thời gian SwiftTerm parse 64 KiB (0,075 ms) nên giữ C ABI cho output |
| Renderer | CoreGraphics mặc định | RAM 9,9 MiB / pane (Metal 22,9 MiB, vượt max 20 MiB). Metal nhẹ CPU main hơn: 6 pane 1,8 đến 5% so với 11 đến 18%; cuộn 11% so với 28% |
| Đưa byte vào view | feed trực tiếp từ IO thread bằng `TerminalView.feed(byteArray:)` + backpressure `pause_read` theo byte chưa parse | SwiftTerm 1.99 thread-safe, có frame driver riêng |

## SPEC SAI

SPEC-06 mục 2.5 và SPEC-03 mục 4.2 gom `PaneFeed` theo display link (512 KiB / frame, feed trên main):
- gõ phím tới vẽ xong p95 18,3 ms (CG) / 16,3 ms (Metal), vượt 16 ms;
- throughput `cat` bị chặn ở 57 MiB/s (feed trực tiếp 398 MiB/s);
- gõ trong lúc `cat` chạy p95 272 ms;
- pane ẩn thì display link dừng, `PaneFeed` phình không giới hạn: 452 MiB sau 60 s (5 pane ẩn x 1 MB/s).

Đề xuất: feed trực tiếp từ IO thread + `pause_read`. Sửa spec khi chủ nhân duyệt.

## Số đo

6 pane, 5 pane stream 1 MB/s, 426 phím; gõ phím tới vẽ xong (ms, p50 / p95 / max). Điểm đo là lúc `diagnostics.renders` tăng, chưa gồm scanout (cộng max 8,3 ms).

| Renderer | feed | p50 / p95 / max | p95 < 16 |
|---|---|---|---|
| CG | direct | 5,0 / 10,5 / 15,9 | đạt |
| CG | hub-imm | 4,8 / 9,9 / 14,0 | đạt |
| CG | hub | 13,5 / 18,3 / 19,6 | không |
| Metal | direct | 4,8 / 8,5 / 9,1 | đạt |
| Metal | hub-imm | 4,7 / 8,4 / 19,0 | đạt |
| Metal | hub | 10,7 / 16,3 / 24,6 | không |

| Kịch bản | Kết quả |
|---|---|
| Feed headless 100 MiB | 850 MiB/s |
| `cat` 100 MiB, feed direct | 0,25 s, main 11% (CG) / 1,1% (Metal) |
| 6 pane x 1 MB/s | 120 fps, CPU main 11,4% (CG direct), 1,8% (Metal direct) |
| Cuộn 3 000 dòng, 10 s | 120 fps, không khoảng > 33 ms (max 30,3 ms) |
| Resize 10 s | không crash, 115 fps (CG) / 119,5 fps (Metal) |
| RAM 6 pane scrollback đầy | CG 9,9 MiB / pane, Metal 22,9 MiB / pane, không tăng sau 5 s rảnh |
| 5 pane ẩn rảnh, 60 s | CPU 0,2% (đạt < 1%) |
| 5 pane ẩn x 1 MB/s, 60 s, feed direct | CPU 3,8% (chi phí parse) |
| Grid dump SwiftTerm so alacritty, 10 fixture | 10/10 khớp sau chuẩn hoá NUL, tab, ô đệm ký tự rộng |
| DA / DSR | 1 câu trả lời mỗi truy vấn; vim headless vẽ xong sau 25 ms, không trả lời đôi |

Khung hình đo bằng nhịp `CADisplayLink`.

## Chưa làm / hạn chế

- Chưa kiểm: chọn / copy bằng chuột; Claude Code TUI, Codex, htop (chưa cài; vim chỉ headless); DA / DSR với `TerminalView` ẩn thật.
- Chưa chạy: pane ẩn 10 phút (mới 60 s), 6 pane 8 giờ (soak thuộc WP-09.8b).
- Trace mới có `s2-typing` (Time Profiler), `s2-sixpane` (Metal System Trace), không commit (131 MiB). Chưa có trace flood, scroll, resize, hidden.
- Stream tổng hợp (ASCII + SGR), không phải TUI thật; chưa có baseline Tauri / xterm WebGL trên máy này.

## Chạy lại

`./gen.sh`, `./build.sh`, rồi `.build/out/Products/Release/s2-bench [ffi|feed|dsr|dump]` hoặc `./run-all.sh` (log `results/all.txt`).
