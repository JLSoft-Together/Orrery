# ORCA-FIX12C: toast, Cài đặt, Files / editor (lệch nhỏ còn lại)

Nguồn: `wp/ORCA-OP10-report.md` dòng "Lệch đã biết" (OP3, OP11A, OP11B); `wp/ORCA-FIX11C-report.md` mục "Con lech". Orca chỉ đọc (`D:\work\ref\orca`): toast (sonner), `SettingsGroup.tsx`, phím tắt, dialog, markdown table, Monaco editor.

1. Toast xếp chồng gập lại như Orca (chồng lệch, rê chuột thì xoè ra), không xếp dọc dài.
2. Trang Phím tắt trong Cài đặt: Esc thoát chế độ ghi phím bằng 1 lần (hiện cần 2).
3. Vị trí dialog: theo Orca (palette 20% từ trên, dialog khác căn giữa hay cũng lệch trên?) đọc source rồi làm đúng.
4. Files markdown: tiêu đề bảng IN HOA + tracking 600 như Orca mà không lệch offset chọn chữ (dùng text hiển thị riêng cho header, giữ text gốc cho chọn / copy).
5. Thanh cuộn editor 14 (token `Editor::SCROLLBAR` đã có) vẽ thumb khi nội dung dài hơn khung, kéo được.
6. Light theme: chữ trạng thái git M (sửa) tách màu khỏi D (xoá): token màu riêng, đủ tương phản cả dark / light.
7. `git status` của Files: không chạy chồng (đang chạy thì gộp yêu cầu, chạy lại 1 lần sau khi xong).

- Mỗi mục đọc source Orca trước, ghi file:line Orca vào report.
- Test cho từng mục (bỏ dòng sửa thì đỏ). Chụp cảnh toast, settings shortcuts, files markdown, code editor ra `.jin/shots-fix12c/` (`ORRERY_SCENES_THEMES=neutral-dark,neutral-light`, bỏ `SHELL`), tự xem.
- Phạm vi: `apps/win/src/app/{toasts,toasts_core}.rs`, `ui/kit/{toast,dialog,overlay,markdown,code_editor,editor_*,minimap}*`, `features/settings/**`, `features/files/**`, `ui/tokens/**` (chỉ thêm token), test mới, `tests/scene_support/**` + `scenes.json` (chỉ thêm cảnh), i18n chỉ thêm khoá. Cấm `features/{workspace,changes,gitlog,orbit}/**`, `app/` file khác, `host-core/**`, `core-desk/**`, `apps/shell`, `apps/web`.
- Luật: `wp/_win-rules-1217c.md`, cargo `-j 2`. Clippy sạch. File ≤ ~400 dòng. Không comment trong code. Mỗi cooldown / timer riêng.
- Model: sonnet. Report: `ORCA-FIX12C-report.md`.
