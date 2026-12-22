# PR, CI, issue, worktree trên mac (gói M3)

Theo `apps/win/src/features/{gitremote,worktree}`. Mở từ toolbar Git Log: chip CI, nút PR, Issue, Worktree. Push / stash: `mac-git-write.md`.

| File | Việc |
|---|---|
| `FeatureGit/Remote/RemoteTypes.swift` | kiểu + parse, `MergeGate`, mã lỗi sang key `m3.err.*`, `RemoteText.web` (chỉ https) |
| `FeatureGit/Remote/{RemoteModel,RemoteModel+Actions}.swift` | `ccm:gh-pr` find / base / create / merge / deleteBranch, `gh-ci` status / log / watch, `gh-issues` |
| `FeatureGit/Remote/{RemoteDialog,PrPanel,CreatePrPanel,IssuesPanel,RemoteChips}.swift` | dialog và toolbar |
| `FeatureGit/Worktree/{WorktreeTypes,WorktreeModel,WorktreeModel+Actions}.swift` | `ccm:wt-sweep` scan / remove, `wt-compare`, `wt-diff`, `wt-merge` ff / squash; tạo bằng `GitSource.addWorktree` |
| `FeatureGit/Worktree/WorktreeDialog.swift` | danh sách, session đang chạy, lý do chưa xoá được, dọn hàng loạt |
| `Router/AppModel+GitLog.swift` | nối mask, mở web, `unsaved`, `worktreeSessions()`, event `ccm:gh-event` |

## Bất biến

- Confirm do core hỏi: tạo PR, merge PR, xoá nhánh GitHub, wt-merge, wt-sweep remove. App không hỏi thêm.
- Xoá worktree: app chặn khi bẩn, core báo không eligible (chưa merge, mới dùng dưới 14 ngày, khoá, link) hoặc có session / shell pane đang ở trong đó. `busy` + `sessions` gửi kèm để core kiểm lại.
- wt-merge và remove bị chặn khi pane Files còn chữ chưa lưu trong checkout bị đụng.
- Reply cũ bị bỏ theo `seq` / `ciSeq` / `issueSeq` / `scanSeq` / `fileSeq`. `setRepo` chỉ gọi khi snapshot có `head` (reload không xoá form đang gõ).
- Không polling: tải PR khi đổi repo / nhánh, sau push, hoặc quá 60s ở lần Git Log refresh; CI theo `ci.done` sau `watch`.
- Chữ từ GitHub (issue, log, lỗi) hiện dạng chữ thường, có mask; link chỉ mở khi bấm.

Chưa có trên mac: xoá riêng worktree mới dùng gần đây (giống Windows).

Test: `FeatureGitTests/{RemoteTests,WorktreeTests}`, `AppShellTests/WorktreeCoreLiveTests` (core thật, repo tạm), scene `git-pr`, `git-worktrees`.

## Setup / cleanup / checklist / in-out / CI (M12a)

| File | Việc |
|---|---|
| `FeatureGit/Worktree/{WorktreeFlowTypes,WorktreeModel+Config,WorktreeOfferView}.swift` | `ccm:wt-config` / `wt-approve` / `wt-cleanup`, thẻ hiện nguyên văn lệnh |
| `FeatureGit/Worktree/WorktreeChecklist.swift` | `ccm:checklist` list / toggle / add / remove cho nhánh merge được |
| `FeatureTerminal/TerminalRegistry.swift::runOnStart`, `Router/AppModel+Worktree.swift` | setup chạy 1 lần trong terminal local, không lưu vào layout |
| `OrreryBridge/Git/GitRangeSource.swift`, `FeatureGit/Log/GitRange{Model,Dialog}.swift` | incoming / outgoing so upstream (không fetch) |
| `FeatureGit/Log/GitLogModel+Picture.swift` | so ảnh trước / sau của commit, dùng `PictureDiffView` |
| `Router/CiStatusChip.swift` | chip CI ở status bar, đọc `RemoteModel.ci` của Git Log đã mở, không có thì của `CiFeed` (N2) |

- Setup: lệnh luôn hiện trước, bấm mới chạy; chưa duyệt thì core hỏi thêm (`wtsetup`). Lệnh đổi so với lúc hiện thì không chạy. Lệnh có ký tự ẩn / xuống dòng bị khoá.
- Xoá: `check` mọi worktree, có cleanup thì hiện lệnh, `run`, rồi `wt-sweep remove` (core hỏi xoá). Cleanup lỗi / huỷ thì không gửi remove. Đóng dialog / đổi repo bỏ reply muộn (`flow`, `seq`).
- Test: `FeatureGitTests/{WorktreeConfigTests,GitRangeTests}`, `FeatureTerminalTests/StartupScriptTests`, `SceneSnapshotTests/M12SceneTests`.

## worktree.json, checklist script, chip (N2)

- `Worktree/{WorktreeModel+File,WorktreeConfigView}.swift`: nút worktree.json trong dialog; `wt-config` / `wt-suggest` / `wt-approve`. Trước khi approve đọc lại file, lệnh đổi thì hiện lại.
- `Worktree/WorktreeModel+Check.swift` + `FeatureTerminal/CheckRun.swift`: script hiện nguyên văn, chỉ chạy khi bấm, tab mới `-i -c`; `setCheck` running rồi pass / fail theo exit code, đóng tab thì idle. Script / HEAD đổi thì không chạy. Windows desktop không có nút chạy.
- `Router/AppModel+StatusFeeds.swift`: `CiFeed` cho chip CI khi chưa mở Git Log (tick status bar, max 1 lần / 60s); `ShellLimits` gắn chip chờ limit cho tab shell tự gõ `claude` (khớp `hub.ownerOf(pid)` với pane id).
- Changes / Git Log tự làm mới đã có sẵn (`ChangesModel+Watch`, `GitLogModel+Watch`), dừng khi pane ẩn.
