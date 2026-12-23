# MAC-C5: 4 lỗi reviewer (mac + core)

Cả 4 lỗi có thật khi đọc code. Test viết trước, đã thấy đỏ, rồi sửa.

## Đã đổi

1. Gỡ trước khi đăng.
   - `apps/mac/Sources/FeatureNotify/NoticeQueue.swift` (mới): hàng đợi tuần tự, `post` / `withdraw` đồng bộ, `flush`.
   - `FeatureNotify/CoreNotices.swift:58-68`: `post(notice:)` và `withdraw(tag:)` vào hàng đợi; phần đăng / gỡ thật là `deliver` / `remove`. `Notifier.swift` tạo hàng đợi trong `init`.
   - `AppShell/AppController.swift:238`, `AppController+Notifier.swift`: gọi thẳng, bỏ `Task { await ... }`.
2. `waiting` bị giữ là mất hẳn: chỉ cộng `+N` nếu cùng project còn sự kiện khác sau cửa sổ.
   - `Notifier.swift`: giữ `waiting` bị `.hold` trong `deferred`, `releaseHeld` + timer báo bù khi cửa sổ mở.
   - `NotifyPolicy.swift`: `release`, `wait`, `NotifyTracker.status`. Giới hạn 3 / 60s giữ nguyên.
3. Bản ở Applications bị xoá.
   - `AppShell/Core/Relaunch.swift`: `arm` nhận `ready`; không ready thì `movedTo` nil, restart bản đang chạy, không gọi `opened` (không đụng Trash).
   - `Lifecycle/MoveToApplications.swift` (`runnableBundle`), `SystemMoveEnv.swift`, `AppController+Move.swift`: `MoveEnv.runnable`.
4. Mật khẩu trong tên lệnh.
   - `apps/core/crates/host-core/src/services/shell_notice.rs`: `hide_logins` che `curl -u/-U/--user/--proxy-user` (cả dạng dính, gộp cờ, có ngoặc, trong `sh -c '...'`) và `-p<pass>` của `mysql`, `mysqldump`, `mysqladmin`, `mariadb`, `mariadb-dump`. Giữ tên user. Không sửa `core-desk/src/claude/mask.rs`.

## Số thật

- Test đỏ trước khi sửa: `NoticeQueueTests` + `HeldWaitingTests` 5 test fail (8 assert), `MoveCancelTests` 2 test mới fail (3 assert), Rust 1 test fail (mật khẩu curl còn nguyên). Test `runnableBundle` và `testACopyThatCannotRunIsNotUsed` viết cùng lúc sửa vì cần API mới.
- `node scripts/index-check.mjs`: 2 lỗi vượt cỡ có sẵn (`CLAUDE.md`, `.code_index/_meta.md`), gói này không sửa 2 file đó.
- `cargo test --locked -j 4 -p host-core -p layer-rules`: 1430 pass, 0 fail.
- `cargo clippy -p host-core --all-targets -- -D warnings`: sạch.
- `CARGO_BUILD_JOBS=4 node scripts/mac-core.mjs`: xong.
- `swift build --build-tests -j 4`: xong; còn warning có sẵn ở file ngoài gói (vd `FeatureDisk/Tools/MoveView.swift`).
- `full-test.sh`: 20 / 20 bundle, 2571 test, 0 fail.
- `node scripts/native-arch-check.mjs`: 0 vi phạm.

## CHƯA KIỂM

- Chạy app thật: hộp xin quyền thông báo, thứ tự đăng / gỡ trên Notification Center thật (`UserNotificationPoster` không có test, chỉ `NoticeQueue`).
- Timer báo bù khi máy ngủ / App Nap.
- Luồng chuyển vào Applications thật.

## Đánh đổi

- `waiting` báo bù không vào thông báo gom nhóm, và bị bỏ nếu lúc đó app đang ở trước.
- Che mật khẩu chỉ nhận tên lệnh viết thẳng (không qua alias, biến); `docker run mysql -pX` cũng bị che dù là cờ của lệnh trong container.

## Báo Windows

- `shell_notice_title` hiện chỉ `ffi-swift` gọi, `apps/win` không dùng, không cần làm gì.
- Nếu Windows cũng giới hạn thông báo `waiting` trong khi core bỏ `job`, cần soát cùng lỗi 2 (chưa kiểm `apps/win`).

## Commit message đề xuất

fix(mac): keep notice order, tell held waiting sessions, skip a deleted app copy, hide curl and mysql passwords
