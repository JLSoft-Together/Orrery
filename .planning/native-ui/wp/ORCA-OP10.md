# ORCA-OP10: soát parity Orca + ảnh cho OP3, OP5..OP11

Nguồn: `SPEC-12-orca-parity.md` mục 2 (bảng gói, cột tiêu chí + scene), mục 4 (cách kiểm); số đo `SPEC-12a` (token) và `SPEC-12b` (vùng). Orca chỉ đọc ở `D:\work\ref\orca`.

1. `apps/win/tests/orca_parity.rs` (mới, có thể tách `tests/orca_parity_support/`): dựng scene trong `TestAppContext`, đọc bounds phần tử có id / `debug_selector`, so SPEC-12b sai số ±0.5px. Tối thiểu: titlebar 36, nút cửa sổ 46×36, rail 40, status bar 24, hàng project 28, hàng agent 24, rail rộng 280, tab strip 36, tab 26 (min 88, max 220), header pane 24, nút 36/32/28/24, hàng menu 26, dialog 420, toast 416, palette 660, hàng file 26, hàng diff 24, cột Cài đặt max 720, hàng cài đặt ≥ 44, nav Cài đặt 256.
2. Mục 4 còn lại: trạng thái nào cũng có icon + chữ khác rỗng; ký tự trong `apps/win/i18n/{vi,en}.json` có glyph trong Geist hoặc font dự phòng (nếu đã có test tương đương thì chỉ ghi tên test); `contrast_report` không lỗi ở 2 theme mới.
3. Scene ảnh còn thiếu: OP3 `shell-empty`, `shell-monitor`, `shell-workspace`; OP5 scene chat mới; OP6 `git-diff`, `git-log`, `win-diff-inline`, `win-diff-split`, `win-gitlog`; OP7 `shell-files`, `win-files-*`, `win-quickopen`; OP8 `settings-*` (trang mới có nút quay lại), `dialog-palette`, `win-launch-*`; OP9 `inbox`, `orbit-*`, `devices`, `disk`. Thêm cảnh vào `tests/scene_support/` + `apps/e2e-native/scenarios/shots/scenes.json`, theme `orrery-dark` + `orrery-light`, vi, 1280.
4. Chụp ra `D:\work\web\claude-code-monitor\.jin\shots-op10\` (`ORRERY_SCENES_OUT`, `ORRERY_SCENES_ONLY`, bỏ biến `SHELL`), feature `qa-shot`. KHÔNG ghi `tests/shots/baseline`. Tự xem từng ảnh, đối chiếu code Orca tương ứng (Tailwind class → px).
5. Danh sách lệch: mỗi chỗ lệch Orca ghi vị trí (`file:line` bên mình + file Orca), số đo hai bên, đề xuất sửa. Không sửa `src/` trong gói này, trừ thêm `debug_selector` / id để test đọc được bounds (ghi rõ trong report).

- Phạm vi ghi: `apps/win/tests/{orca_parity*,scene_shots.rs,scene_support/**}`, `apps/e2e-native/scenarios/shots/**`, thêm id ở `apps/win/src/**` chỉ khi cần. Cấm `host-core/**`, `core-desk/**`, `apps/shell`, `apps/web`, `packages/*`.
- Luật: `wp/_win-rules-1217c.md`. Cargo `-j 2`, có `--locked`, chỉ chạy test của gói. Clippy `--all-targets -- -D warnings` sạch ở file của gói.
- Model: opus. Report: `ORCA-OP10-report.md` (bảng số đo đạt / lệch, ảnh đã chụp, danh sách lệch có đề xuất, dòng đề xuất index).

## Nhật ký
- 18/12: orca_parity + orca_parity_parts (10 test xanh, 6 lệch có lý do), 4 cảnh mới, 110 ảnh neutral ở .jin/shots-op10, clippy sạch, report ORCA-OP10-report.md.
