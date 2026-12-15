# WP MC-G5 report (xong 2026-12-16)

Làm tuần tự trong main tree, chưa commit. Đường dẫn dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`. Flutter không có bản tương ứng (ý O12), nên không có parity để so.

Trạng thái: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh, 1706 test, 0 fail. Chưa thử emulator / máy thật / desktop thật.

## Hành vi

- `feature/needsyou`: 1 màn "Cần bạn" gom mọi máy chưa thu hồi, sắp theo `since` (cũ nhất trước, không có `since` xuống cuối, giữ thứ tự gốc khi bằng nhau). Nguồn dòng pane lấy từ `InboxEntry.needs()` (mới, `inbox/api`): hàng của máy đang nối đọc từ store, máy chưa nối đọc từ cache snapshot (`live = false`, ghi chú `all_inbox_stale`). Máy chưa nối mà không có hàng cache nhưng có số đếm trong `push.waiting.v1` (`PushEntry.pushedWaiting`, làm mới 15 s) thì hiện 1 thẻ tóm tắt "N việc chờ bạn (từ thông báo)", bấm mở máy.
- Tại chỗ: nút menu inline (qua `MenuAnswerer`, cửa sổ Hoàn tác 3 s, kiểm `sig`, chỉ máy live + role chat), Hoãn 15 phút (`ws.snooze`, chỉ khi live + role chat + cap `queue` + pane asked; lỗi thì toast và giữ dòng), Mở pane (Chat hoặc Terminal), nút sang All inbox (D4) ở top bar. Không bao giờ tự trả lời, mọi lệnh gửi là do chạm của chủ nhân.
- Lối vào: thanh `AllWaitingStrip` trên Home mở `NeedsYouRoute` (trước đó mở All inbox).
- Badge launcher: `LauncherBadge` đăng 1 thông báo IMPORTANCE_MIN im lặng (kênh `needs_badge`, `setNumber(count)`, ẩn trên màn khoá) khi count > 0, huỷ khi về 0. Count = số hàng live từ store khi app chạy (`NeedsYouModule.start`), và số từ push `waiting` khi app ở nền (`waitingSink`). Không đăng khi chưa cấp `POST_NOTIFICATIONS`.
- Sửa kèm: `inboxRoute(target)` chuyển vào `inbox/api` (Konsist cấm feature gọi `di` của feature khác).

## File mới

- `feature/needsyou/{api/NeedsYouApi,domain/NeedsModel,data/{NeedsSource,LauncherBadge},ui/{NeedsYouViewModel,NeedsYouScreen},di/{NeedsYouModule,NeedsYouEntries}}.kt`; `feature/inbox/api/Machines.kt`; `res/values{,-vi}/strings_needsyou.xml`.
- Test `feature/needsyou/NeedsYouTest.kt` (4 model + 4 UI + 1 badge + 4 shot). Ảnh `needs_{list_dark_en,pushed_light_en,list_light_vi,empty_dark_vi}`.

## File sửa

`feature/inbox/{api/InboxApi,domain/InboxModel,data/InboxSource,di/{InboxModule,InboxEntries}}.kt` (needs / machines / canSnooze), `core/di/AppGraph.kt`, `core/nav/AppNav.kt`.

## Còn treo

- Badge là 1 thông báo im lặng, số hiện trên launcher tuỳ hãng (Pixel chỉ hiện chấm); chưa thử máy thật. Không có tuỳ chọn tắt trong Settings (nếu cần thì thêm switch).
- `push.waiting.v1` là bản đếm theo máy do push cập nhật, có thể lệch so với store; hàng pane từ store luôn thắng.
- Snooze 15 phút cố định (QUEUE_SNOOZE_MINUTES có 15 / 60), chưa có chọn 1 giờ.
