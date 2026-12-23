# mac-alerts: cảnh báo agent, job, ổ đĩa, lệnh shell, context, ngân sách (MAC-C3 + C4, 23/12)

Index kế: `mac-notify-level.md` (gom + mức project), `native-toasts.md`, `mac-settings-prefs.md`.

## Loại do core báo

- Luồng: `core-toast Toaster` -> `core-serve alerts.rs::pump` (`HostMessage::to_native_message`: `kind`, `terminalId`, `event`) -> `host-core services/notify.rs::deliver` -> `services/agent_alert.rs::allowed` -> `HostUi.notify` -> `UserNotificationPoster.post(notice:)`.
- `host-core/src/config.rs` trên macOS đặt `CCM_TOAST_BACKEND=native`, `CCM_TOAST_LINK=agent-monitor://`. `dismiss: None` để đóng thông báo không mở lại cửa sổ.

| `kind` | Công tắc cột toast (core lọc, kèm quiet + app ở trước) | Khoá cột app (`Alert::rule`) | Mức project | Có từ trước lúc mở app |
|---|---|---|---|---|
| stuck, loop, context | cùng tên | `ccm.notify.<kind>` | error | `Toaster.started`, `context_known` |
| limit | limit | `ccm.notify.limit` | không | nhớ `ccm.notify.limitSeen` |
| job (job nền bị chặn, cần trả lời) | job | không có | job | `stateSince` <= `started`; `job_sent` giữ 1 lần mỗi đợt |
| sensitive | sensitive | không có | error | `at` <= `started` |
| idle (bị bỏ quên, gộp nhiều mục, không gắn session) | idle | không có | không | session quá ngưỡng trước `started`, báo cáo đầu tiên |
| disk | disk | không có | không | `first: true` ở lần đo đầu của ổ (`core-desk disk::mark_first`) |
| note (`notify_owner`) | waiting hoặc done theo `event` | `ccm.notify.waiting` / `.done` | reminder / done | theo lúc agent gọi |
| test | bỏ qua | bỏ qua | không | không |

- `waiting`, `done`, `group` bị `deliver` bỏ: `Notifier.swift` tự báo.
- Ổ đĩa: `HostCore::emit` chuyển `desk:disk-alert` cho core-serve (`desk_wire::goes_to_serve`), chỉ khi backend là native. Mức danger khi đó cũng đi tới điện thoại và báo cáo Telegram như thiết kế cũ.
- Chống trùng (`told_by_shell`, `Recent`, `withdraw_told`): session đang chờ quyền thì `security` của Swift giữ, `sensitive` bị bỏ; session đang chờ bất kỳ thì `waiting` của Swift giữ, `job` của session đó bị bỏ. Thông báo đã hiện trong 10 giây trước đó thì bị gỡ. Chỉ khi `ccm.notify.waiting` bật; tắt thì `sensitive` / `job` hiện bình thường.
- `idle` không trùng `done`: `done` là lượt vừa xong có file đổi, `idle` là bị bỏ quên quá số phút đã đặt.
- `ClientCommand.presence` (`AppModel+NotifySync.swift::syncPresence`): app ở trước thì core im và gỡ toast cũ, trừ `test`.
- Bấm (`NoticeLinkRoute.decide`): `focus?...&t=<id>` mở session, `&page=disk` mở trang Disk, còn lại mở app.
- Gửi thử: `SettingsModel.sendNotifyTest` -> `ClientCommand.notifyTest`; link có `&test=1` thì `willPresent` cho hiện banner cả khi app ở trước (`NoticePlanner.showsInFront`). Kênh `ccm:notify-test` không có trong core.

## Loại do Swift báo (`FeatureNotify/Alerts/AlertTrackers.swift`, `Router/AppModel+Alerts.swift`)

| Loại | Nguồn số | Quy tắc |
|---|---|---|
| shellDone | `HubMarks.finished`, tiêu đề từ core `shell_notice_title` (che secret, 1 dòng, max 80 ký tự) | `ShellDoneRule`: trusted, >= `shellDoneSeconds`; `TerminalRegistry.forwardFinished` lọc theo `endedAt` nên mỗi lệnh 1 lần, lệnh trước lúc mở pane bị bỏ; `paneInView` = đang nhìn thì im |
| contextWarn | `Agent.contextTokens` của agent main | `ContextWarnTracker`: số đọc đầu tiên và lúc đổi ngưỡng thì im, nil giữ trạng thái |
| budget | `CoreUsage.todayCost`, ngày = `detail.daily.last.day` | `BudgetTracker`: 1 lần ở 80, 1 lần ở 100 mỗi ngày + mỗi mức, nhớ ở `ccm.budgetWarned`; `todayUnpriced` thì ghi "ít nhất" |

- `deliver` chung: master, quiet, mức project; app ở nền -> thông báo hệ thống, app ở trước -> toast trong app có nút Mở. Đợt bị chặn coi như đã qua, không báo bù.
- `costWarn` vẫn ẩn: chi phí session chỉ có từ statusline Claude, mac chưa có chip pane để tô màu.
- `agentShim`: `term_hub.rs::with_shim` đọc `ccm.agentShim` lúc mở pane; Windows luôn bật.
- Test: `AppShellTests/AlertsTests`, `NoticeLinkRouteTests`, `NoticePayloadTests`; Rust `core-toast/tests/native.rs`, `core-bin/tests/serve.rs`, `agent_alert/tests.rs`, `desk_wire/tests.rs`, `shell_notice.rs`, `term_hub/tests.rs`.

## Bất biến thêm (MAC-C5)

- `CoreNotice` post / withdraw đi qua `FeatureNotify/NoticeQueue.swift` theo đúng thứ tự gọi, gọi đồng bộ, không max thời gian chờ: hộp xin quyền còn mở thì xếp hàng, không bỏ. Đừng bọc `post` trong `Task` ở nơi gọi.
- `waiting` bị `NotifyPolicy` giữ lại (3 / 60s mỗi project) nằm ở `Notifier.deferred`, timer báo bù khi cửa sổ mở, vẫn tính vào giới hạn; bỏ khi session hết chờ, app ở trước, tắt thông báo hoặc mức project chặn. Lý do: core đã bỏ `job` của session đang chờ. `done` / `error` bị giữ vẫn chỉ cộng vào "+N".
- `shell_notice::hide_logins` che mật khẩu `curl -u / --user / -U` và `mysql -p<pass>` trước `mask_text`; cờ chỉ tính sau tên lệnh trong cùng đoạn lệnh.
- Test: `NoticeQueueTests`, `HeldWaitingTests`.
