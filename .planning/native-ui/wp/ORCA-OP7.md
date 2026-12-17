# ORCA-OP7: files, editor, markdown, quick open giong Orca

Muc tieu: cay Files, trinh xem / sua code, markdown, mo nhanh (quick open) giong Orca (D:\work\ref\orca, d58d4e16, chi doc). Tieu chi SPEC-12 OP7: hang 26; chon chu va copy van chay; giu du chuc nang (mo, sua, luu, tim, quyen file, cay, minimap).
Vung file: `apps/win/src/features/{files,quickopen}/**`, `ui/kit/{code*,editor*,markdown,tree,minimap}.rs`, `tests/files_*`, file test moi. Cam file khac (`ui/kit/mod.rs` chi them dong mod / pub use). i18n chi them khoa.

## Nhat ky
- Doc SPEC-12 / 12b muc Files, FileExplorerRow.tsx, FileExplorerToolbar.tsx, main.css editor-header, QuickOpen.tsx, command.tsx, markdown-preview.css: lay so do (hang 26, toolbar 28, header 32 py3 px14, quick open 660 / field 36 / row 28, h1 1.85em).
- Viet `tests/files_orca7.rs` (7 test) truoc khi sua.
- Do truoc khi sua (that): hang cay 28 (can 26), header 24 (can 32), quick open rong 560 (can 660), thanh cong cu chua co, scale h1 1.6 (can 1.85): 7 test do.
- Sua: features/files/look.rs (hang 26, toolbar 28, header 32, scale md), render.rs, explore_render.rs, md_view.rs, features/quickopen/{look,render}.rs, i18n quick.foot.*
- files_orca7: 7 xanh (header doi min_h thanh h 32 vi input cao 29). Chay test cu.
- arch xanh sau khi chuyen hang so quick open sang ui/kit/quick_look.rs, bo gpui::px / .font( khoi features. clippy -D warnings sach. Test cu xanh. Viet report.
