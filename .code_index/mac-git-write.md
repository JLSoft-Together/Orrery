# Push, amend, stash, discard all, lịch sử file trên mac (gói M2, đợt 1)

Theo `apps/win/src/features/gitlog/{push,push_model,stash}.rs`, `vm/git_write.rs`, `features/files/filehist/history.rs`. Diff: `mac-git-diff.md`. Sửa file: `mac-files-edit.md`.

| File | Việc |
|---|---|
| `OrreryBridge/Git/CoreRepo.swift` | gọi channel core theo repo: `denied` -> `ccm:log-refs` (đăng ký) -> `ccm:request-access`; `HubChannels` bọc `ChannelHub` |
| `OrreryBridge/Git/ProcessGitDanger.swift` | `root` / `head` / `stamp` / `discardGroup` / `markResolved`, chuyển vào Trash (inject `trash` cho test) |
| `FeatureGit/Push/{GitPushModel,GitPushDialog}.swift` | `ccm:git-push-preview` / `git-push`, form theo `push_model.rs`, secret stop + Vẫn push, không force |
| `FeatureGit/Model/ChangesDanger.swift` | Discard all / staged, mark resolved, amend (`ccm:git-can-amend`, `git-commit` amend: core tự hỏi) |
| `FeatureGit/Model/ChangesStashList.swift`, `Views/StashListDialog.swift` | `ccm:git-stash` list / apply / pop / drop (drop: core tự hỏi) |
| `FeatureFiles/Model/HistoryModel.swift`, `Views/HistoryViews.swift` | `ccm:lh-list` / `lh-read`, khôi phục = `file-write` + `expectedMtime` + `requireHistory` |
| `Router/AppModel+{Tools,GitLog}.swift` | nối `channels`, `unsaved` = `EditorDesk.unsaved(under:)` (so theo đường dẫn đã resolve symlink), pref `secretGuard` |

## Bất biến

- Thao tác đụng working tree (discard file / hunk / block / all, stash push / apply / pop, switch, update branch hiện tại, khôi phục) bị chặn khi pane Files còn chữ chưa lưu trong phạm vi.
- Mỗi thao tác mất dữ liệu 1 confirm: app hỏi discard và khôi phục; core hỏi amend và stash drop.
- Discard untracked / file mới chuyển vào Trash, không `git clean`.
- Discard đã stage: file đang có trên đĩa vào Trash trước khi restore. File chỉ bị xoá khỏi index (`git rm --cached`) hoặc tên cũ của rename được tạo lại thì chỉ bỏ stage, không ghi đè.
- Discard all chụp `stamp` từng file lúc hỏi; file đổi sau đó thì bỏ qua và báo lỗi. Conflict và repo lồng (path kết thúc `/`) không nằm trong phạm vi.
- Reply preview / stash / history cũ bị bỏ theo `seq` / `stashSeq` / `historyToken`.

Chưa có trên mac: blame, so ảnh, checkpoint / turn review, incoming / outgoing, chọn tài khoản GitHub trong dialog push.

Test: `FeatureGitTests/ChangesDangerTests`, `AppShellTests/GitCoreLiveTests` (core thật, repo + bare remote tạm, cả vòng nháp), scene `git-push`, `files-history`.
