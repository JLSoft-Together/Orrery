# PERF-ORBIT-1218: board 30x6 chậm 64-75ms

Kết luận: **đo nhiễu do máy, không phải hồi quy code**. Không sửa code, không đổi ngưỡng.

## Cách đo

- Hai worktree tạm: A = `98f526b2` (trước FIX12D, hôm nay 16h xanh), B = `7318956b` (HEAD). Mỗi bên CARGO_TARGET_DIR riêng, `CARGO_PROFILE_{DEV,TEST}_DEBUG=0`, `cargo test --locked -j 4 --test perf_orbit --no-run`, rồi chạy thẳng exe test theo kiểu A B A B A B (cwd = `apps/win` của từng worktree).
- Đã xoá hai worktree và hai target dir sau khi đo, không đụng `_full17`, app Orrery, `%LOCALAPPDATA%\ccm`.

## Bảng đo A/B (debug build, FRAME_BUDGET 60ms)

| Lượt | A 98f526b2 board | A orbit update / frame | B HEAD board | B orbit update / frame |
|---|---|---|---|---|
| 1 | 65.9 ms | 33.4 / 36.1 ms | 64.0 ms | 34.1 / 38.5 ms |
| 2 | 67.5 ms | 32.8 / 36.6 ms | 62.7 ms | 31.6 / 34.5 ms |
| 3 | 70.0 ms | 33.9 / 37.2 ms | 65.1 ms | 34.0 / 37.3 ms |
| Lượt phụ chỉ board A | 64.3, 66.0, 73.8, 63.5, 75.1, 65.9 ms | | | |

- Cùng một commit `98f526b2` hôm nay đo 63.5 - 75.1 ms, tức đỏ giống HEAD. HEAD (62.7 - 65.1 ms) thậm chí nhỉnh nhanh hơn A trong các lượt xen kẽ.
- Máy lúc đo: i7-9700, tải nền ~40% khi rảnh (Discord, chrome, remoting_host, claude đang chạy). Lúc 16h máy ít tải hơn nên board 30x6 xuống dưới 60ms.
- Diff `98f526b2..7318956b` không chạm board / orbit / rail: chỉ đụng root_view (bọc `body` khi có side right, không áp dụng trang Orbit), titlebar, toasts, side_view, keymap, changes, gitlog, palette, settings, editor_scrollbar; `core-vm`, Cargo.toml / Cargo.lock của win không đổi. Không có nghi phạm nào cho đường Orbit board.

## Nguyên nhân

Test `board_and_rail_modes_30x6` có biên rất mỏng (xanh lúc máy rảnh ~55-59ms, đỏ khi máy có tải nền), đo wall-clock trong một process trên máy có tải. Không có commit nào gây chậm.

## Sửa

Không sửa (theo yêu cầu: nếu A/B không khác thì chỉ báo số liệu). Không nới ngưỡng, không đổi test.

## Đề xuất (chưa làm, cần chủ nhân duyệt)

- Chạy test perf khi máy rảnh (đóng Discord / remoting_host) hoặc nâng ưu tiên process; nếu muốn bền vững thì giảm chi phí thật của board 30x6 (hiện ~64ms ở debug build, sát max 60ms) bằng một gói tối ưu riêng, đo trước / sau bằng chính A/B này.

## Test liên quan

Không sửa code nên không chạy lại các bộ `side_title_fix12d`, `fix13c`, `fix13b`, `keys_g5`, `fix12c`.

## Commit message đề xuất

Không có commit (không đổi code). Nếu muốn ghi lại: `docs(planning): PERF-ORBIT-1218 report, board 30x6 slowdown is machine noise (A/B same)`.
