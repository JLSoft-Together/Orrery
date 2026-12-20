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

## MAC-P7.7b + P7.9 (nốt SplitDiff, ChangesPane, Stash)
Report: `.planning/native-ui/wp/MAC-P7.7b-P7.9-report.md`.
- Phím F7 / Shift+F7: `FeatureGit/Views/DiffStepKeys.swift` (`DiffStepShortcuts`, hai Button ẩn `keyboardShortcut(F7)` trong `ChangesDiffPane.background`, không đụng `KeyMonitor`; F7 = `0xF70A` = `NSF7FunctionKey`). `stepBlock` kéo popup đang mở theo block mới.
- Comment trong Split: `SplitDiffView` thêm `isSelected` / `onSelect` (bấm số dòng ở gutter, Shift mở rộng, như inline). `Model/SplitCommentMap.swift` đổi (pane, `SplitRow`) sang id dòng của `ChangesModel.rows` (`byOld` cho pane trái, `byNew` cho pane phải) nên chung `CommentsModel` với inline. Ô nhập + thẻ comment nằm ở dải dưới Split (`Views/ChangesSplitComments.swift`, max `Size.splitComments`), vì 2 pane cuộn đồng bộ bằng dòng cao cố định, chèn thẻ giữa dòng sẽ lệch `map_row`.
- Toggle option: `Views/DiffOptionsPopover.swift` (nút `.sliders`, popover: Highlight 5 chế độ, Context 3 / 5 / 10, Collapse, Align chỉ bật khi Split), nối `ChangesModel.changeOptions` -> `setOptions`.
- Stash: `GitSource.stash(repo:name:includeUntracked:)` (mặc định `unavailable`), `ProcessGitWrite.stash` chạy `git stash push [-u] [-m name]` (`writeCommands` thêm `stash`, output "No local changes to save" -> `rejected("nothing")`), `SampleGitSource.stash`. `Model/ChangesStash.swift` (`StashAsk`, `StashName.make/clean`, `requestStash` / `submitStash` / `cancelStash`), `Views/StashDialog.swift` (`DialogCard`, test id `stash.name` / `stash.untracked` / `stash.confirm`), nút Stash trong toolbar `ChangesView`.
- CommitBox / Discard / Review with Codex đã có từ trước (`ChangesFileList.commitBox`, `ChangesView.confirm`, `ChangesContext.review` -> `AppModel.reviewWithCodex` chạy `codex review --uncommitted` trong shell pane, chỉ khi bấm nút).
- Test: `FeatureGitTests/ChangesStashSplitTests`, `OrreryBridgeTests/GitStashTests`.

## MAC-P7.19 (O10: ghi chú theo dòng + Gửi cho agent)
Report: `.planning/native-ui/wp/MAC-P7.19-report.md`.
- ffi-swift `git_diff_notes.rs`: `git_diff_notes_prompt(notes, head, removed, more, home, platform)` bọc `core_vm::diff_comments::notes_prompt` (file:dòng, trích code, secret mask, max 8000 UTF-16, `{n}` trong `more`), `git_diff_notes_limits`. Core DiffNote chỉ 1 dòng nên khoảng dòng đi qua tiền tố `(lines a-b)` trong text.
- `OrreryBridge/Git/DiffNotesCore.swift`: `DiffNotesCore.prompt`, `DiffNoteInput`.
- `FeatureGit/DiffNotes.swift`: `DiffNotesPrompt.build` (CommentsModel.send / prompt dùng cái này, `DiffCommentPrompt.build` cũ còn cho test), `DiffNotesList` (danh sách ghi chú ở đầu diff, bấm mở file, xoá).
- `DiffComment.removed: Bool?` (dòng đã xoá -> nhãn "(removed line)"; JSON cũ decode được).
- `CodeLineRow`: hover gutter hiện nút "+" (`kit.diff.note.add.<id>`), bấm = chọn dòng mở ô ghi chú.
- Gửi: `CommentBar` + `PaneInput.insert` (bracketed paste, không Enter), pane chọn từ `ChangesContext.targets`.
- Test: `FeatureGitTests/DiffNotesTests`; test id `diff.notes.list|toggle|row.<id>`.

- MAC-FIX-B2: `DiffNotesPrompt.inputs` bỏ note text rỗng, startLine nil dùng dòng 1; `CommentsModel.send` prompt rỗng thì note lỗi `comments.empty`, không gọi `input.insert`.

Số đo Orca (hàng Changes, diff 3 mức, Files, graph, chip palette): xem mac-git-orca.md.
