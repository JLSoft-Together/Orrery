# native-toasts: toast từ lõi (`ccm:toasts`) trên app win và mac

Nguồn: `host-core/src/services/toast.rs` (`ToastHub`, max 3 hiện, timer, emit `ccm:toasts` = `{ toasts: [{ id, input: { kind, text, title?, detail?, actions[{ id, label, primary }] } }] }`). Shell chỉ vẽ và gọi lại `dismiss` / `hold` / `act`; façade chưa có hàm riêng nên cả hai đi qua `HostCore::services().toasts`. `kind`: `info`, `warning`, `undo`, `break`, `phoneFail` (phần tử kind lạ bị bỏ). Icon + status: info / undo / break = Idle, warning = Waiting, phoneFail = Error.

## Win (`apps/win`)

- `host/bridge.rs::route_emit("ccm:toasts")` -> `UiCall::Toasts` -> `app/host_pump.rs` -> `Root::set_toasts(toasts::parse(..))`.
- `app/toasts.rs`: `ToastRow`, `parse`, `look`, `toast_layer` (góc dưới phải trên status bar, `kit::panel(Floating)`, `Size::TOAST_W`, nút hành động, nút đóng, hover = `hold`), `close_toast`, `act_toast` (act rồi dismiss), trait `ToastPort` + global `ToastPorts`. `app/toasts_core.rs::CoreToasts` (cfg `host`, gắn ở `window/core_boot.rs`). i18n `toast.close`.
- Không có toast in-app riêng khác; `os/toast.rs` là thông báo OS.
- Test: `app/toasts.rs` (3), `host/bridge` (1), `tests/ui_toasts.rs` (2).

## Mac (`apps/mac`)

- `AppShell/Core/MacUi.swift::emit` lọc `CoreToasts.event` -> `MacUiHooks.toasts` -> `AppModel.setCoreToasts`.
- `OrreryBridge/CoreToasts.swift`: `CoreToast`, `CoreToasts.parse`, `ToastPort`, `FfiToastPort` (một `AsyncStream` tuần tự: `act` luôn tới lõi trước `dismiss`). FFI mới: `CoreHandle.toast_dismiss / toast_hold / toast_act` (`ffi-swift/src/handle.rs`).
- `OrreryUI/Kit/CoreToastCard.swift` (`CoreToastLook`), `Router/RootView.swift::toastLayer` xếp thẻ lõi trên `ToastView` cục bộ (undo đóng pane / quên project, không qua lõi), `Router/AppModel+CoreToasts.swift`. Nút đóng dùng key `banner.close`.
- Test: `CoreToastsTests` (6), `CoreToastLookTests` (2), `ffi-swift/tests/bridge.rs`.

## Chưa có

- Bấm hành động chỉ có tác dụng khi chủ toast đăng ký sink bằng `ToastHub::on_action`; sink mặc định `services/actions.rs` (Break `break-off` tắt `ccm.breakReminder`), ci + nhắc báo lỗi xử lý trong `ToastHub::act`. Shell gọi `facade::{toast_dismiss, toast_hold, toast_act}`; nút thông báo OS (id = link `agent-monitor://`) gọi `facade::notice_action` (ffi `notice_action`), win `Notification.actions` -> `toast_xml`.
- Menu toast (`ccm:menu-toast`) ở native là thông báo OS có nút (`HostUi::notify`), không đi qua `ccm:toasts`.

## Win: thông báo OS (WP-05.7)

`os/toast.rs::toast_xml` che bí mật + max 120 ký tự/dòng trước khi vào XML; `toast_xml_with` có ô reply (foreground, `hint-inputId`), gửi qua `os/reply.rs::submit` (`win-inbox.md`); chi tiết `win-tray.md`.

- WP-06.9: `OrreryBridge/LoginItem.swift` `LoginItemService` (inject `LaunchAgentApi` = FFI `launchAgentState/Enable/Disable`, `LegacyLoginService` = `SMAppService.mainApp`, `packaged`): bản không bundle trả nil; `retireLegacy()` gọi 1 lần ở `AppController` (cờ `ccm.mac.login.smappservice.retired.v1`): nếu SMAppService còn đăng ký thì bật LaunchAgent trước (giữ lựa chọn) rồi `unregister`, lỗi thì thử lại lần sau. `FeatureNotify/NoticePayload.swift`: `NotificationText.sanitize` (mask sk- / gh*_ / xox / AKIA / Bearer / `*token|secret|password|api_key*=`, gộp dòng, max 120 ký tự, ngoại lệ 8), `NoticePlanner.plan(CoreNotice)` (action `notice:<id>`, `.foreground` trừ link `agent-monitor://menu|snooze`, max 4 nút, `UNTextInputNotificationAction` id `orrery.notice.reply` cuối khi có `reply` (ngoại lệ 10), `customDismissAction` khi có `dismiss`), `CategoryRegistry` (max 32 category động), `NoticeReplyRequest`. `UserNotificationPoster`: `authorize()` xin quyền ở notification đầu, `onAuthorization(Bool)` (bị chặn: Settings hiện `set.notify.blocked`, Dock bounce thay), `onNoticeReply` -> `FfiNoticeReply.send` chờ `CoreSlot` (app đã thoát vẫn giữ tới core sẵn sàng), pane đóng thì post "Pane đã đóng, chưa gửi". `AppShell/Links/NoticeMapping.swift`: `NoticeDto` -> `CoreNotice`, `NoticeLinkRoute` (link `agent-monitor` -> `LinkIntake.receive`, http(s) -> mở, còn lại reveal). Test `NoticePayloadTests`, `LoginItemTests`, `NoticeLinkRouteTests`.
- MAC-P4.14: Inbox bàn phím + selection: `FeatureInbox/Model/InboxModel.swift` (`selectedId`, `move`, `select`, `nextAnswerable(after:)` cho INB-010, dismiss chuyển selection sang thẻ kề), `Views/InboxView.swift` (`onKeyPress` J/K/mũi tên, Enter mở pane, E dismiss, S snooze 15 phút, Esc bỏ chọn rồi đóng trang; gợi ý phím hiện sau phím đầu; nút Snooze; `InboxKeys.dismissable`; id `kit.inbox.<cardId>[.snooze|.dismiss]`, `kit.inbox.panel`, `kit.inbox.hint`). Esc đóng toast trên cùng: `AppShell/Menu/KeyMonitor.swift` (`KeyContext.toastOpen`, `KeyDecision.dismissToast`, chỉ khi không capturing / terminal / modal) + `AppModel.dismissTopCoreToast`. Chuỗi mới `inbox.snooze`, `inbox.hint`. Test: `FeatureInboxTests/InboxSelectionTests`, `AppShellTests/KeyRouterToastEscapeTests`.
