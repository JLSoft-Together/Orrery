# WP MC-G3 report (xong 2026-12-16)

Làm thẳng trong main tree (chưa commit). Đường dẫn dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`.

Trạng thái: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh, 1368 test, 0 fail (WP này thêm 30). Ảnh Roborazzi cũ của terminal không đổi (bộ phím agent mặc định giữ đúng thứ tự cũ).

## File mới

- `feature/terminal/ui/ExtraKeysRow.kt` (hàng phím v2 + auto-repeat), `ExtraKeysSheet.kt` (chọn / sắp / bỏ / thêm / reset).
- `feature/terminal/data/AppPrefsExtraKeys.kt` (lưu DataStore, key `term.keys.agent` / `term.keys.shell`).
- `res/values{,-vi}/strings_terminal_keys.xml` (11 chuỗi).
- Test: `domain/ExtraKeysConfigTest` (10), `ui/ExtraKeysUiTest` (8), `ui/TerminalPaneViewModelKeysTest` (6), `ui/ExtraKeysScreenshotTest` (6 ảnh: `keys_row_{light,dark}_en`, `keys_sheet_{light,dark}_en`, `keys_sheet_light_vi`).

## File sửa

- `feature/terminal/domain/ExtraKeys.kt`: thêm Home / End / PgUp / PgDn / Del / Bksp, ^D ^Z ^L ^R ^A ^E, `| / ~ - >`; `repeats`; `PaneKeyKind`, `ExtraKeysConfig` (resolve, encode / decode, toggle, move), `RepeatPlan` (400 ms rồi 90 / 60 / 40 ms), `ExtraKeysLayout.of(..., tail)`.
- `feature/terminal/domain/PaneContext.kt`: `ExtraKeysStore`, `NoExtraKeysStore`.
- `feature/terminal/ui/TerminalPaneViewModel.kt`: `keys`, `keyKind`, `saveKeys`, `resetKeys`, phím `text` gửi thẳng.
- `TerminalInput.kt` (bỏ hàng cũ), `TerminalPaneScreen.kt` (callback + sheet), `di/TerminalEntries.kt`, `core/prefs/AppPrefs.kt` (`extraKeys`, `setExtraKeys`).
- Test cũ: `TerminalScreenshotTest`, `TerminalHarness` đổi chữ ký.

## Quyết định

- Bộ phím theo loại pane: agent (claude / codex) mặc định Esc, Tab, Ctrl, Alt, Shift+Tab, ^C; shell thêm ^D ^L ^R, `| / ~ -`, Home, End. Mỗi loại lưu riêng.
- Auto-repeat cho 4 mũi tên, PgUp / PgDn, Del, Bksp: giữ 400 ms rồi lặp, nhanh dần; haptic chỉ lần đầu. Phím mũi tên cố định bên phải không đổi.
- Nút chỉnh phím (icon Tune) nằm cuối danh sách cuộn.

## Còn treo

- Ở 360 dp danh sách cuộn chỉ thấy khoảng 1 phím + chevron (vốn có từ B3), nên nút chỉnh phím phải cuộn mới tới; cân nhắc dời nút ra vùng cố định hoặc long-press hàng phím.
- Chưa đo auto-repeat với IME / TalkBack trên máy thật (đã thêm semantics onClick).
