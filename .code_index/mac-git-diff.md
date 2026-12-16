# mac Git diff: DiffView inline + SplitDiff + HunkPopup + ChangeRuler (MAC-P7.5, MAC-P7.7)

Report: `.planning/native-ui/wp/MAC-P7.5-report.md`. Logic thuần ở core-vm `diff/*` (parse, blocks, fold, word, split), vào mac qua ffi-swift, Swift chỉ vẽ.

## ffi-swift (file mới, không đụng core-vm)
- `apps/core/crates/ffi-swift/src/git_diff.rs`: `git_diff_inline(text, highlight, collapse, context, expanded) -> DiffInlineDto` (items gap / fold / ctx / add / del / note, block, first_in_block, word marks UTF-16), `git_diff_block_patch(text, highlight, block, context)`. Chỉ lấy file đầu của diff.
- `apps/core/crates/ffi-swift/src/git_diff_split.rs`: `git_diff_split(..., align) -> DiffSplitDto` (left / right rows kind ctx add del note fold gap pad, frags), `git_diff_map_row`, `git_diff_connector_path`, `git_diff_visible_frags`, `git_diff_mid_row`, `git_diff_scroll_top_for`.
- Test: `cargo test -p ffi-swift git_diff` (5 unit).

## Bridge
- `OrreryBridge/Git/DiffCore.swift`: `DiffCore.{inline, split, blockPatch, mapRow, connectorPath, visibleFrags, midRow, scrollTop}`, kiểu Swift `DiffItem` / `DiffBlock` / `DiffInline` / `DiffSplit` / `SplitRow` / `SplitFrag`, `DiffOptions {highlight, collapse, context, align}`, `DiffLayoutMode`. Mark đổi UTF-16 sang offset Character (`characterRanges`).
- `DiffParse` / `DiffPatch` (Swift cũ) vẫn là nguồn `ChangesModel.rows` cho comment và hunk stage / discard.

## Kit (OrreryUI)
- `Kit/DiffView.swift`: `DiffView(items, style, current:, canRevert:, revertBlocked:, selection:, onSelect:, onExpand:, onRevert:, onFocus:, below:, gap:)`. LazyVStack (ảo hoá theo dòng hiện), dùng lại `CodeLineRow`, hàng fold "Show N unchanged lines", hàng gap (chỗ gắn nút hunk), block current (viền accent + nền), nút revert ở dòng đầu của block (cột action `CodeLineStyle.actionWidth`), menu chuột phải copy dòng / change / tất cả. `DiffViewMetrics.{scrollTarget, blockRows, copyText}`.
- `Kit/CodeLines.swift` / `CodeLineRow.swift`: thêm `CodeLine.wordMarks` (nền đậm theo tone), `CodeLineStyle.actionWidth`.
- `Kit/SplitDiffModel.swift`: `SplitSync.{target, blockTop, clamp}` (đồng bộ cuộn qua `map_row`), `SplitHit.frag`, `SvgPath.parse` (M / L / C / Z), `RulerTick.make`, `SplitRowText`.
- `Kit/SplitDiffView.swift`: `SplitDiffView` (2 pane dòng cao cố định `Size.codeRow`, `ScrollPosition` + `onScrollGeometryChange` đồng bộ, cột connector `Canvas`, nút revert trên connector, bấm connector mở popover, Ctrl+Shift+Tab đổi pane focus) + `ChangeRuler`.

## FeatureGit
- `Model/ChangesModel.swift`: thêm `items`, `inline`, `split`, `layout`, `currentBlock`, `diffOptions`, `popupBlock`; `Parsed` có `inline` + `rowIDs`.
- `Model/ChangesDiffState.swift`: `expand`, `setOptions`, `setLayout`, `recompute`, `focusBlock`, `stepBlock`, `requestRevert(block:)` (confirm `.revertBlock` rồi `git apply --reverse`), `popupInfo`.
- `Model/DiffItemsBuilder.swift`: ghép `DiffInline` + `ChangesModel.rows` thành `[DiffViewItem]`; id dòng comment = id `rows` (khoá `hunk * 1_000_000 + dòng`), dòng ngoài giới hạn 20 000 của `DiffParse` lấy id `orphanBase + index`.
- `Views/ChangesDiffPane.swift`: Segmented Inline / Split, nút trước / sau + "Change n / N", `DiffView` hoặc `SplitDiffView`; `Views/HunkPopup.swift`: popover (loại, n / N, prev / next, Rollback, copy text cũ, đóng, danh sách dòng cũ có word mark).

## Test id
`kit.diff.inline`, `kit.diff.row.<hunk:dòng>`, `kit.diff.fold.<hunk:dòng>`, `kit.diff.gap.<hunk>`, `kit.diff.revert.<block>`, `kit.diff.split`, `.left` / `.right` / `.connector`, `kit.diff.ruler.<block>`, `kit.hunk.popup`; IconButton id `diff.prev`, `diff.next`, `hunk.prev|next|rollback|copy|close`.

## Test
`OrreryBridgeTests/DiffCoreTests`, `OrreryUITests/{DiffViewMetricsTests,SplitDiffModelTests}`, `FeatureGitTests/{DiffInlineTests,SplitDiffTests}`, snapshot `OrreryUISnapshotTests/GitDiffSnapshotTests` (`git.diff.inline`, dark + light).
