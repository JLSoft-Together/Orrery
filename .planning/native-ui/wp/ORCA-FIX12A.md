# ORCA-FIX12A: sidebar phải chế độ gọn + hàng file Changes theo Orca

Nguồn: `wp/ORCA-FIX11A-report.md` mục "Còn thiếu" 1, 2, 5; `wp/ORCA-FIX11B-report.md` mục "Còn lại"; `SPEC-12b-orca-vung.md`. Orca chỉ đọc (`D:\work\ref\orca`): sidebar phải (Source Control / Explorer / History), `uncommitted-entry-row.tsx`, `git-history-graph-svg.tsx`.

1. Chế độ gọn khi Changes / Git log nằm trong sidebar phải (`features/workspace/side_view.rs`): Changes chỉ hiện danh sách file (không vùng diff), bấm file mở diff thành `ToolTab` (đường mở tab cũ). Git log chỉ hiện graph + danh sách commit, bấm commit mở chi tiết thành `ToolTab`. View dạng tab đầy đủ giữ nguyên như cũ. Một cờ / tham số `compact` trên view, không viết view thứ hai.
2. Cờ `want_push` (FIX11A #5): mở Git log qua `open_log_push` lúc sidebar ở tab Log chưa có view cho project đó thì tab mới vẫn nhận cờ, view sidebar không lấy mất. Test.
3. Hàng file Changes: icon loại file (dùng hàm icon theo đuôi mà FIX11C đã thêm cho Files, tra `kb.mjs symbols` / `rg` trong `features/files` + `ui/icons.rs`), số `+a -r` muted bên phải như Orca (lấy từ numstat sẵn có của core nếu có; không có dữ liệu thì không vẽ, không bịa số), nút stage / discard chỉ hiện khi rê chuột hoặc hàng đang chọn / focus bàn phím; file đã stage hiện chỉ báo khác (chấm / chữ trạng thái), không dùng nút stage làm chỉ báo.
4. Đầu sidebar phải nằm ngang titlebar như Orca (FIX11A #2) chỉ khi làm được không phá kéo cửa sổ / snap; không làm được thì ghi lý do vào report, không ép.

- Test cho từng mục (bỏ dòng sửa thì đỏ). Chụp `win-side-right` (Changes, Git log gọn) và `win-changes-stash` ra `.jin/shots-fix12a/` (`ORRERY_SCENES_THEMES=neutral-dark,neutral-light`, bỏ `SHELL`), tự xem.
- Phạm vi: `apps/win/src/features/{changes,gitlog}/**`, `features/workspace/{side_view,side_right}.rs`, `app/root_side.rs`, `ui/icons.rs` (chỉ thêm biến thể), test mới, `tests/scene_support/**` + `scenes.json` (chỉ thêm cảnh), i18n chỉ thêm khoá. Cấm `features/workspace/` file khác (gói FIX12B), `features/files/**`, `ui/kit/{markdown,code_editor,toast}*`, `app/toasts*`, `features/settings/**` (gói FIX12C), `host-core/**`, `core-desk/**`, `apps/shell`, `apps/web`.
- Luật: `wp/_win-rules-1217c.md`, cargo `-j 2`. Clippy sạch. File ≤ ~400 dòng (`gitlog/view.rs` 363, `gitlog/push.rs` 374: tách nếu thêm vào). Không comment trong code.
- Model: opus. Report: `ORCA-FIX12A-report.md`.

## Nhật ký

- 18/12: mục 1 + 2 + 3 xong (cờ `compact` trên ChangesView / LogView, cài qua `SideRightView::set_adopt` từ `root_side.rs`; cờ muốn mở file / commit / push chỉ view đầy đủ lấy); test `side_compact_fix12a` 4 đạt; mục 4 không làm (lý do trong report).
