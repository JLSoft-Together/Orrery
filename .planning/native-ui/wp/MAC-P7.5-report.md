## MAC-P7.5 + MAC-P7.7 (Widget DiffView inline, SplitDiff + HunkPopup + ChangeRuler, mac)

### Đã làm
- ffi-swift (file mới, không sửa core-vm): `apps/core/crates/ffi-swift/src/git_diff.rs` (`git_diff_inline`, `git_diff_block_patch`), `git_diff_split.rs` (`git_diff_split`, `map_row`, `connector_path`, `visible_frags`, `mid_row`, `scroll_top_for`). `lib.rs` thêm 2 `mod` + `pub use`.
- Bridge: `OrreryBridge/Git/DiffCore.swift` (kiểu Swift, mark UTF-16 đổi sang offset Character).
- Kit: `OrreryUI/Kit/DiffView.swift` (fold, gap, block current, nút revert ở dòng đầu block, menu copy, selection), `SplitDiffView.swift` (+ `ChangeRuler`), `SplitDiffModel.swift` (sync cuộn, hit, SVG path, tick ruler). `CodeLine.wordMarks`, `CodeLineStyle.actionWidth` thêm vào `CodeLines.swift` / `CodeLineRow.swift`.
- FeatureGit: `Model/ChangesDiffState.swift` (expand, options, layout, step block, revert block có confirm), `Model/DiffItemsBuilder.swift`, `Views/HunkPopup.swift`, `ChangesDiffPane.swift` (Segmented Inline / Split, nút trước / sau, DiffView / SplitDiffView), `ChangesView.swift` confirm `.revertBlock`.
- i18n: 24 key `diff.*` (en + vi) trong `Localizable.xcstrings`.
- Index: `.code_index/mac-git-diff.md`, dòng `lookup-native.md`, dòng `_meta.md`.

### Test
- `cargo test -p ffi-swift git_diff`: 5 xanh.
- Swift: `DiffCoreTests` 8 xanh (gồm 20 000 dòng 0,1 s), `DiffViewMetricsTests`, `ChangesModelTests`, `GitWriteFlowTests`, `CodeRowWidthTests` xanh (chạy lần trước). Bộ SplitDiff / DiffInline / snapshot xem phần cuối.

### Snapshot mới cần duyệt
`Tests/OrreryUISnapshotTests/__Snapshots__/GitDiffSnapshotTests/testGitDiffInline.orrery-{dark,light}.png` (`git.diff.inline`). Chưa có snapshot `git.diff.split` / `git.hunk.popup` (popover và 2 ScrollView không chụp ổn định offscreen).

### Lệch spec / treo
- DiffView ở `OrreryUI/Kit` (widget) + glue FeatureGit, không phải một file `FeatureGit/DiffView.swift`; SplitDiff cũng ở Kit, HunkPopup ở FeatureGit.
- Ảo hoá bằng LazyVStack cho mọi cỡ (không chuyển NSTableView > 2000 vì dòng có comment cao biến thiên); model 20 000 dòng build 0,1 s.
- Comment trong layout Split chưa có; hunk stage / discard vẫn ở hàng gap của inline.
- Không có toggle UI cho highlight / context / align / collapse (model có `setOptions`, chờ ChangesPane P7.9).
- Phím F7 / Shift+F7 chưa gắn (nút trước / sau + `stepBlock`); Ctrl+Shift+Tab đổi pane focus đã gắn nhưng chưa test tay.
- `lookup-native.md` vượt 8 KB (do dòng của nhiều agent), cần dọn riêng.
- Ảnh native cần chủ nhân duyệt (C32); chưa mở app thật.
