# host-core-services: dịch vụ nền nhóm A (WP-01.15a D1 đến D7, D10, D23; WP-01.15b D8, D9, D11 đến D15, D25)

Chạy thẳng bằng Rust cho app native (không cờ `__ccmShell.native.<id>`, không strangler: DECISIONS 16/12). Logic thuần nằm ở `core-vm` (`notify`, `derive::{counts,remote_summary}`, `toasts`, `share_mode`), IO / timer / ra vỏ ở `apps/core/crates/host-core/src/services/`.

## Dòng chảy

- `facade::boot_with` -> `Services::start(core)` (1 lần): đọc `ccm.shareMode`, `menu_toast::install` (native), `vm.observe(Inbox)`, `VmHandle::add_tap` (tap nhận mọi `VmFrame`, kể cả khi shell chưa gọi `start(sink)`), thread `services-tick` 15 s (break), hook `before_stop` dừng.
- Mỗi frame: `Services::on_frame` -> `Facts::read` (inbox + terminals + quiet + project levels) -> `apply`: badge, tray, menu toast sync, push summary. Mỗi bước tự dedupe nên frame lặp không phát lại.

## File

| File | Việc |
|---|---|
| `services/mod.rs` | `Services` (`HostCore::services()`), `start`, `apply`, share mode (`share_on` / `set_share` / `toggle_share`, persist `ccm.shareMode`), `set_notes` |
| `services/facts.rs` | `Facts` (đầu vào đã rút từ snapshot), `flag(core, key, default)` (pref `"0"` = tắt), `in_quiet` (khung giờ im lặng, nhận offset múi giờ) |
| `services/badge.rs` | `BadgeState::step` (D2: đếm menu / permission / question, flash khi có mục mới và không focus, không quiet; gửi 1 lần mỗi số), `tray_raw` (D3: `tray_payload` + `tray_counts`, lọc project `off`) -> `core.tray_waiting.set` -> `HostUi::tray_refresh` |
| `services/notify.rs` | D1 + D7: `deliver` (thay nhánh cuối của `toast::handle`: native hiện `HostUi::notify` mọi nền tảng, Tauri Windows như cũ, Tauri mac chỉ attention), `notice_for` (share mode che title / body / action / ô trả lời; native đặt `Notice.reply` khi item Question có plan `Text`, khớp tag `waiting:<terminal>`), `raise` + `Gate` (throttle 30 s / tag, bật `ccm.notify`, quiet, mức project, không báo khi cửa sổ focus) cho các nguồn native sau này |
| `services/toast.rs` | D4: `ToastHub` bọc `core_vm::toasts::ToastQueue` (max 3 hiện), timer thread theo generation, phát `HostUi::emit(Main, "ccm:toasts", {toasts})`, `act` gọi sink hành động đăng ký bằng `on_action` |
| `services/inbox.rs` | D6: `set_notes` (ghi chú `notify_owner` từ `WorkspaceService::notes_json` -> `VmInputs::set_host_notes`, gộp với `notes` của shell); D5: `menu_payload` (pane có menu -> entry cho `menu_toast::sync`), `answer_keys_for` + `on_menu_action` (bấm nhãn trên toast = gõ đúng phím qua `TermHub::answer_menu`, chỉ khi sig còn khớp) |
| `services/breaks.rs` | D10: `BreakState::step` (45 phút từ `dayStartedAt`, không phát lại slot đã lỡ, bật lại không replay), `run_with` -> toast `Break` + OS notice khi cửa sổ không focus |
| `services/push.rs` | D23: `summary` (1 tab `native`, pane: key, terminalId, agent, question đã mask, menu <= 3 nhãn) -> `Remote::publish`; chỉ khi native và `WorkspaceService` chưa có pane (WP-01.16 / 01.18 lo summary thật). Gửi push, che secret, cắt 120 ký tự vẫn ở `remote/push*.rs` |
| `services/text.rs` | chuỗi en / vi (share, trả lời, break, menu toast, CI, nhắc báo lỗi) |
| `services/ci.rs` | D8: `CiDone::parse` (chỉ giữ url `https://github.com/`), `toast_for` (success / failure / neutral / timeout, 8 s, lỗi 12 s, nút Open), `on_event` (nghe `ccm:gh-event` trong `HostCore::emit` khi native: toast + OS notice khi cửa sổ không focus, share mode che), `on_act` mở url qua `HostUi::open_url` |
| `services/checkpoints.rs` | D9: `CpState::step` (cạnh `working` thành `before@<id>:<title>`, `working` sang `idle` / `waiting` thành `after@...`, gap 4 s mỗi cwd), `run` gọi `ccm:cp-take` trên thread riêng (repo tắt checkpoint thì Desk tự trả `off`) |
| `services/away.rs` | D12: `AwayState::step` bọc `core_vm::derive::away::AwayTracker` (rời / về theo `HostUi::window_focused`), `sync` mỗi frame + `poll` mỗi tick 15 s, emit `ccm:away` khi có summary, `Services::away_summary` / `away_dismiss` |
| `services/resources.rs` | D14: `ResGate` (cửa sổ chính ẩn thì gửi control `sampling.hidden` tới `core-serve`, `Sampling::set_hidden` dừng sampler trừ khi idle watch); report đọc từ `VmSnapshot.state.resources` (`report_of`) |
| `services/answer.rs` | WP-01.19: `send_text` -> `TextResult` (sent / changed / gone / busy / empty), chung Inbox (`facade::inbox_send_text`) và notification (`facade::notice_reply`). `decide` thuần: item + stamp + chưa gửi, pane chạy, plan `Text`, terminal `waiting`, text không rỗng, không gửi đang bay; ghi `text + \r` 1 lần qua `TermHub::send_keys` (`set_key_route` để đổi). Không log chữ; từ chối = toast `reply-refused` |
| `services/auto.rs` | D13 `start_update` (`desk:update-start`, thread riêng), D15 `start_remote` (`remote::host::install` + `shutdown` ở `before_stop`) |
| `crash.rs` | D11: `install` (panic hook 1 lần: flush prefs `try_lock` 200 ms + ghi `<data>/crashes/panic-<unix>-<seq>.txt`, giữ 10 file), `record`, `list`; `bug_report::crash_candidates` thêm các file này (kind `crash`) |
| `bug_report/nudge.rs` | D11: `diff_crashes` (cổng từ `bugReport.ts`), tập đã thấy ở `<data>/bug-report-seen.json`, `start` (5 s sau boot) -> `check` -> toast `bug-report` + nút mở Settings `about` (`UiEffects::open_dialog`), cờ `ccm.bugReport.nudge` |

## Chạm ngoài `services/`

- `monitor/vm.rs`: `VmTap`, `add_tap`; frame rỗng đầu tiên cũng đi qua tap. `monitor/inputs.rs`: `set_host_notes`, `merge_notes`.
- `workspace/service/{io,mod,fake}.rs`: `ServiceIo::notes_changed` (mặc định no-op), `OwnerNotify` thành công thì đẩy ghi chú vào `Services`.
- `toast.rs::handle` gọi `notify::deliver`; `menu_toast.rs::activate` gọi `on_menu_action` khi native; `core.rs` field `services`; `remote/push.rs` + `remote/mod.rs` re-export `menu_of` chỉ cho test.
- `layer-rules/tests/edges.rs`: `services/` được dùng `core_vm::`.

## Chỉ native

`Services::start` chỉ chạy D8, D9, D11 đến D15 khi `core.is_native()` (bản Tauri vẫn do page / shell làm, tránh trùng toast / checkpoint). D25: `links::handle` không xếp hàng `Focus` khi native; `focus_native` tìm pane qua `TermBoard` + `terminal_of_pid` rồi `UiEffects::{focus_window, reveal_pane}`, không thấy pane thì rơi về HTTP `/focus` + `ccm:select`. `Open` vẫn chờ workspace (WP-01.14 / 01.18).

## Bất biến

- Tray, badge, notification chỉ có 1 nguồn: `Services::apply` / `notify::deliver` (không có đường song song).
- Share mode bật: notification không còn title / body / action / ô trả lời; push và Telegram không đổi.
- Menu toast: 0 byte tới OS khi chưa có `sig` khớp (`menu_toast::activate` kiểm key + sig; `answer_keys_for` kiểm lại sig trên board).
- Notification chỉ trả lời khi chủ nhân bấm (ngoại lệ 6, 10); `Notice.reply` chỉ là ô, việc gõ vào pane vẫn qua `facade::notice_reply` (WP-01.19).
- Mặc định native: `ccm.notify`, `ccm.taskbarBadge`, `ccm.breakReminder`, `ccm.menuToast`, `ccm.clickMenu` bật trừ khi pref = `"0"` (web cần quyền Notification nên mặc định tắt).

## Chưa có (xem report)

- `limit` (ngân sách ngày) và `clash` của D1: có `notify::raise` nhưng chưa có nguồn native (cần chi phí ngày từ `UsageView` + clash từ agentTouches).
- `busy` chưa thấy được `prefill` / `compact` của pane (chỉ có gửi đang bay): cần WorkspaceService (WP-01.14 / 01.18). FFI `inbox_send_text` chưa có (UI Inbox native gọi `facade::inbox_send_text`).
- D25 phím từ guest (`onForwardKey`, BRW-015) thuộc SPEC-08a; `Open` link native chờ workspace thật.
- D14: chưa có gate theo `visibilityState` thật (dùng `HostUi::main_visible`); chưa có consumer UI cho `ccm:away` / report resources.
