# Checkpoint, blame, so ảnh, tài khoản push trên mac (gói M2, đợt 2)

Theo `apps/win/src/features/agent/{turn,turn_hunks}.rs`, `files/filehist/blame*.rs`, `changes/pics/model.rs`, `gitlog/push.rs`.

| File | Việc |
|---|---|
| `OrreryBridge/Git/CheckpointCore.swift` | kiểu + `CheckpointLabel`, `CheckpointPair.turn` (bản Swift của `core_vm::agent_tools::turn_review`, chưa có FFI) |
| `FeatureGit/Checkpoints/{CheckpointModel,CheckpointDialog}.swift` | mở từ toolbar Changes; `ccm:cp-state/set/take/diff/file-diff/revert-hunk/restore` qua `CoreRepo` |
| `FeatureFiles/Model/BlameModel.swift` | `ccm:git-blame`; cột blame = `CodeLineStyle.notes` (`Size.blame`) |
| `FeatureGit/Model/ChangesPicture.swift`, `Views/PictureDiffView.swift` | `ccm:git-show-image` (HEAD) + `ccm:read-file`, `ImageCompare` |
| `FeatureGit/Push/GitPushAccount.swift` | `ccm:gh-repo-account(-set)`, `gh-accounts` |

## Bất biến

- `cp-revert-hunk`, `cp-restore`: core hỏi confirm, app không hỏi lại. `cp-set`: app hỏi (tắt là core xoá toàn bộ checkpoint của project).
- Revert / restore bị chặn khi pane Files còn chữ chưa lưu ở đúng file đó.
- Revert hunk chỉ ở phạm vi "turn" (cặp before / after); file đổi trong hunk thì core trả `stale`. Restore chỉ ở phạm vi "từ đó đến nay".
- Giữ thứ tự list của core, không sort lại. Core sort theo `creatordate` (giây): 2 checkpoint cùng giây có thể đảo thứ tự.
- Reply cũ bị bỏ theo `listToken` / `filesToken` / `diffToken`, `blameToken`, `token` (ảnh), `accountSeq`.
- Ảnh: chỉ Changes. Git Log chưa làm (core có `ccm:log-image`, Windows cũng chưa dùng).
- Amend: ô message rỗng thì điền message của HEAD, tắt amend mà chưa sửa thì xoá lại.

Chưa có: commit trong dialog checkpoint (dùng CommitBox), mục Turn review theo session, blame khi đang sửa, incoming / outgoing.

Test: `FeatureGitTests/GitM2bTests`, `FeatureFilesTests/BlameTests`, `AppShellTests/GitM2bCoreLiveTests` (core thật, repo tạm), scene `git-checkpoints`.
