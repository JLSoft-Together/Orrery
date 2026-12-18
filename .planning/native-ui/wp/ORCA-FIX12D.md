# ORCA-FIX12D: đầu sidebar phải nằm ngang titlebar như Orca (FIX11A #2)

Chủ nhân 18/12: "làm luôn đi". Nguồn: `wp/ORCA-FIX11A-report.md` "Còn thiếu" 2, `wp/ORCA-FIX12A-report.md` "Còn lại" mục 4, `wp/ORCA-FIX10A-report.md` (dải tab lên titlebar), `SPEC-12b-orca-vung.md`. Orca chỉ đọc (`D:\work\ref\orca`): layout cột sidebar phải cao hết cửa sổ, titlebar / `TerminalTitlebarTabs.tsx`, `main.css` vùng `-webkit-app-region` (drag / no-drag), vị trí nút cửa sổ khi sidebar mở / đóng.

1. Đọc Orca trước, ghi file:line: khi sidebar phải mở, cột sidebar cao hết cửa sổ, thanh tab icon của sidebar (Thay đổi / Files / Git Log + nút ẩn) nằm cùng hàng titlebar; dải tab workspace + vùng kéo chỉ chạy tới mép trái sidebar; nút cửa sổ (min / max / close) và nút bật sidebar nằm ở đâu thì làm đúng vậy. Sidebar đóng thì titlebar như hiện nay.
2. Kéo cửa sổ: vùng trống của titlebar (cả phần trống trong đầu sidebar nếu Orca cho kéo ở đó) vẫn kéo được; double-click phóng to; Aero Snap khi rê nút phóng to (hit test caption `HTMAXBUTTON` / vùng caption) không đổi. Mọi nút / tab trong đầu sidebar `occlude`, không bị coi là caption.
3. Cửa sổ hẹp: sidebar tự ẩn như cũ (FIX11A), titlebar trở về dạng thường, không tràn ngang. Kéo rộng sidebar vẫn đúng (mép trái cột cao hết cửa sổ).
4. Cả 2 chế độ workspace: 1 nhóm (dải tab nằm trên titlebar, FIX10A) và nhiều nhóm.

- Test bounds: đầu sidebar `top == 0`, cao = titlebar, cột sidebar `bottom` = đáy vùng nội dung; dải tab / vùng drag `right <= sidebar.left`; nút cửa sổ không chồng tab sidebar; hit test caption: điểm trong vùng trống = caption / drag, điểm trên tab sidebar / nút = client; sidebar đóng thì bounds y như trước (khoá bằng test cũ `side_right_fix11a`, `ws_head_titlebar`, `window_orca_frame`, `side_compact_fix12a`). Bỏ dòng sửa thì đỏ.
- Chụp `win-side-right`, `win-side-right-log`, `win-workspace-single` ra `.jin/shots-fix12d/` (`ORRERY_SCENES_THEMES=neutral-dark,neutral-light`, bỏ `SHELL`, `ORRERY_SCENES_ONLY` ghi tên đầy đủ `<cảnh>--<theme>--vi--1280`), tự xem.
- Báo rõ trong report những gì cần chủ nhân thử tay (kéo, snap, DPI khác).
- Phạm vi: `apps/win/src/app/{titlebar,root_view,root_side,root}.rs`, `src/os/win/**` chỉ khi cần hit test caption, `features/workspace/{side_right,side_view,render,view}.rs`, `ui/tokens/shell.rs`, test mới, `tests/scene_support/**` + `scenes.json` (chỉ thêm), i18n chỉ thêm khoá. Cấm `host-core/**`, `core-desk/**`, `apps/shell`, `apps/web`.
- Luật: `wp/_win-rules-1217c.md`, cargo `-j 4` (một mình). Clippy sạch. File ≤ ~400 dòng. Không comment trong code. Không git commit.
- Model: opus. Report: `ORCA-FIX12D-report.md`.

## Nhật ký

- 18/12: đọc Orca (bản Windows: hàng đầu cột chỉ có nút ẩn + vùng kéo, tab xuống dải 40 trong thẻ), dựng cột sidebar cao hết cửa sổ, titlebar dừng ở mép sidebar, test `side_title_fix12d` + sửa `side_right_fix11a` / `orca_parity`, clippy sạch, 6 ảnh `.jin/shots-fix12d`.
