# MAC-A4: báo cáo

## Đã làm

Đường dẫn tính từ `apps/mac/Sources`.

| Mục | File | Nội dung |
|---|---|---|
| Hoàn tác lấy file | `FeatureGit/Worktree/WorktreeCrossModel.swift` (`take`, `undoTake`, `undos`), `WorktreeCrossView.swift` (`takeButton`, `undoRow`) | Nút Hoàn tác gọi `ccm:wt-take-undo`; `undoDeletes` thì nút đỏ + cảnh báo xoá file; `changed` và lỗi khác giữ nút, `expired` / `stale` bỏ nút; câu riêng cho `skip-worktree`, `assume-unchanged` |
| Xoá file chỉ có ở đích | cùng file | File `D` có nút "Xoá ở {branch}", gửi `delete: true` như Windows; core hỏi (`takedelete`), app không hỏi thêm |
| Checkpoint so file đang sửa | `FeatureGit/Checkpoints/CheckpointModel+Hunks.swift` (mới, tách vì model quá 300 dòng), `CheckpointModel.swift`, `CheckpointDialog.swift` | Phạm vi "từ đó đến nay" có nút Hunk cho file `M`: `to:"worktree"`, giữ `hash`, gửi `expectHash`; `changed` thì tải lại diff + báo |
| Ghi chú không đè | `FeatureAgentTools/Notes/ProjectNotesModel.swift` | Gửi `expectedMtime`; `conflict` thì giữ chữ đang gõ, cho dùng bản đang lưu hoặc ghi đè (UI có sẵn) |
| Chuỗi | `OrreryUI/Resources/Localizable.xcstrings` | 13 key en + vi |

## Tiêu chí: 4/4 theo test model

1. Đạt. Hộp hỏi `takedelete` thật của core: CHƯA KIỂM, test dùng channel giả, không chạy app.
2. Đạt. `hash` / `expectHash` với core thật: CHƯA KIỂM trong gói này (không thêm live test).
3. Đạt. `expectedMtime` với core thật: CHƯA KIỂM, cùng lý do.
4. Đạt: đang lấy thì khoá chọn worktree / file; reply lấy file về muộn chỉ lưu token undo; reply revert về sau khi rời diff bị bỏ.

## Test

- `swift test -j 4 --filter "FeatureGitTests|FeatureAgentToolsTests|SceneSnapshotTests"`: 378 test (208 + 76 + 94), 0 fail, 1 skip (`GitLogFixB11eTests testKeysIgnoredWhenTerminalOrHiddenViewHoldsFocus`).
- `lint-ui-strings`, `lint-feedback`, `native-arch-check`: 0 lỗi.
- `index-check`: 2 lỗi cỡ file `CLAUDE.md`, `.code_index/_meta.md`, không thuộc gói (không sửa 2 file này).

## Ảnh baseline cần chủ nhân duyệt

`apps/mac/Tests/SceneSnapshotTests/baseline/`: mới `git-worktree-take-undo--*`, `git-checkpoint-worktree-hunks--*`; ghi lại `git-checkpoints--*` (thêm nút Hunk; `fixedSize` để nút Khôi phục không bị cắt chữ). Đã mở xem bản light của take-undo và checkpoints, bản dark của worktree hunks.

## Rủi ro còn lại

- Token undo giữ trong model so sánh: đóng phần so sánh hoặc dialog là mất nút (Windows cũng giữ trong view). Câu hint ghi đúng như vậy.
- Core không kiểm `expectedMtime` khi file ghi chú chưa tồn tại (`mtimeMs: null`); lúc đó chỉ còn bước đọc lại trước khi ghi.
- Revert hunk lỗi về sau khi user đã rời diff thì không hiện thông báo.
