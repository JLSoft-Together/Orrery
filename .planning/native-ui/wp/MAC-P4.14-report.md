# MAC-P4.14 report (Inbox + toast + notification host, mac)

Chưa commit.

## Có sẵn từ trước (kiểm lại, không viết bản thứ 2)
- `FeatureInbox` (InboxBuilder, InboxModel, InboxView): card theo máy / session, trả lời bằng nút qua `AnswerSink` (ngoại lệ 6), note role, dismiss.
- `FeatureNotify`: `NotificationText` mask + 120 ký tự, `NotifyTracker` / `NotifyPolicy` (3 / phút / project, security bỏ qua limit, coalesce), `Notifier` + `UserNotificationPoster` (UNNotificationCategory, `UNTextInputNotificationAction` reply, `threadIdentifier`), `NoticeReplyText.clean` (1 dòng, max 2000), `CoreNotice` + `NoticePlanner` (tối đa 4 action, category băm + registry 32), `TrayItems` (`TraySummary` max 8, `AttentionGate` bounce), status item + dock trong `AppShell`.
- Toast lõi: `OrreryBridge/CoreToasts.swift`, `OrreryUI/Kit/CoreToastCard.swift` (hold khi hover, announce `A11yAnnounce`), `AppModel+CoreToasts`. Stack max 3 do hub lõi giữ.
- Toast reply chỉ ghi pane sau khi chủ nhân gõ + gửi (`onReply` / `onNoticeReply` qua `FfiNoticeReply`, kiểm stamp), đúng ngoại lệ 10.

## Làm mới
- `FeatureInbox/Model/InboxModel.swift`: `selectedId`, `select`, `move`, `selectedCard`, `nextAnswerable(after:)`; dismiss dời selection sang thẻ kề; selection tự xoá khi thẻ biến mất.
- `FeatureInbox/Views/InboxView.swift`: INB-004 J / K / mũi tên, Enter mở pane, E dismiss, S snooze 15 phút, Esc bỏ chọn rồi đóng trang; gợi ý phím hiện sau phím đầu tiên; nút Snooze trên card (session local); thẻ chọn vẽ viền accent (`Card(selected:)`); `InboxActions.snooze/close`; `InboxKeys.dismissable`. kitID `kit.inbox.panel`, `kit.inbox.hint`, `kit.inbox.<cardId>` (+ `.snooze`, `.dismiss`).
- `Router/RootView.swift`: nối `snooze` (`app.snooze(_, minutes: 15)`) và `close` (về workspace).
- TST-001 Esc: `AppShell/Menu/KeyMonitor.swift` (`KeyContext.toastOpen`, `.dismissToast`, không bắt khi capturing / terminal / modal / có modifier), `AppModel+CoreToasts.dismissTopCoreToast`.
- i18n en + vi: `inbox.snooze`, `inbox.hint`.

## Test
- Mới: `FeatureInboxTests/InboxSelectionTests` (5), `AppShellTests/KeyRouterToastEscapeTests` (2).
- `node scripts/mac-core.mjs` ok; `swift test` toàn bộ: 102 test 0 fail (lần chạy trước khi CodeSign đụng build của agent khác); lần chạy lọc `InboxSelectionTests` bị `CodeSign ... failed` do build song song, xem mục cuối báo cáo chat.
- Không gửi notification thật, không screenshot, không chạy app.

## Treo / lệch spec
- INB-010 phím Ctrl+Option+Q: model `nextAnswerable` đã có + test, chưa thêm `CommandId` (Shortcuts.swift dùng chung).
- INB-004 S: chưa có toast Hoàn tác sau snooze.
- INB-002 nhóm theo lý do (clash / ghi chú MCP) và INB-001 popover neo chip: mac giữ trang Inbox (rail), chưa thành panel 400 px.
- NTF-003 gom 8 s và NTF-005 badge theo `taskbarBadge`: logic hiện ở `NotifyPolicy` / `AttentionGate`, chưa nối golden core-vm qua ffi-swift (chưa có export).
- Snapshot `inbox`, `toast`: chưa thêm snapshot mới.
- Spec ghi đích `FeatureMonitor/Inbox`, `OrreryUI/Kit/Toast`, `OrreryBridge/{Notify,Badge,StatusItem}`: thực tế `FeatureInbox`, `FeatureNotify`, `OrreryUI/Kit/CoreToastCard`, `AppShell/{Dock,StatusItem}`.
