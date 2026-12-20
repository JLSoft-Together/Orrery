# MAC-P7.19 report (ghi chú theo dòng trên diff + Gửi cho agent, O10)

## Làm gì
- Mac đã có sẵn chọn dòng ở gutter, ô nhập ghi chú, `CommentBar` gửi vào pane agent qua `PaneInput.insert` (bracketed paste, không Enter). Gói này nối với core P7.17 và thêm phần còn thiếu.
- ffi mới `apps/core/crates/ffi-swift/src/git_diff_notes.rs`: `git_diff_notes_prompt` bọc `core_vm::diff_comments::notes_prompt` (file:dòng, trích code, secret mask, max 8000 UTF-16, nhãn dòng đã xoá), `git_diff_notes_limits`. Đăng ký ở `lib.rs`. Không sửa core-vm.
- `apps/mac/Sources/OrreryBridge/Git/DiffNotesCore.swift`: `DiffNotesCore.prompt`, `DiffNoteInput`.
- `apps/mac/Sources/FeatureGit/DiffNotes.swift`: `DiffNotesPrompt.build` (CommentsModel.prompt / send dùng thay prompt Swift cũ, cũ còn lại cho test), `DiffNotesList` (danh sách ghi chú ở đầu diff, thu gọn, bấm mở file, xoá).
- `Model/DiffComments.swift`: `DiffComment.removed: Bool?`; `Model/CommentsModel.swift:52`: ghi chú chỉ trên dòng xoá gắn `removed`. JSON đã lưu cũ decode được.
- `OrreryUI/Kit/CodeLineRow.swift`: hover gutter hiện nút "+" (`kit.diff.note.add.<id>`), bấm = chọn dòng mở ô ghi chú (Shift = khoảng). `Views/ChangesDiffPane.swift`: gắn `DiffNotesList` trên diff.
- Localizable.xcstrings: `comments.prompt.head|removed|more|range`, `comments.list.show|hide`, `comments.add.help` (JSON.parse ok).
- Hạn chế: core DiffNote chỉ 1 dòng, nên khoảng dòng đi qua tiền tố `(lines a-b)` trong text ghi chú.

## Test
- `cargo test --locked -j 4 -p ffi-swift git_diff_notes`: 3 pass.
- `node scripts/mac-core.mjs` sinh lại OrreryFFI (OK).
- `swift build --build-tests -j 4`: OK.
- `swift test --skip-build --filter FeatureGitTests`: 65 test, 63 pass; 2 fail là `GitLogSnapshotTests.testGitLog` (orrery-dark / light), không thuộc gói này (git log, nghi do theme / font đổi của gói song song). `DiffNotesTests` 7/7, `GitWriteFlowTests` 8/8.
- OrreryUITests + OrreryUISnapshotTests + OrreryBridgeTests: 151 pass.
- Không thêm snapshot mới (nút + chỉ hiện khi hover); E2E `diff-notes-prefill` chưa làm.

## Treo
- Duyệt `GitLogSnapshotTests` lệch (ngoài gói).
- Chưa kiểm bằng mắt nút + (không chạy app).
