# ORCA-FIX12B: lệch còn lại của Workspace (OP5)

Nguồn: `wp/ORCA-OP10-report.md` dòng "Lệch đã biết ... (OP5)"; `wp/ORCA-OP5-report.md` mục lệch; `SPEC-12-orca-parity.md`, `SPEC-12b-orca-vung.md`. Orca chỉ đọc (`D:\work\ref\orca`): `terminal.css`, `TerminalTitlebarTabs.tsx`, split / divider, `NativeChat*`.

1. Header pane phủ lên terminal như Orca (không đẩy terminal xuống) nếu Orca làm vậy; số hàng / cột PTY không được đổi khi header hiện / ẩn. Đo bounds trong test.
2. Vạch ngăn tab ẩn khi rê chuột / chọn tab ở 2 bên vạch.
3. Đường chia pane: hiện highlight kéo sau trễ 200ms khi rê như Orca (timer riêng, huỷ khi rời).
4. Lề ngang khung chat 16 khi pane rộng từ 640 trở lên (đọc Orca để lấy đúng ngưỡng / số).
5. Quỹ Đạo chế độ Board ở 1280 (OP10 #5, nếu chưa sửa ở FIX10B thì làm): toolbar không tràn, không chữ bị cắt.

- Mỗi mục đọc source Orca trước, ghi file:line Orca vào report. Mục nào Orca không làm vậy thì bỏ, ghi lý do.
- Test cho từng mục (bỏ dòng sửa thì đỏ). Chụp `win-workspace*` liên quan ra `.jin/shots-fix12b/` (`ORRERY_SCENES_THEMES=neutral-dark,neutral-light`, bỏ `SHELL`), tự xem.
- Phạm vi: `apps/win/src/features/workspace/**` TRỪ `side_view.rs`, `side_right.rs` (gói FIX12A), `features/orbit/**`, `ui/kit/{splitter,split,tabstrip,tab}.rs`, test mới, `tests/scene_support/**` + `scenes.json` (chỉ thêm cảnh), i18n chỉ thêm khoá. Cấm `features/{changes,gitlog,files,settings}/**`, `app/**` (trừ khi bắt buộc 1 chỗ nối, ghi rõ), `ui/kit/{markdown,code_editor,toast,dialog}*`, `host-core/**`, `core-desk/**`, `apps/shell`, `apps/web`.
- Luật: `wp/_win-rules-1217c.md`, cargo `-j 2`. Clippy sạch. File ≤ ~400 dòng. Không comment trong code. Mỗi cooldown / trễ một timer riêng.
- Model: sonnet. Report: `ORCA-FIX12B-report.md`.
