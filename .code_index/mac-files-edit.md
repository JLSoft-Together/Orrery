# Sửa file trên mac (gói M1a)

Sửa + lưu file text trong pane Files, không mất chữ chưa lưu. Hành vi theo `win-files.md`. Nháp, tạo / đổi tên / xoá, xin quyền: `mac-files-drafts.md`. Chưa có: lịch sử, blame, LSP.

| File | Việc |
|---|---|
| `ffi-swift/src/editor_ffi.rs` | `EditorSessionFfi` (revision / saved / saving / failed), `editor_edit_block`, `editor_disk_change`: gọi thẳng `core-vm::editor`, không có bản luật thứ 2 |
| `ffi-swift/src/handle.rs` | `CoreHandle::confirm_quit(QuitAnswerCallback) -> bool` |
| `OrreryBridge/EditorBridge.swift` | `EditorSession`, `EditorDiskView`, `EditorRules`, `CoreHost.confirmQuit` (trả lời qua `MainHop.post`) |
| `OrreryUI/Kit/CodeEditor*.swift` | thêm `reload` (giữ dòng / cột / cuộn), `isComposing`, `focus`, `onSave` (Cmd+S khi có focus), `onBlur`, `onWindowResign`, `ranges` / `reveal`; `wrap`, `lineNumbers` mặc định tắt; `CodeEditorGutter.swift` vẽ số dòng |
| `FeatureFiles/Model/EditModel.swift` | kiểu thuần: note, confirm, leave, `AutoSavePrefs.accepts`, `SaveOutcome`, `DiskRead`, `EditGate`, args |
| `FeatureFiles/Model/FileEdit*.swift` | 1 phiên sửa: lưu, đọc lại đĩa (`+Disk`), rời file (`+Leave`), tự lưu + tìm (`+AutoSave`) |
| `FeatureFiles/Model/EditorDesk.swift` | 1 cái / app (`ToolModelCache.desk`): báo `ccm:editor-dirty`, trả `editor-save-all` / `editor-draft-flush`, phát `preview-changed`, `flush()` trước khi hỏi thoát, `marks` |
| `FeatureFiles/Model/{FilesModel+Edit,FolderWatch}.swift` | `startEdit`, `finishEdit`, `requestClose`, `close`; `ccm:watch` thư mục chứa file |
| `FeatureFiles/Views/FileEditViews.swift` | dải trạng thái + banner |
| `Router/AppModel+Editor.swift` | `gate(.close / .restore)`: cổng chung cho mọi đường đóng tab / áp layout |
| `AppShell/Core/QuitFlow.swift`, `AppController+Quit.swift` | luồng thoát |

## Bất biến

- Mọi đường bỏ tab phải qua `AppModel.gate`; không gọi `layout.close` / `layout.restore` / `toolModels.drop` trực tiếp. `gate` không đóng tab nào cho tới khi mọi file dirty đã được trả lời; Huỷ dừng cả nhóm.
- `ToolModelCache.drop` / `keepSide` không bỏ model dirty.
- Reply đọc file cũ bị bỏ khi `writes` đổi; reload đã confirm chỉ áp khi `revision` chưa đổi.
- `writes` cần `expectedMtime`; chỉ bản "Lưu lại" sau `ccm:create-entry` là không có.
- `editor-draft-flush` trả `false` khi còn file dirty chưa giữ được nháp (`mac-files-drafts.md`).
- Thoát: `shouldTerminate` trả `.terminateLater`, core hỏi (chưa lưu, rồi pane đang chạy). `hooks.quit` và peer quit là đã duyệt, không hỏi lại. Core không trả lời 45 nhịp 1s -> hộp hỏi local, mặc định Huỷ. Có chữ mới sau khi hỏi (`marks`) -> hỏi lại.
- Không gọi `NSApp.terminate` / `reply` từ trong block của main queue: queue không chạy tiếp trong run loop lồng, `MainHop` sẽ treo. Dùng `AppQuit.request` / `AppQuit.reply` (`RunLoop.main.perform`).

Test: `FeatureFilesTests/{FileEdit,AutoSave,Leave}Tests`, `AppShellTests/{EditorGate,QuitFlow,EditorCoreLive}Tests`, `OrreryUITests/CodeEditorEditingTests`, scene `files-edit-conflict`.
