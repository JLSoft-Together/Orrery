# ORCA-FIX11A: sidebar phải kiểu Orca cho Changes / Files / Git log (lệch #4 của OP10)

Nguồn: `wp/ORCA-OP10-report.md` lệch số 4; `SPEC-12-orca-parity.md` mục 1 số 6; `SPEC-12b-orca-vung.md`. Orca chỉ đọc: `right-sidebar-width.ts:4-9` (rộng 350, min 220), thanh tab icon 28 của sidebar phải, cách mở / đóng / kéo rộng.

1. Workspace có sidebar phải (bên phải thẻ nội dung, cùng hàng với cây trái): thanh tab icon (Changes, Files, Git log) + vùng nội dung. Rộng mặc định 350, min 220, kéo đổi rộng, nhớ rộng và tab đang chọn trong prefs (`vm/prefs.rs`, thêm trường có default, không đổi khoá cũ), Ctrl+B / lệnh palette hiện ẩn. Token có sẵn `tokens::shell::SideRight`.
2. Nội dung sidebar dùng lại view Changes / Files / Git log hiện có (`features/{changes,files,gitlog}`) cho project của pane đang focus; không viết view thứ hai. Diff / file mở từ sidebar vẫn mở thành tab công cụ như hiện nay (`ToolTab`), giữ đường mở tab cũ cho ai đang dùng.
3. Cửa sổ hẹp: sidebar phải tự ẩn trước khi thẻ nội dung hẹp hơn min; không tràn ngang.
4. Test: bỏ `side-right.w` khỏi `tests/orca_parity_support/mod.rs::DEVIATIONS`; test mở / đóng / kéo rộng / nhớ prefs / đổi focus pane đổi project / cửa sổ hẹp. Cảnh ảnh mới `win-side-right` (Changes, Files, Git log) trong `tests/scene_support/` + `scenes.json`; chụp ra `.jin/shots-fix11a/`, tự xem.

- Phạm vi: `apps/win/src/features/workspace/**`, `apps/win/src/app/**` (trừ `settings_win.rs`), `apps/win/src/vm/prefs.rs`, `apps/win/src/ui/tokens/shell.rs`, chỗ nối tối thiểu ở `features/{changes,files,gitlog}/mod.rs` hoặc `view.rs` (chỉ thêm hàm khởi tạo / sự kiện, không đổi giao diện bên trong), test mới, `tests/scene_support/**`, `scenes.json`, i18n chỉ thêm khoá. Cấm `features/{changes,gitlog}/render*`, `ui/kit/log_graph*`, `features/files/{explore*,md*,markdown*}`, `ui/kit/{markdown,code_editor}*` (gói FIX11B / FIX11C đang sửa), `host-core/**`, `core-desk/**`, `apps/shell`, `apps/web`.
- Luật: `wp/_win-rules-1217c.md`, cargo `-j 2`. Clippy sạch. File ≤ ~400 dòng.
- Model: opus. Report: `ORCA-FIX11A-report.md`.
