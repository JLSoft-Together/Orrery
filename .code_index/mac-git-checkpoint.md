# Checkpoint, blame, so ảnh, tài khoản push trên mac (gói M2, đợt 2)

Theo `apps/win/src/features/agent/{turn,turn_hunks}.rs`, `files/filehist/blame*.rs`, `changes/pics/model.rs`, `gitlog/push.rs`.

| File | Việc |
|---|---|
| `OrreryBridge/Git/CheckpointCore.swift` | kiểu + `CheckpointLabel`, `CheckpointPair.turn` (bản Swift của `core_vm::agent_tools::turn_review`, chưa có FFI) |
| `FeatureGit/Checkpoints/{CheckpointModel,CheckpointModel+Hunks,CheckpointDialog}.swift` | mở từ toolbar Changes; `ccm:cp-state/set/take/diff/file-diff/revert-hunk/restore` qua `CoreRepo` |
| `FeatureFiles/Model/BlameModel.swift` | `ccm:git-blame`; cột blame = `CodeLineStyle.notes` (`Size.blame`) |
| `FeatureGit/Model/ChangesPicture.swift`, `Views/PictureDiffView.swift` | `ccm:git-show-image` (HEAD) + `ccm:read-file`, `ImageCompare` |
| `FeatureGit/Push/GitPushAccount.swift` | `ccm:gh-repo-account(-set)`, `gh-accounts` |

## Bất biến

- `cp-revert-hunk`, `cp-restore`: core hỏi confirm, app không hỏi lại. `cp-set`: app hỏi (tắt là core xoá toàn bộ checkpoint của project).
- Revert / restore bị chặn khi pane Files còn chữ chưa lưu ở đúng file đó.
- Revert hunk ở phạm vi "turn" (cặp before / after, lệch thì `stale`) và "từ đó đến nay" (file `M`): `cp-file-diff to:"worktree"` giữ `hash`, revert gửi `expectHash`, `changed` thì tải lại diff + báo; không có `hash` thì khoá nút. Reply về sau khi đã rời diff (`diffToken` đổi) bị bỏ. Restore chỉ ở "từ đó đến nay".
- Giữ thứ tự list của core, không sort lại. Core sort theo `creatordate` (giây): 2 checkpoint cùng giây có thể đảo thứ tự.
- Reply cũ bị bỏ theo `listToken` / `filesToken` / `diffToken`, `blameToken`, `token` (ảnh), `accountSeq`.
- Ảnh: chỉ Changes. Git Log chưa làm (core có `ccm:log-image`, Windows cũng chưa dùng).
- Amend: ô message rỗng thì điền message của HEAD, tắt amend mà chưa sửa thì xoá lại.

Chưa có: commit trong dialog checkpoint (dùng CommitBox, hoặc nút Mở Thay đổi), blame khi đang sửa.

Test: `FeatureGitTests/GitM2bTests`, `FeatureFilesTests/BlameTests`, `AppShellTests/GitM2bCoreLiveTests` (core thật, repo tạm), scene `git-checkpoints`, `git-checkpoint-worktree-hunks`.

## Turn review theo session, che secret (M13a, chuỗi `m14.turn.`)

- `FeatureGit/Checkpoints/TurnReviewDialog.swift` + `CheckpointCard` (dùng chung với dialog checkpoint); mở từ menu session ở Orbit (`Router/AppModel+TurnReview.swift`), chỉ session local có file đổi.
- `CheckpointModel.prefer` = id session: chọn checkpoint mới nhất của session đó, phạm vi turn; không có thì ghi chú `foreign`.
- `DiffMask.swift`: che theo từng dòng (kể cả khối PEM) cho turn review và diff Git Log. Revert hunk vẫn gửi patch gốc. Pane Changes không che vì stage / revert cần patch gốc.
- Test: `FeatureGitTests/{TurnReview,GitLogPicture}Tests.swift`, `AppShellTests/MacGapWiringTests.swift`, `SceneSnapshotTests/TurnReviewSceneTests.swift`.

## Checklist trước merge: xoá có hoàn tác (chuỗi `m14.wt.`)

`WorktreeModel.removeItem` giữ mục ở `removals` 6 giây rồi mới gửi `ccm:checklist remove`; đóng dialog, đổi repo, gập checklist, merge thì gửi ngay. Gửi lỗi thì mục hiện lại kèm ghi chú lỗi. App tắt trong 6 giây thì mục còn nguyên.
