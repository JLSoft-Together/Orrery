# WP MC-G6 report (xong 2026-12-16)

Làm thẳng trong main tree (chưa commit). Đường dẫn dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`.

Trạng thái: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh, 1373 test, 0 fail (WP này thêm 5). Không có màn mới nên không có ảnh Roborazzi mới.

## Đã có từ trước (A4 / A7 / B1 / B4b), giữ nguyên

`CalmTracker` (deadline chờ 3 s, `remote/link/CalmLink.kt`) đã dùng cho Home, Workspace, Chat; banner có countdown "thử lại sau Ns, lần k" và nút "Thử ngay" gọi `MachineConnection.retryNow()` (reset `failures`, đánh thức backoff); store giữ state cũ và đánh dấu `stale` khi link rớt.

## Khoảng trống đã vá

- `core/kit/CalmBanner.kt` (mới): `rememberCalmLink` + `CalmConnectionBanner` (banner chỉ hiện sau deadline chờ 3 s, rớt < 3 s không nháy; Offline / Revoked / ProtoTooOld hiện ngay).
- `feature/terminal/ui/TerminalPaneScreen.kt` và `feature/queue/ui/QueueScreen.kt`: đổi `ConnectionBanner` trần sang `CalmConnectionBanner` (trước đó nháy ngay khi rớt).
- `feature/home/domain/HomeModel.kt`: dòng "Dữ liệu cũ HH:mm" của thẻ máy chỉ hiện khi link đã thật sự hiện lỗi (trước đó hiện ngay khi `stale`, nháy lúc rớt ngắn).
- Test: `core/kit/CalmBannerTest` (4), `HomeDomainTest.oldDataLineWaitsForTheCalmGraceBeforeAppearing` (1).

## Còn treo

- Máy mở màn lúc đã offline từ trước vẫn đợi 3 s mới thấy banner (tracker mới theo màn).
- `ChatReconnect` giữ logic calm riêng (kèm dòng "đã nối lại"), chưa gộp vào `CalmConnectionBanner`.
- Chưa thử kịch bản tắt / bật Wi-Fi trên máy thật.
