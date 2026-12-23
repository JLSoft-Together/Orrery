# mac-alerts: cảnh báo agent, lệnh shell xong, context, ngân sách (MAC-C3, 23/12)

Index kế: `mac-notify-level.md` (gom + mức project), `native-toasts.md`, `mac-settings-prefs.md`.

## Bốn loại do core báo: stuck, loop, context, limit

- Luồng: `core-toast Toaster` -> `core-serve alerts.rs::pump` (`HostMessage::to_native_message`, có `kind` + `terminalId`) -> `host-core services/notify.rs::deliver` -> `services/agent_alert.rs::allowed` -> `HostUi.notify` -> `UserNotificationPoster.post(notice:)`.
- `host-core/src/config.rs` trên macOS đặt `CCM_TOAST_BACKEND=native`, `CCM_TOAST_LINK=agent-monitor://`. Trước đó là `electron`: JSON rút gọn, `parse_full` hỏng nên không hiện gì.
- Toast có `kind` mà không thuộc 4 loại thì `deliver` bỏ (waiting, done do `Notifier.swift` báo). `dismiss: None` để đóng thông báo không mở lại cửa sổ.
- `Toaster.native`: loop gom theo session trong 5 phút; stuck, loop, context có sẵn lúc mở app thì im. limit nhớ `resetsAt` ở `ccm.notify.limitSeen`.
- Hai cột Settings là AND: `ccm.toast.kind.*` (core lọc, kèm quiet) và `ccm.notify.*` (`app_flags`, `agent_alert`).
- `ClientCommand.presence` (`AppModel+NotifySync.swift::syncPresence`): báo core app đang ở trước + ngôn ngữ, lúc nối lại, active, resign, đổi ngôn ngữ. Đang ở trước thì core im và gỡ toast cũ.
- Bấm: `NoticeLinkRoute.decide` đổi link `focus?...&t=<id>` thành `.alert(.session(id))`.

## Loại do Swift báo (`FeatureNotify/Alerts/AlertTrackers.swift`, `Router/AppModel+Alerts.swift`)

| Loại | Nguồn số | Quy tắc |
|---|---|---|
| shellDone | `HubMarks.finished`, tiêu đề từ core `shell_notice_title` (che secret, 1 dòng, max 80 ký tự) | `ShellDoneRule`: trusted, >= `shellDoneSeconds`; `TerminalRegistry.forwardFinished` lọc theo `endedAt` nên mỗi lệnh 1 lần, lệnh trước lúc mở pane bị bỏ; `paneInView` = đang nhìn thì im |
| contextWarn | `Agent.contextTokens` của agent main | `ContextWarnTracker`: số đọc đầu tiên và lúc đổi ngưỡng thì im, nil giữ trạng thái |
| budget | `CoreUsage.todayCost`, ngày = `detail.daily.last.day` | `BudgetTracker`: 1 lần ở 80, 1 lần ở 100 mỗi ngày + mỗi mức, nhớ ở `ccm.budgetWarned`; `todayUnpriced` thì ghi "ít nhất" |

- `deliver` chung: master, quiet, mức project; app ở nền -> thông báo hệ thống, app ở trước -> toast trong app có nút Mở. Đợt bị chặn coi như đã qua, không báo bù.
- `costWarn` vẫn ẩn: chi phí session chỉ có từ statusline Claude, mac chưa có chip pane để tô màu.
- `agentShim`: `term_hub.rs::with_shim` đọc `ccm.agentShim` lúc mở pane; Windows luôn bật.
- Test: `AppShellTests/AlertsTests`, `NoticeLinkRouteTests`; Rust `core-toast/tests/native.rs`, `agent_alert/tests.rs`, `shell_notice.rs`, `term_hub/tests.rs`.
