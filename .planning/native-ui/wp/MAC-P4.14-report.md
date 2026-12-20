# MAC-P4.14 report (Inbox + toast + notification host, mac)

Chưa commit. Phần 1 (J/K/Enter/E/S, snooze card, Esc toast) làm ở commit ba5b6e6c; phần 2 (P4.14b) ghi dưới.

## Bảng mục spec

| Mục | Trạng thái | Chi tiết |
|---|---|---|
| INB-001 chip + popover 400 px | Làm trong gói | `Router/Shell/InboxChip.swift` ở status bar (tone, số, KeyHint), popover `InboxPanel` (`FeatureInbox/Views/InboxSections.swift`) `arrowEdge: .top` mở lên trên, rộng `Dim.Inbox.panelWidth`; nút "Mở trang" vào trang Inbox. Phím Cmd+I / rail vẫn mở trang (giữ nguyên bản đang chạy). Chip chưa ở title bar |
| INB-002 nhóm có tiêu đề | Làm trong gói | `InboxSection` answer / clash / error / note / done, card waiting lấy section từ `CoreInboxItem.group` của core; sort section rồi kind rồi thời gian; header icon + chữ + màu + số. Clash và note chỉ hiện khi core đưa item vào `inbox` của terminal đang waiting; gộp lỗi theo reason (failed / loop / checks / stuck) chưa có vì mac build card từ terminal, chưa từ `InboxItem` core |
| INB-003 hàng Inbox | Có sẵn | card, nút Xem thay đổi / Review / Snooze / Dismiss |
| INB-004 bàn phím + toast undo | Có sẵn + làm trong gói | phím từ commit trước; mới: toast Hoàn tác sau E / nút Dismiss (`restore`) và sau S / nút Snooze (`snooze(minutes: nil)`), `AppModel+InboxUndo.swift`. Chưa có thao tác "done" riêng trong Inbox mac nên không có undo cho nó |
| INB-010 Ctrl+Option+Q | Có sẵn | `CommandId.answerNext`, `jumpToNextAnswerable`, menu View; terminal focus phím không Cmd nên đi qua; chip hiện KeyHint khi có pane đang hỏi |
| NTF-005 badge | Có sẵn (kiểm lại) | core `host-core/services/badge.rs` dùng `core-vm::notify::badge` rồi hook `badge` -> `DockController.setBadge` (AppController:235) |
| NTF-003 gom 8 s | Còn treo | `core-vm::notify::grouping` chưa có export trong ffi-swift (chỉ golden Rust). Mac dùng `NotifyPolicy` coalesce + `threadIdentifier` sẵn. Cần: thêm export ffi `notify_group_*` rồi nối `Notifier` |
| Snapshot `inbox` | Chờ chủ nhân duyệt | Scene `MonitorSceneTests` inbox đổi bố cục (tiêu đề section); chưa ghi baseline mới trong gói này, cần chạy `ORRERY_SNAP_RECORD=1` rồi duyệt |

## File
- `FeatureInbox/Model/InboxBuilder.swift` (`InboxSection`, `InboxCard.section`), `InboxModel.swift` (`sections`, `restore`, `lastInputs`).
- `FeatureInbox/Views/InboxSections.swift` (mới), `InboxView.swift` (`InboxActions.dismissed`, dùng `InboxSectionView`, `InboxKeyHandling`).
- `Router/Shell/InboxChip.swift` (mới), `Router/Shell/ShellChrome.swift` (`inboxOpen`), `Router/StatusBarView.swift`, `Router/AppModel+InboxUndo.swift` (mới), `Router/RootView.swift` (dùng `app.inboxActions`).
- `OrreryUI/Theme/Dim+Inbox.swift` (mới). i18n en + vi: `inbox.section.*`, `inbox.toast.*`, `inbox.chip`, `inbox.chip.help`, `inbox.openPage`.
- Test mới: `FeatureInboxTests/InboxSectionTests` (4).

## Kiểm
- `index-check` ok, `mac-arch-check` 25 vi phạm (max 25).
- Target FeatureInbox + Router build ok; FeatureInboxTests 18 test 0 fail (chạy qua xctest trực tiếp). Full suite chưa chạy được: `KeyMonitor.swift:172` (gói P5.13) gọi `renameFocusedTab` đang internal nên AppShell lỗi build, ngoài phạm vi gói này.
- Không gửi notification thật, không chạy app, không screenshot. Scratch build đã xoá.
