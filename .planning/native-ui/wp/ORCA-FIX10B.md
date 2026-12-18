# ORCA-FIX10B: ô nhập có khung, chip palette, dòng diff 19, màn trống Files, chip TODO, toolbar Quỹ đạo (lệch #5, #8, #9, #11, #13, #14 của OP10)

Nguồn: `wp/ORCA-OP10-report.md` mục "Danh sách lệch". Orca chỉ đọc ở `D:\work\ref\orca`.

1. #8 Ô nhập trong dialog có khung Orca (viền, bo 8, cao 36: `ui/input.tsx:35`): mặc định `framed(FieldSize::Lg)` cho ô trong dialog, `Sm` cho ô trong toolbar. `src/ui/kit/input.rs:94`, nơi gọi vd `src/features/changes/view.rs:87` (tên stash), lưu layout (`app/banners.rs`), đổi tên layout.
2. #9 Palette: chip phạm vi riêng theo `parts::Palette` (h24, chữ 11, bo 6: `PaletteFilterChips.tsx:55-76`) thay segmented kit; trạng thái trống căn giữa py24 (`ui/command.tsx:327`). `src/features/palette/render.rs:67`, `:74-83`.
3. #11 Dòng diff 19 như Monaco 14px: dùng `parts::CodeView::ROW` cho diff thay `Size::CODE_ROW` 18 (`src/ui/kit/diff_line.rs:48`, kiểm cả split diff, chọn chữ diff, log graph nếu dùng chung). Sửa kỳ vọng `diff_orca`, `diff_select*`; bỏ `diff.line` khỏi `tests/orca_parity_support/mod.rs::DEVIATIONS`.
4. #13 Màn trống trong Files (binary, denied, chọn file) dùng `kit::Empty` có vòng 48 (`NativeChatEmptyState.tsx:66-88`).
5. #14 Chip TODO của Files không xuống 3 hàng ở cột 220: 1 hàng, phần dư gộp vào menu lọc (không cuộn ngang).
6. #5 Quỹ đạo chế độ Board ở 1280: chip trạng thái không xếp dọc, segmented "Mọi agent" không đè "Đang chạy", không cắt chữ: toolbar `flex_wrap` hoặc nhóm "Nhóm theo" + mật độ xuống hàng 2. `src/features/orbit/render.rs:64-75`. Không tràn ngang ở 375.

- Test cho từng mục (bỏ dòng sửa thì đỏ). Chụp `win-diff-inline`, `win-diff-split`, `dialog-palette`, `win-changes-stash`, `win-files-binary`, `win-files-todo`, `orbit-board` ra `.jin/shots-fix10b/` (bỏ `SHELL`, theme `neutral-dark,neutral-light` qua `ORRERY_SCENES_THEMES`) và tự xem.
- Phạm vi: `apps/win/src/ui/kit/{input,diff_line,split_diff*,diff_select*,empty}*.rs`, `apps/win/src/ui/tokens/parts*`, `apps/win/src/features/{palette,files,orbit,changes,launch}/**`, `apps/win/src/app/banners.rs`, test của các mục + `tests/orca_parity_support/mod.rs` (chỉ dòng `diff.line`), i18n chỉ thêm khoá. Cấm `features/workspace/**`, `app/titlebar.rs`, `window/**` (gói FIX10A đang sửa), `host-core/**`, `core-desk/**`, `apps/shell`, `apps/web`.
- Luật: `wp/_win-rules-1217c.md`, cargo `-j 2`. Clippy sạch ở file của gói.
- Model: sonnet. Report: `ORCA-FIX10B-report.md`.
