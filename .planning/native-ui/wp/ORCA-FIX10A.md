# ORCA-FIX10A: header pane hẹp + dải tab lên titlebar khi 1 nhóm (lệch #3, #6 của OP10)

Nguồn: `wp/ORCA-OP10-report.md` mục "Danh sách lệch" số 3 và 6. Orca chỉ đọc ở `D:\work\ref\orca`.

1. #3 Header pane tràn khi chia đôi 1280 (`src/features/workspace/head.rs:74`, nhóm phải `flex_none`): ô Terminal / Chat bị cắt ở đường chia, nhóm phải mất ô chuyển chế độ. Sửa: nhóm phải `min_w_0` + `overflow_hidden`, ô chế độ `flex_none` luôn ở cuối, 7 nút công cụ dồn vào menu "..." khi không đủ chỗ (đo bề rộng thật, không đoán), pill chỉ còn icon khi hẹp. Orca: `terminal.css:312-470`.
2. #6 Workspace 1 nhóm: dải tab nằm trong vùng giữa titlebar (vùng no-drag cho tab, phần trống vẫn kéo được cửa sổ), titlebar lấy màu dải tab; từ 2 nhóm trở lên giữ như cũ. `src/features/workspace/render.rs:78`, `src/app/titlebar.rs`. Orca: `TerminalTitlebarTabs.tsx:71-75`, `main.css:2629-2640`. Double-click vùng trống vẫn phóng to, snap layout nút phóng to không đổi.
3. Test: bỏ `ws.strip.in-titlebar` khỏi `tests/orca_parity_support/mod.rs::DEVIATIONS` khi đạt; test mới cho header hẹp (2 nhóm ở 1280 và 900: ô chế độ luôn thấy, không phần tử nào vượt bounds header) và cho 1 nhóm / 2 nhóm (dải tab trong / ngoài titlebar, kéo cửa sổ ở vùng trống). Chụp `shell-workspace`, `win-workspace-single` ra `.jin/shots-fix10a/` và tự xem.

- Phạm vi: `apps/win/src/features/workspace/**`, `apps/win/src/app/titlebar.rs`, `apps/win/src/window/**` nếu cần vùng kéo, `tests/` mới + `tests/orca_parity_support/mod.rs`, i18n chỉ thêm khoá. Cấm `features/{changes,files,palette,orbit,settings}`, `ui/kit/{input,dialog}.rs`, `host-core/**`, `core-desk/**`, `apps/shell`, `apps/web`.
- Luật: `wp/_win-rules-1217c.md`, cargo `-j 2`. Clippy sạch ở file của gói.
- Model: opus. Report: `ORCA-FIX10A-report.md`.

## Nhật ký
- 18/12: header gập theo bề rộng đo thật (head_fit / head_menu), dải tab lên titlebar khi 1 nhóm, bỏ lệch ws.strip.in-titlebar; test 46 + 119 đạt; report ORCA-FIX10A-report.md
