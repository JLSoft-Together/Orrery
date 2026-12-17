# ORCA-OP6: changes, diff (inline + 2 cot), git log theo Orca
- Muc tieu: man Changes, diff inline va 2 cot, Git log giong het Orca (nguon `D:\work\ref\orca` d58d4e16, chi doc). Hang 24; dong diff full width, bo 0, khong khe; 3 muc mau diff (nen dong, nen chu doi, ranh so dong) theo `extra.diff_*_{bg,gutter,word}`.
- Vung file: `apps/win/src/features/{changes,gitlog}/**`, `ui/kit/{diff*,split_diff*,split_select,log_graph}.rs`, `tests/{diff_*,changes_*,git_log,gitlog_refs}*`, test moi. Ngoai vung: 1 dong `pub use` o `ui/kit/mod.rs` (xuat module moi) neu can, ghi report.
- Model: sonnet. Report: `ORCA-OP6-report.md`.

## Nhat ky
- Doc spec, code diff / log graph / changes rows. `row_fill` nam o `ui/kit/code.rs` (OP7), nen tao `ui/kit/diff_line.rs` rieng cho dong diff.
- Viet tests/diff_orca.rs (mau 3 muc exact Orca, tuong phan 4.5 moi theme, dong 18 full width khong khe).
- Changes: row.rs (h24, hover/selected accent, gap 4, pr12), test diff_orca_rows (do truoc, xanh sau). Dong diff dung diff_line.rs.
- Log graph: lane 11, pad 11, 5 mau graph_1..5, HEAD r6.5+1.5, merge r4.5/2. 7 test file xanh (56).
- Clippy sach, --lib gitlog/ui::kit/changes 246 pass, report viet. Khong chup anh.
