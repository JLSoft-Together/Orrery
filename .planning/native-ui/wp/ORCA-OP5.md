# ORCA-OP5: workspace, terminal, chat giống Orca

Mục tiêu: Workspace (strip tab, tab, header pane, đường chia, terminal, chat agent) giống hệt Orca. Nguồn đo `D:\work\ref\orca` commit d58d4e16 (chỉ đọc), số đo theo SPEC-12b mục 4 tới 7.

Tiêu chí: strip 36, tab 26 min 88 max 220, header 24, đường chia 1; cỡ chữ terminal người dùng đã lưu không đổi; tốc độ gõ / vẽ terminal không giảm. Giữ đủ chức năng tab: kéo thả, gộp / tách, đóng, đổi tên, menu chuột phải, phím tắt.

Vùng file: `apps/win/src/features/{workspace,agent}/**`, `ui/kit/{tab,tabstrip,drag,split,splitter}.rs`, `term/**`, `vm/prefs.rs`, `tests/term_paint*`, file test mới. `i18n/{en,vi}.json` chỉ thêm khoá.
Cấm: `features/rail/**`, `app/**`, `window/**`, `boot/**`, `host/**`, `vm/core_*`, `ui/{theme,tokens,fonts}*`, `ui/kit/` khác danh sách.

## Nhật ký
- Đọc SPEC-12 / 12b, DECISIONS 18/12, report OP2 / OP3 / OP4, luật 1217b / c. Theme neutral đã có shape tab 26, pane_head 24; token `Tabs`, `Panes`, `PaneHead`, `Chat`, `Composer` có sẵn ở `ui/tokens/shell.rs`, `parts.rs`.
- Perf trước (bản HEAD, test mới `term_paint_op5`, debug, chép exe ra `.jin/tmp/op5/before.exe` để chạy xen kẽ sau): gõ 0.232 / 0.237 / 0.269 / 0.279 ms, xuống dòng 0.321 / 0.359 / 0.352 / 0.350 ms; lượt đầu lúc CPU 76%, 3 lượt sau CPU ~17%.
- Viết test đỏ `tests/ws_orca5.rs` (strip 36, tab 26 min 88 max 220, cách 6, header 24 gộp thanh agent, đường chia 1, bỏ đệm ngoài, chat 736). Sửa `ui/kit/tab.rs` (dáng Orca, `TabLook` qua From<bool> / tuple vì `ui/kit/mod.rs` ngoài vùng), `tabstrip.rs`.
- Lượt đỏ `ws_orca5`: 4/4 đỏ (thiếu selector `ws.strip.0`, `ws.head.0`, `ws.seam.0`, `chat.column`: đỏ vì code cũ chưa có tên selector, giống OP3).
- Sửa workspace: `render.rs` (bỏ đệm 8 + khung `ws-shell`, nhóm nền `canvas`, strip có dải cuộn tab, nút + 26), `head.rs` mới (header 24 gộp thanh agent, pill 16), `look.rs` mới (luật lấy nền terminal cho strip / header, mờ .9 terminal nhóm không focus), `agent_bar.rs` (`agent_items` thay thanh 32), `clash.rs`, `pane.rs`, `chat.rs` (cột 736, chữ 14/1.625, bong bóng 80% bo 14, composer bo 14). Kit: `drag.rs` (đường chia 1 màu `seam`, dải hover 10 bo 4 + vạch 2, ghost dáng tab), `tab.rs`, `tabstrip.rs`. i18n thêm `pane.modeTip`.
- Terminal: `LINE_HEIGHT` 1.0 + `line_px` (tăng tới ascent + descent của font nếu lớn hơn 1em), con trỏ mặc định khối nhấp nháy, đệm 4; `FONT_DEFAULT` 14 (file đã lưu 13 giữ 13). Đổi kỳ vọng test cũ `term_paint_gpui` con trỏ mặc định bar sang block (quyết định 18/12 số 5, không nới).
- Lượt xanh đầu (op5-g1): `ws_orca5` 4/4, `term_paint_op5` 3/3, `term_paint_gpui` 10/10.
- Perf xen kẽ before.exe / after.exe, 5 cặp, CPU 10-14%: gõ trước 0.222-0.233 (trung vị 0.226) ms, sau 0.221-0.231 (0.223) ms; xuống dòng trước 0.281-0.318 (0.285), sau 0.277-0.296 (0.293). Trong mức dao động, không thấy chậm đi.
- rustfmt file của gói; chạy lượt rộng op5-g2 (--lib + 21 bộ).
- Lượt rộng: 22 bộ 145 đạt, `arch` đỏ 2 (`rgb(` ở test `look.rs`, selector `chat.user`) → sửa (`term::surface`, màu test dựng bằng `Rgba`, selector `chat-*`); `arch` + `ws_orca5` + `term_paint_op5` 12/12; `--lib` 1108/1108; clippy sạch; native-arch-check chỉ lỗi có sẵn.
- Viết `ORCA-OP5-report.md`. Ảnh CHƯA CHỤP.
