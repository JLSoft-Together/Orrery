# mac adopt: Mở trong Orrery (MAC-A1)

Contract `ccm:session-adopt` / `ccm:session-adopt-event`: `docs/claude-code-integration.md` §11ay. Mẫu Windows `apps/win/src/{vm/adopt,app/root_adopt}.rs`.

## File
- `OrreryBridge/Adopt.swift`: `AdoptChannel` (args, `errorCode`, `reasonKey`), `AdoptPlan`, `AdoptStarted`, `AdoptFlow`, `AdoptState` (external + flow sống; thuần).
- `OrreryBridge/ChannelEventBridge.swift::forwarded`: thiếu tên event ở đây thì FFI `EventTap` bỏ event, core không cần sửa.
- `Router/AdoptController.swift` (nằm trên `paneRequests.adopt`, vì `AppModel.swift` hết chỗ), `Router/AppModel+Adopt.swift` (sync, ask, confirm, cancel, mở pane, thông báo).
- UI: `FeatureRail/Views/RailRowView.swift` (tag / nút), menu `sessionMenu` (`AppModel+Orbit`), header pane (`PaneHeadSlot.adopt`, `PaneHeaderInfo.external`, `hooks.adopt`), Inbox (`InboxModel.external`), `FeatureWorkspace/{Model/AdoptCopy,Views/AdoptBanner}.swift` trong `SignalBanners`.
- Thông báo: `NotifyInput.external` -> `OutgoingNotification.adopt` (category `orrery.external`, thay ô trả lời vì không có pane để gõ), `Notifier.onAdopt`.

## Invariant
- `AdoptState.finished`: flow đã `open` / `canceled` / `failed` bỏ mọi event + reply sau đó, nên mỗi flow mở đúng 1 pane.
- Seed `list` chỉ ghi khi `externalRevision` không đổi từ lúc gọi; seed `flows` không đè flow đã biết.
- Sync chạy ở frame core đầu tiên (`AppModel+Core`), lỗi thì thử lại ở frame sau.
- `open`: luôn `openShell` pane mới (không dùng lại pane trống / pane resume cũ), đóng tab `.session` của session đó; `fresh` thì command chỉ là `claude` / `codex`. Spawn ngay khi có hub (cửa sổ ẩn vẫn chạy, flow Telegram / điện thoại).
- Chỉ click mới gọi `start` / `confirm`; không gửi prompt.

## Test
`OrreryBridgeTests/AdoptStateTests`, `FeatureWorkspaceTests/AdoptCopyTests`, `FeatureNotifyTests/AdoptNotifyTests`, `AppShellTests/AdoptFlowTests`, `SceneSnapshotTests/AdoptSceneTests` (baseline `adopt-*`, chờ chủ nhân duyệt).
