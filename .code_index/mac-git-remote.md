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

Chưa có trên mac: chip CI ở header / rail, file cấu hình worktree (setup / cleanup, duyệt), xoá riêng worktree mới dùng gần đây (giống Windows).

Test: `FeatureGitTests/{RemoteTests,WorktreeTests}`, `AppShellTests/WorktreeCoreLiveTests` (core thật, repo tạm), scene `git-pr`, `git-worktrees`.
