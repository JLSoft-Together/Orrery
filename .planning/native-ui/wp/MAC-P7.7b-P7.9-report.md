## MAC-P7.7b + MAC-P7.9 (nốt SplitDiff, ChangesPane mac, Stash dialog)

### Đã làm
P7.7b
- F7 / Shift+F7 nhảy block: `FeatureGit/Views/DiffStepKeys.swift` (2 Button ẩn `keyboardShortcut` F7 = `0xF70A`, gắn `.background` của `ChangesDiffPane`; không sửa `KeyMonitor`, `KeyRouter` cho phím không modifier đi tiếp xuống responder chain). `stepBlock` kéo popup đang mở theo block mới.
- Comment trong layout Split: `SplitDiffView` thêm `isSelected` / `onSelect` (bấm số dòng ở gutter, Shift mở rộng, giống inline). `Model/SplitCommentMap.swift` đổi (pane, `SplitRow`) sang id dòng của `ChangesModel.rows`, dùng chung `CommentsModel`. Ô nhập + thẻ comment ở dải dưới Split (`Views/ChangesSplitComments.swift`, max `Size.splitComments` 160 pt).
- Toggle option: `Views/DiffOptionsPopover.swift` (nút sliders, Highlight 5 chế độ, Context 3 / 5 / 10, Collapse, Align chỉ bật ở Split) nối `ChangesModel.changeOptions` -> `setOptions`.

P7.9
- Đã có từ trước, giữ nguyên: CommitBox (`ChangesFileList.commitBox`, Cmd+Enter, precommit SecretGuard), Discard file / hunk / block (`ChangesView.confirm`), nút Review with Codex (`ChangesContext.review` -> `AppModel.reviewWithCodex` -> shell pane chạy `codex review --uncommitted`, chỉ khi bấm nút, disabled khi không có file đổi; khớp ngoại lệ thứ 9 trong `docs/core-principle.md`).
- Mới: Stash. `GitSource.stash(repo:name:includeUntracked:)` (mặc định `unavailable`), `ProcessGitWrite.stash` (`git stash push [-u] [-m tên]`, `writeCommands` thêm `stash`, "No local changes to save" -> lỗi "Nothing to stash"), `SampleGitSource.stash`. `Model/ChangesStash.swift` (`StashAsk`, `StashName`, request / submit / cancel), `Views/StashDialog.swift` (DialogCard: tên mặc định `<branch> yyyy-MM-dd HH:mm`, checkbox untracked chỉ hiện khi có file untracked), nút Stash ở toolbar `ChangesView`.
- i18n: 20 key mới (`git.stash.*`, `diff.options`, `diff.opt.*`, `diff.hl.*`), en + vi, chèn trước `diff.layout.inline`.
- Token: `Size.splitComments`.

### Test thật
- Test mới: `ChangesStashSplitTests` 12 (tên stash, stash tracked / untracked, cancel, lỗi unavailable, map comment Split, lưu comment Split, pad / fold không chọn được, option, stepBlock + popup, mã F7) và `GitStashTests` 3 (args, label, mặc định unavailable): xanh.
- Chạy `swift test --filter "FeatureGitTests|OrreryBridgeTests|OrreryUITests"` (scratch build riêng): OrreryUITests 181, OrreryBridgeTests 150, FeatureGitTests 58, 0 failure (lần chạy đầu 1 test sai kỳ vọng toggle chọn dòng, đã sửa test).
- Không đổi ffi nên không chạy `cargo test -p ffi-swift`; `node scripts/mac-core.mjs`: up to date.
- Chưa chạy đủ bộ `swift test` vì `AppShellTests` (agent khác) đang vỡ compile.
- `node scripts/index-check.mjs`: ok 139 file, 0 lỗi.

### Treo / lệch spec
- Comment Split nằm ở dải dưới Split, không chèn giữa dòng: 2 pane cuộn đồng bộ bằng dòng cao cố định (`SplitSync` / `map_row`), thẻ cao biến thiên sẽ lệch. Dòng đã có comment chưa có dấu hiệu trên gutter.
- Option diff không persist (web lưu `ccm.workspace.diffOpts`); whitespace và sync chưa có UI. Chờ pref chung.
- Stash chỉ có push; Apply / Pop / Drop thuộc StashMenu P7.13 (Log). Spec ghi file `ChangesPane / CommitBox / Discard / StashDialog.swift`, thực tế giữ cấu trúc cũ `ChangesView` + `ChangesFileList` + `ChangesActions`, chỉ thêm `StashDialog`.
- Stash dùng `DialogCard` có sẵn trong Kit (không cần P5.13 mới). Tab strip / dialog chung P5.13 không bị chặn phần nào.
- F7 là Button ẩn cấp SwiftUI: chưa kiểm tay khi focus nằm trong terminal pane (rủi ro: terminal nuốt F7). Chưa mở app thật.
- Chưa có snapshot mới. Không chụp screenshot, không có ảnh tạm cần xoá.
- Build toàn gói bị chặn nhiều lần bởi file của agent khác (`WsFold` thiếu xcframework, `WorkspaceModel.dimKey`, `AppShellTests/ParkedLazyTests`); dùng scratch build riêng.

### File đã sửa / thêm (để main stage)
Sửa:
- `apps/mac/Sources/OrreryBridge/Git/GitSource.swift`
- `apps/mac/Sources/OrreryBridge/Git/ProcessGitWrite.swift`
- `apps/mac/Sources/OrreryBridge/Git/SampleGitSource.swift`
- `apps/mac/Sources/OrreryUI/Kit/SplitDiffView.swift`
- `apps/mac/Sources/OrreryUI/Theme/Tokens.swift`
- `apps/mac/Sources/OrreryUI/Resources/Localizable.xcstrings`
- `apps/mac/Sources/FeatureGit/Model/ChangesModel.swift`
- `apps/mac/Sources/FeatureGit/Model/ChangesDiffState.swift`
- `apps/mac/Sources/FeatureGit/Views/ChangesDiffPane.swift`
- `apps/mac/Sources/FeatureGit/Views/ChangesView.swift`
- `.code_index/mac-git-diff.md`, `.code_index/_meta.md`
Thêm:
- `apps/mac/Sources/FeatureGit/Model/ChangesStash.swift`
- `apps/mac/Sources/FeatureGit/Model/SplitCommentMap.swift`
- `apps/mac/Sources/FeatureGit/Views/ChangesSplitComments.swift`
- `apps/mac/Sources/FeatureGit/Views/DiffOptionsPopover.swift`
- `apps/mac/Sources/FeatureGit/Views/DiffStepKeys.swift`
- `apps/mac/Sources/FeatureGit/Views/StashDialog.swift`
- `apps/mac/Tests/FeatureGitTests/ChangesStashSplitTests.swift`
- `apps/mac/Tests/OrreryBridgeTests/GitStashTests.swift`
- `.planning/native-ui/wp/MAC-P7.7b-P7.9-report.md`
Không đụng Rust (ffi-swift, core-vm), `AppModel.swift`, `RootView.swift`, `KeyMonitor.swift`, `Icon.swift`.
