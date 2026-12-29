# Nháp, tạo / đổi tên / xoá, xin quyền trên mac (gói M1b)

Theo `apps/win/src/features/files/{drafts,entry}*`. Sửa file cơ bản: `mac-files-edit.md`.

| File (`FeatureFiles`) | Việc |
|---|---|
| `Model/DraftQueue.swift` | hàng đợi theo owner (FIFO, gộp write chờ), `seq` chung 1 app, `gone`, `then` xoá nháp cũ sau khi ghi ok |
| `Model/FileDraft.swift` | `FileEdit`: idle 2 s / cap 10 s, ghi / xoá / giữ / khôi phục, `draftRefusal` |
| `Model/DraftCenter.swift` | 1 cái / app (`desk.drafts`): thông báo lúc mở app, danh sách nháp |
| `Model/DraftOffer.swift` | banner khi mở file: Khôi phục / So sánh / Bỏ (2 lần bấm), `offerToken` bỏ reply muộn |
| `Model/{EntryModel,FilesModel+Entry}.swift` | form tên, trash; `desk.dirtyWithin` xét mọi pane; `desk.renamed / removed` |
| `Model/FilesModel+Access.swift` | `ccm:request-access` cho sửa / lưu / tạo bị `denied` |
| `Views/{DraftViews,EntryViews}.swift` | banner, diff, dialog danh sách, thanh form, menu chuột phải |
| `ffi-swift/src/files_ffi.rs`, `OrreryBridge/FilesBridge.swift` | `explorer_menu` / `explorer_key` (mac = true), `is_secret_path`, `text_diff` |

## Bất biến

- Xoá nháp chỉ khi: lưu xong và sạch, nạp lại đĩa, Bỏ thay đổi (`proceed`), Bỏ nháp, hoặc chữ trở về đúng bản trên đĩa. `detach` không xoá.
- Mỗi editor 1 owner; khôi phục thì đổi owner mới, nháp cũ chỉ xoá sau khi nháp mới ghi ok. Không xoá nháp của owner còn sống.
- `editor-draft-flush` -> `keepDrafts()`: `true` chỉ khi mọi file dirty đã được giữ, hạn 800 ms (core chờ 1 s).
- Thoát app cũng gọi `keepDrafts` trước khi hỏi; chọn Bỏ lúc thoát thì nháp còn, mở lại sẽ được báo (giống Windows).
- `LocalFileSource.list` trả path ghép từ `dir` đã hỏi (không phải path đã resolve symlink): cây, `openPath`, dirty check so cùng một kiểu.
- Viewer đọc file bằng FileManager nên không bị core chặn; nút xin quyền chỉ hiện khi core trả `denied` (Sửa, Lưu, tạo / đổi tên / xoá).
- Menu hàng cây có "Mở trong Finder" (`EntryViews.swift::EntryMenu`, `activateFileViewerSelecting`).

Test: `FeatureFilesTests/{Draft,Entry}Tests` (channel giả trong `EditSupport.swift`), scene `files-draft-offer`.
