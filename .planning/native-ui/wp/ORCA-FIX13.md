# ORCA-FIX13: lệch Orca còn lại sau FIX12

Nguồn: `wp/ORCA-FIX12A-report.md`, `wp/ORCA-FIX12C-report.md` mục "Còn lại", `wp/ORCA-FIX11B-report.md`. Orca chỉ đọc (`D:\work\ref\orca`).

## FIX13A (sonnet): Changes và Git log

1. `+a -r` cho mọi hàng Changes: thêm numstat vào nguồn git của win (`apps/win/src/vm/git*`, đi qua kênh `ccm:*` / core-desk có sẵn nếu có; `core-desk/preview/changes.rs::parse_numstat` có sẵn để dùng lại, không viết đường git thứ 2). Một lần gọi cho cả danh sách, chạy nền, làm mới theo `RepoWatcher`. Không có dữ liệu thì không vẽ.
2. Changes tách khu Staged / Unstaged như Orca (tiêu đề nhóm, số đếm, gập được), cả ở view đầy đủ lẫn sidebar gọn.
3. Node Outgoing trên graph Git log: lấy ahead / upstream theo commit (core-vm `git_refs` nếu có dữ liệu; thiếu thì thêm trường có default), vẽ bằng `node_kind` sẵn có.
- Phạm vi: `apps/win/src/features/{changes,gitlog}/**`, `apps/win/src/vm/git*`, `apps/core/crates/core-vm/src/git_refs*` (chỉ thêm), `ui/kit/log_graph.rs`, test mới, i18n chỉ thêm khoá.

## FIX13B (sonnet): palette Jump, toast, editor

1. Palette Jump: Orca `worktree-jump/worktree-jump-palette-surface.tsx:89` rộng 900, `top min(10%, 64px)`; palette lệnh giữ 20%. Sửa `app/root_view.rs` + `features/palette`.
2. Toast: rê vào phần ghost nhô ra cũng xoè (hit box stack gồm phần nhô), ghost vẫn không chặn chuột khi gập.
3. Editor: thanh cuộn ngang khi dòng dài; thumb dọc cho viewer chỉ đọc (`ui/kit/code_view.rs`) dùng lại `editor_scrollbar.rs`.
- Phạm vi: `apps/win/src/app/{root_view,toasts}.rs`, `features/palette/**`, `ui/kit/{editor_scrollbar,code_editor,code_view}.rs`, `ui/tokens/**` (chỉ thêm), test mới.

Chung: test cho từng mục (bỏ dòng sửa thì đỏ); chụp cảnh liên quan ra `.jin/shots-fix13{a,b}/`, tự xem; luật `wp/_win-rules-1217c.md`, cargo `-j 2` khi chạy song song, clippy sạch, file ≤ ~400 dòng, không comment, không commit. Report `ORCA-FIX13{A,B}-report.md`.
