# ORCA-FIX13C: hàng Outgoing Changes, tiêu đề nhóm Changes, Discard all

Nguồn: `wp/ORCA-FIX13A-report.md` mục "Còn lại" + lệch Outgoing. Orca chỉ đọc: git history graph (hàng "Outgoing Changes" / "Incoming Changes"), `uncommitted-entry-row.tsx`, phần nhóm Source Control.

1. Git log: thay đánh dấu từng commit bằng 1 hàng tổng "Outgoing Changes" (và "Incoming Changes" nếu Orca có) đúng vị trí / hình node / chữ như Orca, kể cả khi ahead = 1. Đọc Orca trước, ghi file:line.
2. Tiêu đề nhóm Changes / Staged đúng cao Orca (không bị ép 24 bởi `uniform_list`; dùng list theo hàng có chiều cao riêng nếu cần), nhóm Conflicts riêng khi có xung đột, nút Discard all trên tiêu đề nhóm Changes (đi qua đường xác nhận có sẵn của discard, không viết đường git thứ 2). F7 qua file kế theo thứ tự nhóm.
- Test từng mục (bỏ dòng sửa thì đỏ); chụp `win-gitlog-outgoing`, `win-side-right`, `win-changes-stash` ra `.jin/shots-fix13c/`, tự xem.
- Phạm vi: `apps/win/src/features/{changes,gitlog}/**`, `apps/core/crates/core-vm/src/git_refs/**` (chỉ thêm), `ui/kit/log_graph.rs`, test mới, i18n chỉ thêm khoá. Luật `wp/_win-rules-1217c.md`, cargo `-j 2`, clippy sạch, file ≤ ~400 dòng, không comment, không commit. Model: sonnet. Report `ORCA-FIX13C-report.md`.
