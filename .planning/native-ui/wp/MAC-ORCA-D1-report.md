# MAC-ORCA-D1 report: Git / Files / palette mac theo Orca

Ngày 20/12/2026. Gói D (không gồm Settings) của `MAC-ORCA-GAP.md`: mục 21, 22, 23, 31, lệch 9 và 11 của OP10. Chưa commit. Đường dẫn Swift tính từ `apps/mac/Sources/`.

## 1. Từng mục

| Mục | Việc | File |
|---|---|---|
| 21 | Hàng Changes h24: icon trạng thái 14, tên 12, thư mục 11 muted, `+a -r`, nút stage hiện khi hover / chọn, chữ trạng thái 16 rộng; nền hover 40% / chọn 60% của `Palette.selected`, bo 0 | `FeatureGit/Views/ChangesFileRow.swift`, `FeatureGit/Views/ChangesFileList.swift` |
| 21 | Số `+a -r`: `GitSource.numstat(repo:)` (mặc định rỗng), `ProcessGitSource` chạy `git diff HEAD --numstat -z --no-renames`, `GitParse.numstat(z:)`, `ChangesModel.stats` nạp trong `load()` (lỗi thì rỗng), `SampleGitSource` có số mẫu | `OrreryBridge/Git/{GitSource,GitParse,ProcessGitSource,SampleGitSource}.swift`, `FeatureGit/Model/ChangesModel.swift` |
| 22 | Diff 3 mức màu (nền, gutter, từ đổi) theo `Dim.DiffTint` qua `Dim.DiffAlpha`; chọn dòng dùng `noteSelect` .38 / `noteGutter` .26; connector split dùng mức gutter; dòng full width bo 0 | `OrreryUI/Kit/CodeLineRow.swift`, `OrreryUI/Kit/SplitDiffView.swift`, `OrreryUI/Theme/Dim+Git.swift` |
| 22 / lệch 11 | `codeRow` 19 (`Dim.CodeView.row`) cho CodeLineRow, SplitDiffMetrics, DiffView, CodeView, HunkPopup; `Size.codeRow` 18 giữ trong Tokens.swift, không còn dùng | các file trên + `FeatureGit/Views/HunkPopup.swift` |
| 23 | Files h26 bo 6 chữ 12 (`ListRowStyle.files`), icon 12 (`.md`), thụt lề 10; `KitTree` rowHeight 26 + thụt 10 | `OrreryUI/Kit/ListRow.swift`, `FeatureFiles/Views/FilesView.swift`, `OrreryUI/Kit/Tree.swift` |
| 31 | Graph: làn 11, pad 11, 5 màu sáng / tối (slot = màu mod 5), cong bo r = min(dx, 11, dy) bằng `addArc` như win, node plain r3.5 / HEAD r6.5 + chấm 1.5 / merge r4.5 + lỗ 2 | `FeatureGit/Log/GraphCellLayout.swift`, `FeatureGit/Log/GitLogTable.swift` |
| lệch 9 | Chip phạm vi palette h24, chữ 11, bo 6, chọn = `Dim.Tint.menuHover`; kit id giữ `kit.segmented.palette-scope.<scope>`; màn trống căn giữa py24 | `FeaturePalette/ScopeChips.swift`, `FeaturePalette/PaletteView.swift` |
| token | File mới `Dim+Git.swift`: `DiffAlpha`, `GitLane`, `FileRow`, `ScopeChip` (không sửa Tokens / Dim+Shell / Dim+Parts / Dim+Kit) | `OrreryUI/Theme/Dim+Git.swift` |

## 2. Test

Build chung vỡ nhiều lần do gói Settings / Workspace sửa dở, chờ rồi build lại (`swift build --build-tests -j 4`, xanh sau khi xoá bundle `FeatureNotifyTests.xctest` hỏng chữ ký). Chạy `swift test --skip-build --no-parallel` với `ORRERY_FONTS_DIR=<repo>/assets/fonts`:

| Target | Kết quả |
|---|---|
| FeatureGitTests | 79 test, 0 lỗi (thêm `OrcaGitMetricsTests` 11 test; sửa `GitLogTests` làn 11 / 5 màu) |
| FeatureFilesTests | 5 test, 0 lỗi |
| FeaturePaletteTests | 22 test, 0 lỗi |
| OrreryUITests | 230 test, 0 lỗi (thêm `DimGitTokenTests` 4 test; `SplitDiffModelTests` đổi sang `SplitDiffMetrics.rowHeight` 19, kỳ vọng 14 thành 12) |
| OrreryUISnapshotTests | 28 test sau ghi baseline mới, 0 lỗi |
| SceneSnapshotTests | 14 test, còn 15 lỗi KHÔNG phải của gói này: `settings-general`, `settings-remote` (gói Settings) và `app-rail` chưa có baseline (gói khác) |

QA: `npm run qa -- --no-cargo --no-native`: 4/6 pass; 2 scan fail có sẵn (`apps/win/src/boot/first_run.rs:22`, 11 `own-timer` ở file cũ), không phải file gói này.

## 3. Baseline chờ duyệt (đổi số đo cố ý)

- `SceneSnapshotTests/baseline`: `dialog-palette--*` (6 ảnh, chip + trống), `git-diff--*--vi` (3), `git-log--*` (6).
- `Tests/FeatureGitTests/__Snapshots__`: `testGitLog` (dark, light), `testGraphCellDark`.
- `Tests/OrreryUISnapshotTests/__Snapshots__`: `testCodeLines` (3 theme), `testKitGallery` (3), `testSyntaxNotesAndConfirm` (3), `testTreeAndSideSheet` (3).
- Không ghi lại: `settings-*`, `app-rail-*` (gói khác).

## 4. Treo

- Chưa nhìn bằng mắt (không chạy app, không chụp). Các số hover / chọn 40% / 60% hiểu là hệ số nhân trên `Palette.selected` (ink .11): khớp `Tint.hover` .045, cần chủ nhân đối chiếu với win.
- Icon trạng thái Changes chọn từ bộ `Icon` hiện có (modified bút, added +, deleted -, renamed mũi tên, conflicted dấu X, typeChanged `+/-`): cần duyệt.
- Dòng "hover 40%" của các nền diff `pad` / `fold` trong SplitDiffView (0.5) giữ nguyên.
- `Dim.CodeView.row` 19 đổi chiều cao dòng minimap / split: cần xem trên máy thật.
- Numstat chỉ so với HEAD, không tách staged / unstaged như win; untracked không có số.
- `Size.codeRow` và `Size.treeRow` vẫn còn trong Tokens.swift (không sửa theo yêu cầu), nên dọn qua gói A.
