# WP MC-G4 report (xong 2026-12-16)

Làm tuần tự trong main tree, chưa commit. Đường dẫn dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`.

Trạng thái: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh, 1479 test, 0 fail. Chưa thử emulator (fake gateway chưa có cap `prompts`).

## Phạm vi

- Saved prompt có `kind:"command"` (D14) là Quick Command; prompt thường không hiện ở đây, command không hiện ở strip chat (`PromptStrip` lọc `kind != command`).
- Thanh `QuickBar` trong màn terminal (trên hàng phím phụ): chip "Lệnh nhanh" mở sheet, chip ghim chạm 1 lần là gửi vào terminal (gõ + Enter) qua `TerminalPaneViewModel.sendCommand`, đi qua danger rules như dòng gõ tay, không xoá ô nhập.
- Biến: `{branch}` lấy từ `pane.branch`; `{file}` hoặc `{tên}` bất kỳ chưa có giá trị thì hỏi bằng dialog trước khi gửi, nhớ giá trị lần trước. Body nhiều dòng ép về 1 dòng (không chạy lệnh thừa sau lưng chủ nhân). Dùng `text` desktop đã điền nếu có.
- Sheet quản lý: danh sách, ghim / bỏ ghim, thêm / sửa / xoá (role full, dùng lại editor B9 với `kind=command`).
- Ghim lưu local theo máy (DataStore `quick.pins.<machine>`).

## File mới

- `feature/quickcmd/domain/QuickCmd.kt` (lọc, ghim, `expandCommand`), `data/QuickPinStore.kt`, `api/QuickCmdEntry.kt`, `di/QuickCmdModule.kt`, `ui/QuickCmdViewModel.kt`, `ui/QuickCmdUi.kt`, `ui/QuickCmdHost.kt`.
- `feature/prompts/api/PromptsShared.kt` (typealias + wrapper cho quickcmd, vì luật Konsist chỉ cho chạm feature khác qua `api`).
- `res/values{,-vi}/strings_quickcmd.xml`.
- Test: `quickcmd/QuickCmdDomainTest` (9), `QuickCmdViewModelTest` (5), `QuickCmdUiTest` (7), `TerminalQuickCommandTest` (3), `QuickCmdScreenshotTest` (3 ảnh `quickcmd_{light,dark}_en`, `quickcmd_light_vi`).

## File sửa

- `core/prefs/AppPrefs.kt` (`quickPins`), `core/di/AppGraph.kt` (`quickcmd`).
- `feature/terminal/ui/TerminalPaneViewModel.kt` (`sendCommand`, tách `guardedLine`), `TerminalPaneScreen.kt` (slot `quickBar` + toast), `di/TerminalEntries.kt`.
- `feature/prompts/ui/PromptSheets.kt` (tham số `kind`), `PromptStrip.kt` (lọc command), `domain/PromptModel.kt` (`KIND_COMMAND`).

## Còn treo (cần desktop)

- Ghim chưa đồng bộ giữa máy: cần field tuỳ chọn `pinned` trong `prompts.save` / `prompts.list` phía desktop native.
- Desktop cần lưu `kind:"command"` qua `prompts.save` (B9 đã gửi field này; chưa xác nhận desktop giữ lại) và có thể điền sẵn `{branch}` vào `text`.
- `root` truyền null cho editor scope trong terminal (pane chưa có cwd) nên chưa chọn được scope "dự án này" cho command.
- Chưa thử emulator / desktop thật.
