# So sánh và điều hướng code trên mac (gói M8)

Theo `apps/win/src/features/{files,compare}`. Cột cây của pane Files có 4 tab Tệp / Tìm / TODO / Outline.

| File (`apps/mac/Sources`) | Việc |
|---|---|
| `FeatureFiles/Model/FinderModel.swift` | tìm chữ + TODO qua `ccm:search` (`CoreRepo` cho quyền), gộp theo tệp, bỏ tệp > 2 MB |
| `FeatureFiles/Model/CodeOutline.swift` | bản Swift của `core_vm::editor::outline` (chưa có FFI), từ dưới con trỏ, regex định nghĩa |
| `FeatureFiles/Model/FilesModel+Navigate.swift` | `jump(path:line:)`, outline, F12 / Shift+F12 |
| `FeatureFiles/Model/DocPreview.swift` | Markdown (FFI `kit_markdown_layout`), cây JSON giữ thứ tự key, chỉ mở link http(s) |
| `FeatureFiles/Model/TextCompareModel.swift` | so 2 đoạn chữ qua `FileRules.draftDiff`, max 512 KB / 10.000 dòng |
| `FeatureFiles/Views/{NavColumn,PreviewViews,TextCompareDialog}.swift` | UI |
| `FeatureGit/Worktree/{WorktreeCrossModel,WorktreeCrossView}.swift` | so 2 worktree (`wt-diff`, `wt-file-diff`, `wt-take`), mở từ dialog Worktree |
| `Router/AppModel+CodeNav.swift` | 4 lệnh trong Cmd+K, overlay `.textCompare` |

## Bất biến

- `wt-take`: core hỏi confirm (tên tệp, nhánh nguồn, checkout đích), app không hỏi thêm. Core từ chối khi tệp đích chưa commit (`dirty`) nên bản cũ còn trong HEAD.
- Trước `wt-take`: chặn chữ chưa lưu ở pane Files, tải lại worktree + diff, khác thì `stale`.
- Regex định nghĩa phải là ERE (`git grep -E`): `(?:` và `\b` kiểu `declaration_query` của core lỗi với git trên mac.
- `ccm:search` không có channel huỷ: Dừng chỉ bỏ kết quả, lệnh sau mới huỷ lệnh trước trong core.
- Reply cũ bị bỏ theo `token` / `outlineToken` / `jumpToken` / `listToken` / `patchToken`.
- F12 chỉ chạy trong editor (bản đọc không có con trỏ); ở tab Outline có menu chuột phải.

Chưa có: cây YAML, panel HTTP, quick open mới.

Test: `FeatureFilesTests/NavigateTests`, `FeatureGitTests/WorktreeCrossTests`, `AppShellTests/CodeNavCoreLiveTests` (core thật, repo tạm), scene `files-find`, `git-wt-compare`.
