# mac-git-orca: số đo Orca cho Git / Files / palette (mac)

## MAC-ORCA-D1
Report: `.planning/native-ui/wp/MAC-ORCA-D1-report.md`.
- `OrreryUI/Theme/Dim+Git.swift`: `Dim.DiffAlpha.value(side, level, dark:)` (3 mức nền / gutter / từ đổi từ `Dim.DiffTint`), `Dim.GitLane` (5 màu sáng / tối + pad 11 + `slot`), `Dim.FileRow`, `Dim.ScopeChip`.
- `CodeLineRow`: nền dòng, gutter, từ đổi tách 3 mức; chọn dòng dùng `noteSelect` .38 / `noteGutter` .26; hàng cao `Dim.CodeView.row` 19 (SplitDiffMetrics, DiffView, CodeView, HunkPopup cùng dùng; `Size.codeRow` 18 còn trong Tokens.swift, không dùng nữa). Connector split dùng mức gutter.
- `FeatureGit/Views/ChangesFileRow.swift`: hàng h24 (icon trạng thái 14, tên 12, thư mục 11 muted, `+a -r`, nút stage khi hover / chọn, chữ trạng thái 16 rộng), nền hover 40% / chọn 60% của `Palette.selected`, bo 0. `ChangesRowStyle` (icon theo kind, fill, counts, split) để test.
- Số `+a -r`: `GitSource.numstat(repo:)` (mặc định `[:]`; `ProcessGitSource` chạy `git diff HEAD --numstat -z --no-renames`; `GitParse.numstat(z:)`), `ChangesModel.stats` nạp trong `load()`, lỗi thì rỗng.
- Files: `ListRowStyle.files` (h26, bo 6, chữ 12) qua `ListRow(style:)`, icon `.md` 12, thụt lề `Space.treeIndent` 10; `KitTree` (NSOutlineView) rowHeight 26 + thụt 10.
- Palette: `FeaturePalette/ScopeChips.swift` thay Segmented (chip h24, chữ 11, bo 6, chọn = `Dim.Tint.menuHover`), kit id giữ `kit.segmented.palette-scope.<scope>`; màn trống căn giữa py24.
- Git log graph (`FeatureGit/Log/GraphCellLayout.swift`): làn 11, pad 11, 5 màu (`Dim.GitLane`, slot = color mod 5), cong bo r = min(dx, 11, dy) bằng `addArc`, node plain r3.5 / HEAD r6.5 + chấm 1.5 / merge r4.5 + lỗ 2 (`GraphNode`).
- Test: `FeatureGitTests/OrcaGitMetricsTests`, `OrreryUITests/DimGitTokenTests`.
- MAC-FIX-B3: hàng Changes luôn hiện `Tag` staged / partial (`ChangesRowStyle.stageBadge`) + `accessibilityAction(named:)` stage / unstage; `ChangesModel.load` chạy numstat song song với status (phase ready không chờ); note không `startLine` = mức file (`DiffNotesPrompt.fileLevel` = 0, `markFileLevel` đổi `path:0` thành `path (cả file)`, không sửa core); `ScopeChip` subview co chữ + focus ring. `kitFont(...)`, `RGBA.clear`, `Dim.GitLane.rgba` (OrreryUI/Theme/KitFont.swift) thay `.font(` / `RGBA(` thô. Test: `FeatureGitTests/FixB3Tests`.
- MAC-FIX-B4: `ChangesModel.load` có `loadGen` + `numstatTask`: numstat gán `stats` ngay khi về (song song với select / diff), lần load mới hoặc status lỗi huỷ task cũ, lượt cũ không đè lượt mới, lượt cũ bị thay thì thoát sớm. `markFileLevel` regex `:0( |$)` (nhận cả `:0 @@...`). Test: `FeatureGitTests/ChangesLoadOrderTests`, `DiffNotesHunkTests`.
