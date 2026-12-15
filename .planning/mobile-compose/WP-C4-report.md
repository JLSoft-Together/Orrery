# WP MC-C4 report (xong 2026-12-16)

Làm thẳng trong main tree (chưa commit). Đường dẫn dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`.

Trạng thái: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh, 1288 test, 0 fail (WP này thêm 37 test). Chưa thử emulator (fake gateway thiếu `run.*`).

## File mới

- Domain `feature/viewers/domain/run/`: `RunModels.kt` (`RunConfigInfo`, `RunDeviceInfo`, `RunSessionInfo`, `RunLine`, `RunBoard` reducer sự kiện `run.event` session / log, max 200 dòng, lọc theo root), `RunLogModel.kt` (`RunLogLine`, `RunLogChunk`, `RunLogBuffer` max 2000 dòng, gap / restart, `markCrash`, `crashExcerpt` max 80 dòng / 6000 ký tự).
- UI `feature/viewers/ui/run/`: `RunViewModel.kt` (load `run.configs` / `run.devices` / `run.sessions`, start / stop / reload qua `ViewerActions`, role full, timeout `SLOW_COMMAND_MILLIS`), `RunScreen.kt` (chọn config / device bằng `ChoiceSheet`, nút Run, khoá role), `RunSessionCard.kt` (thẻ session, chip state, hot reload / restart / stop, khung log 220 dp tự theo đuôi), `RunLogViewModel.kt` (watch `run`, debounce 250 ms, pull `since` tối đa 12 vòng khi `more`, lọc stream, gửi crash), `RunLogScreen.kt` (chip stream, dòng crash tô đỏ, nút gửi crash, sheet chọn agent).
- API / DI: `RunRoute`, `RunLogRoute` trong `feature/viewers/api/ViewerRoutes.kt`; `feature/viewers/di/RunEntries.kt`.
- Test: `domain/RunModelTest` (10), `ui/RunViewModelTest` (13), `ui/RunScreensTest` (8, kèm `RunHarness`), `ui/RunScreenshotTest` (6).
- Ảnh Roborazzi record: `run_page_{light,dark}_en`, `run_page_light_vi`, `run_log_{light,dark}_en`, `run_log_light_vi`.

## File sửa

- `feature/viewers/di/ViewersEntries.kt`: gọi `runEntries`, `DefaultToolRoutes` thêm `ViewerTool.Run` (menu Viewer hiện mục Run).

## Quyết định / khác Flutter

- Gửi crash = ghi prompt + khối ``` vào `ChatDrafts` rồi mở chat pane (không tự gửi), dùng chung `agentPanes` của review; không kiểm role Chat (đúng như Flutter, chat tự khoá).
- Chọn device chỉ liệt kê máy `ready` (Flutter hiện cả máy offline dạng disabled).
- Dropdown Flutter thay bằng `ChoiceSheet`.

## Còn treo

- Chưa có test emulator với desktop thật (`run.*`, `run.watch`).
- Chưa có kit shot riêng cho khung log trong thẻ session khi có dòng (ảnh page chỉ thấy trạng thái chưa có log).
