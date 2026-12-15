# WP MC-D4 report (xong 2026-12-16)

Làm tuần tự trong main tree, chưa commit. Đường dẫn dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`.

Trạng thái: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh, 1654 test, 0 fail. Chưa thử emulator / máy thật / desktop thật.

## Hành vi

Port `ui/workspace/{inbox_page,all_inbox_page}`, `ui/model/{inbox_model,all_inbox}`, `remote/away_*`, `ui/away/*`, `sleep/*`.

- `feature/inbox`: `InboxModel` (domain, parse workspace riêng gồm `inbox.file` / `inbox.peer` / `menu`), `buildInboxRows` (chế độ inbox dùng `inbox.reason`, chế độ attention suy từ rail), `groupInboxRows`, `mergeInbox` (sắp theo nhóm -> `since` -> thứ tự máy; chế độ attention bỏ nhóm done; `hidden` theo key `machine|pane|signature`). Inbox mỗi máy thay `ComingSoon` ở tab Inbox của workspace, nút hàng đợi (`graph.queue.OpenButton`) chuyển lên top bar của Inbox, bỏ `headerAction` tạm của B6. All inbox (`AllInboxRoute`, mở từ `AllWaitingStrip` trên Home): mọi máy chưa thu hồi, máy chưa nối dùng snapshot cũ + dòng "Old data", `host.setLive` mở thêm máy khi vào màn và trả lại khi thoát; nút menu inline chỉ khi live + role chat + pane asked, qua `MenuAnswerer` (cửa sổ Hoàn tác 3 s, kiểm `sig`), trả lời xong ẩn dòng. Shimmer khi chưa có workspace.
- `feature/away`: `AwaySummary` / `AwayMark` / `computeAway` (đúng luật Flutter: gap 30 phút, partial, done / waiting / failed / sub-agents / compact), `AwayTracker` (leave / back / evaluate / dismiss, lưu `away_marks.json` atomic trong `filesDir`), `AwayController` (lọc theo nhóm, ids theo máy). `AwayModule` đọc feed từ `RemoteHost` (chỉ coi là tươi khi `!stale && !fromCache`), `peek` máy chưa nối, theo dõi store khi còn pending, `back()` / `leave()` theo foreground. Card + chip nằm ở slot `top` của Chat home (`ChatHomeFull(away = graph.away)`), bấm chip lọc danh sách theo terminal (`ChatHomeViewModel.setAwayIds`), nút "Seen" ẩn card.
- `feature/sleep`: `SleepRules` (config `sleep.cfg.v1`, `inSleep` qua nửa đêm, `nightEnd`, `nightKey`, `isQuietPush`, `NightTally` `sleep.log.v1`, `summarizeNight`), `SleepDigest` (note / settle / pending / refresh / clear, key `sleep.sent.v1`), `AlarmDigestScheduler` + `SleepDigestReceiver` (AlarmManager `setAndAllowWhileIdle`, kênh `sleep_digest`, id 7012, tap mở `orrery-remote://sleep` qua D3), tile trong Settings (`SettingsExtras.sleep`: switch, giờ bắt đầu / kết thúc bằng TimePicker, giữ alert waiting / error).
- Nối push: `PushInbox` nhận `onKind` (ghi tally sleep mọi kind, trước khi lọc clear) và `quietOf` (đặt `PushNotice.quiet` => kênh `attention_quiet`, thay `quiet` luôn false của D1/D2); `PushEntry.pushedWaiting` cho digest đếm waiting.

## File mới

- `feature/inbox/{api/InboxApi,data/InboxSource,domain/InboxModel,ui/{InboxParts,InboxViewModel,InboxScreen,AllInboxViewModel,AllInboxScreen},di/{InboxModule,InboxEntries}}.kt`
- `feature/away/{api/AwayEntry,domain/AwaySummary,engine/{AwayTracker,AwayController},data/FileAwayStore,ui/AwayCard,di/AwayModule}.kt`
- `feature/sleep/{api/SleepEntry,domain/SleepRules,engine/{SleepDigest,SleepController},data/AlarmDigestScheduler,ui/{SleepTile,SleepViewModel},di/SleepModule}.kt`
- Test: `feature/sleep/{SleepTest,SleepUiTest}` (13 + 6 shot/UI), `feature/away/{AwayTest,AwayUiTest}` (10 + 4), `feature/inbox/{InboxModelTest,InboxUiTest}` (4 + 7). Ảnh mới: `inbox_{list_dark_en,empty_light_en,list_light_vi}`, `all_inbox_{list_dark_en,list_light_vi}`, `away_{card_dark_en,selected_light_en,card_light_vi}`, `sleep_{on_dark_en,off_light_en,on_light_vi}`.

## File sửa

`core/di/AppGraph.kt`, `core/nav/AppNav.kt`, `feature/chat/{di/ChatEntries,ui/ChatHomeSend,ui/ChatHomeViewModel,ui/ChatHomeUi}.kt`, `feature/push/{api/PushEntry,di/PushModule,engine/PushInbox}.kt`, `feature/settings/{api/SettingsApi,ui/SettingsScreen}.kt`, `AndroidManifest.xml` (receiver digest).

## Còn treo

- Digest dùng AlarmManager không `SCHEDULE_EXACT_ALARM` (inexact, như Flutter); alarm mất sau khi khởi động lại máy cho tới lần mở app kế (`sleep.sync` lúc foreground), chưa có `BOOT_COMPLETED`.
- Sleep tile của Flutter nằm trong settings_body; Android đặt ngay dưới mục Push.
- Away chỉ hiện ở Chat home (như Flutter); máy không bật chat (Workspace) không có card.
- Chưa thử `host.setLive` nhiều máy với desktop thật; `inbox.file` / `inbox.peer` (clash) chưa có fixture thật.
- Chưa có Quick Settings tile "sleep" riêng (tile hiện có là tile waiting của D2); nếu cần tile cho sleep thì làm WP riêng.
