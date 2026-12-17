# WIN-NTF11 report: PARTIAL (sau review vòng 2)

CHƯA COMPILE, CHƯA CHẠY TEST (luật cấm build). CHƯA NHÌN toast thật.

## Ô gõ hiện khi nào: gần như KHÔNG BAO GIỜ

Điều kiện hiện tại: session ở trạng thái `waiting`, lý do là câu hỏi (không phải quyền), pane đang mở trong Orrery, màn của pane đã yên 100 ms, nhận ra ô nhập của agent và ô đó trống.

| Agent | Thực tế |
|---|---|
| Claude, `input needed` | Là `AskUserQuestion` (đo thật, `docs/claude-code-integration.md` §11n), luôn vẽ menu trên màn. Không có ô gõ |
| Claude, `permission prompt` và các lý do quyền khác | Không có ô gõ |
| Claude, `dialog open` hoặc chuỗi riêng của dialog | Trường hợp duy nhất có thể có ô gõ, khi dialog không giống menu. Chưa quan sát được lần nào |
| Claude hỏi bằng chữ rồi dừng ở prompt | Trạng thái là `idle`, không phải `waiting`: không có toast chờ, không có ô gõ |
| Codex | Core không bao giờ báo `waiting` (`docs/codex-integration.md`): không có ô gõ |

Ngoại lệ ngắn: toast bắn trước khi Claude vẽ xong menu thì ô gõ có thể hiện. Lúc bấm Gửi core đọc lại màn, thấy menu và từ chối.

Ô gõ ở Inbox win cũng không hiện với core thật: `VmModel.questions` chỉ có dữ liệu ở fixture.

Muốn tính năng có ích thì cần quyết định mới: cho ô gõ ở pane Claude / Codex `idle` đang chờ prompt (SPEC-05 4.2 có nhắc "pane idle chờ prompt"). Chưa làm, vì đổi phạm vi ngoại lệ 10.

## Review vòng 2

| Mục | Đã sửa |
|---|---|
| 1 HIGH | Bỏ `TermHub::submit_text`. Inbox win truyền `TextAsk { session, item: id + stamp, text }` tới `PaneHost::answer_item`, rồi `facade::inbox_send_text`, cùng `send_checked` với toast. Trước khi ghi chữ và trước Enter đều kiểm item, stamp, `waiting`, pane đang chạy. Thiếu item thì từ chối |
| 2 MED | Còn 1 đường nên `TextGate` khoá theo pane phủ cả toast lẫn Inbox. Test gửi từ thread thứ 2 đúng lúc lượt 1 đang chờ giữa chữ và Enter, cả 2 chiều: lượt 2 nhận `Busy` |
| 3 MED | `menu/composer.rs::holds_only`: ô nhập phải chứa đúng chữ vừa gõ (bỏ khoảng trắng nên chịu được xuống dòng), phần màn còn lại không được có dấu hiệu menu. Không khớp thì không Enter. Test cả 2 chiều |
| 4 MED | `Track.last_output`: mọi lần đọc để gửi cần 100 ms không có output. `settle` hỏi lại mỗi 50 ms, max 3s (`KEYS_READY_MAX`), hết hạn thì từ chối; không giữ khoá khi chờ |
| 5 MED | Hỏi lại mỗi 1,5s, max 20 lần, hẹn từ `render` nên Inbox ẩn thì tự dừng. Đếm lại khi có thẻ câu hỏi mới |
| 6 LOW | `Clear` chỉ khi nhận ra ô nhập trống: Claude giữa 2 đường `─`, Claude khung cũ `╭ │ ╰`, Codex `›` có con trỏ nằm trong. Còn lại là `Unsure` |
| 7 LOW | `Hold` (RAII) nhả pane khi ra khỏi hàm. Panic giữa chừng: nhả pane, vẫn giữ dấu đã gửi để không gõ 2 lần |
| 8 LOW | `ScreenAsk::Draft` và `TextResult::Draft`, câu báo riêng en + vi ở toast, Inbox, toast trong app. Chữ mờ (SGR 2) và ô con trỏ đảo màu ngay trước chữ mờ không tính là nháp |

### Chưa chắc ở vòng 2

- Dạng ô nhập Claude lấy từ `docs/claude-code-integration.md` §11p (bản 2.1.299) và fixture `claude-idle`. Codex KHÔNG có fixture ô nhập: luật `›` là suy đoán, chưa đối chiếu màn thật.
- Placeholder không dùng SGR 2 (ví dụ chỉ đổi màu xám) sẽ bị coi là nháp và bị từ chối.
- Đường `─` phía trên có nhãn, hoặc status line dài hơn 8 dòng: không nhận ra ô nhập, từ chối.
- Câu trả lời dài có thể bị agent thu thành `[Pasted text ...]`, hoặc ô nhập cuộn: chữ đã vào pane nhưng không Enter, báo `TextOnly`.
- Agent vẽ liên tục nhanh hơn 100 ms thì hết 3s sẽ từ chối. Chưa đo màn `waiting` thật có yên không.
- Ô đang có nháp từ trước thì ô trả lời ở Inbox bị ẩn; câu báo nháp chỉ hiện khi nháp xuất hiện sau lúc ô trả lời đã hiện.
- Inbox bị từ chối thì có cả câu ở thẻ lẫn toast trong app `reply-refused`.

File vòng 2: term-core `menu/{composer.rs (mới), screen, state, mod}.rs`, `tests/{menu_composer.rs (mới), menu_state.rs}`; host-core `term_hub.rs`, `term_hub/{keys,board,track}.rs`, `services/{answer,text}.rs`, `services/answer/tests.rs`, `monitor/vm_tests.rs`, `facade.rs`; win `vm/{pane_input,host_view,core_feed}.rs`, `term/{hub,remote,pane_input}.rs`, `features/inbox/{model,host,nav,keys,view,menu_ui}.rs`, `os/reply.rs`, `window/core_boot.rs`, i18n, `tests/{inbox_p49b,toast_reply}.rs`; 1 dòng ở `features/changes/comments.rs` (ngoài phạm vi, do `AnswerOutcome` thêm biến thể).

## Review vòng 1 (phần nào khác vòng 2 thì vòng 2 đúng)

| Mục | Đã sửa |
|---|---|
| HIGH | `term_core::menu::ScreenAsk::{Unread, Clear, Unsure, Menu}` + `scan_screen` + `menu/hint.rs::menu_hint`. `BoardPane.screen` mang trạng thái. `inbox_answer_plan` thêm tham số `screen_clear`, chỉ `Clear` mới ra Text plan. Màn trống, chưa có output, vừa reattach, mất track đều là `Unread` |
| HIGH, Inbox win | Ô gõ chỉ hiện khi `PaneInput::text_ready`; đường gửi đã thay ở vòng 2 |
| MED1 | `SEND_KEYS_MAX` = 8 001 byte (2 000 x 4 + Enter). Phía nhận chịu được: frame 1 MiB, hàng ghi PTY 4 MiB. `KeysError` có kiểu; chỉ `Gone` thật mới báo pane đã đóng, còn lại là `Failed` |
| MED2 + MED3 | `Typist::submit`: kiểm lại item, stamp, pane, menu, status ngay trước khi ghi chữ, sau mọi lần chờ attach; ghi chữ; chờ 200 ms (`SUBMIT_DELAY_MS` của core-vm); đọc lại màn + running; rồi mới ghi `\r`. Lần 2 hỏng: `TextOnly`, không Enter, giữ dấu đã gửi nên không gửi lại được |
| Khoá và thread | Không giữ `text_gate` khi chờ (test có `try_lock` trong lúc chờ). Chỗ gọi: win toast ở thread `toast-reply`; Inbox win ở `background_spawn`; mac `FfiNoticeReply` ở `Task.detached`. |
| LOW a | Đọc `UserInput` lỗi: log mã HRESULT, báo user "Windows không trả về chữ đã gõ" |
| LOW b | Dismissed (khác `TimedOut`): nhả sau 5s. Thread `toasts` chỉ hẹn giờ khi có toast chờ nhả |
| LOW c | Không tạo được thread: báo user chưa gửi |

## File đổi thêm ở vòng này

- term-core: `src/menu/{hint.rs (mới), parse.rs, state.rs, mod.rs}`, `tests/menu_state.rs`.
- core-vm: `src/derive/inbox_answer.rs`, `tests/golden_fns/inbox_answer.rs` (truyền `true`, giữ nguyên golden của bản TS).
- host-core: `term_hub.rs`, `term_hub/{keys.rs (mới), board.rs, runner.rs, track.rs}`, `monitor/{inbox_feed,vm_tests}.rs`, `services/{answer,text}.rs`, `services/{answer,inbox,push}/tests.rs`, `facade.rs` (re-export).
- win: `term/{hub,remote,pane_input}.rs`, `vm/pane_input.rs`, `features/inbox/{model,view,keys,menu_ui,nav}.rs`, `i18n/p4/*`, `tests/inbox_p49b.rs`.
- win, 1 dòng ngoài phạm vi do thêm biến thể `AnswerOutcome::TextOnly`: `features/changes/comments.rs`.

Từ lượt trước: `os/{reply,toast}.rs`, `os/win/toast.rs`, `host/bridge.rs`, `vm/notify.rs`, `app/notify_hub.rs`, `window/core_boot.rs`, `Cargo.toml`, `i18n/{en,vi}.json`, `tests/{toast_reply,os_toast}.rs`, host-core `ui.rs`; 1 dòng `reply: None` ở `app/{root_agent,root_tools}.rs`, `window/frame.rs`, `tests/e2e_bridge.rs`.

## Đổi hành vi cần biết

- Inbox win: pane không mở trong Orrery thì trả lời bằng chữ bị từ chối (trước đây vẫn gửi mù).
- Codex: chữ bắt đầu bằng số ngay dưới một danh sách số vẫn bị giữ lại không Enter, vì trông giống menu thật.
- Bị chặn vì menu hoặc màn chưa đọc thì câu báo vẫn là "câu hỏi đã đổi hoặc đã được trả lời", chưa có câu riêng.

## Kiểm

Đã chạy: `rustfmt --check` (không lỗi cú pháp ở các file kiểm; một số file win có chỗ lệch format, có cả dòng cũ lẫn dòng mới, chưa format lại) và `native-arch-check` (1 vi phạm có sẵn: `ui-base/theme/generated.rs`).

Cần chạy:
- `apps/core`: `cargo test --locked -j 4 -p term-core -p core-vm -p host-core -p ffi-swift -p layer-rules`
- `apps/win`: `cargo test --locked -j 4 --lib`, `--test toast_reply --test os_toast --test host_ui --test inbox_p49b --test core_host`; `cargo test --features e2e --test e2e_bridge`

## Điểm nghi ngờ khi compile

- host-core `term_hub/keys.rs`: lifetime của alias `KeysRoute` / `KeysGuard` (dyn Fn lồng nhau) và closure ép kiểu ở `services/answer.rs::send_checked`.
- `services/answer.rs::send_with`: `Hold` và 2 closure cùng mượn `plan`; `and_then(world.status)` trên `&dyn Fn`.
- `term-core/src/menu/screen.rs::solid_row`: `once(&cell.c).chain(extra)`.
- `tests/inbox_p49b.rs`: test ô trả lời hiện lại dựa vào việc cửa sổ test tự vẽ sau `cx.notify`.
- `apps/win/src/os/win/toast.rs::listen`: closure `Dismissed` / `Failed` chưa có mẫu trong repo.
- `apps/win/src/window/core_boot.rs::wire_replies`: closure `refuse` mượn rồi clone cùng biến.
- `apps/win/tests/toast_reply.rs`: ép closure 4 tham số sang `KeyRoute`.

## QA tay (chủ nhân)

1. Claude gọi `AskUserQuestion`, cửa sổ Orrery ở nền: toast KHÔNG có ô gõ. Nếu ô gõ hiện (toast tới trước menu) thì gõ rồi Gửi: pane không nhận chữ, có báo chưa gửi.
2. Toast xin quyền và toast menu chọn: không có ô gõ, nút chạy đúng 1 lần.
3. Codex chờ duyệt: không có toast có ô gõ.
4. Bật chia sẻ màn: nội dung ẩn, không có ô gõ.
5. Đường gửi thành công (chữ + Enter) hiện không có cách tái hiện ổn định bằng tay; dựa vào test tự động cho tới khi mở rộng sang pane `idle`.
6. Nếu đã gõ chữ ở bước 1: tìm chữ đó trong `shell.log` và `crashes`, phải không có.

## Rủi ro

- App đã thoát mà toast còn trong Action Center: bấm Gửi không có tác dụng, không báo lỗi (không có COM activator).
- Release có `panic = "abort"`: `catch_unwind` và guard `Hold` chỉ có tác dụng ở debug / test. Panic ở release làm app thoát; gate nằm trong RAM nên mất theo, chữ đã gõ có thể còn trong ô nhập không có Enter.
- Nhận diện ô nhập dựa vào cách agent vẽ: agent đổi giao diện thì trả lời bị từ chối, không gõ nhầm.

## Ngoài phạm vi

- `AppController.swift` `onReply`: main đã sửa, có `paneKey` thì dừng ở kết quả của core.
- mac `FfiNoticeReply.send` chỉ trả Bool nên `TextOnly` và `Draft` hiện chung câu từ chối; toast trong app của core thì nói đúng.
- `NotifyHub` cũng post thông báo waiting cho session local, có thể trùng với toast của core.
- SPEC-05 4.2 còn ghi COM activator.

## Đề xuất

- Index: `win-tray.md`, `native-toasts.md` (bỏ ghi chú chưa nối reply), file index của `term_hub` (thêm `keys.rs`, `BoardPane.screen`), file index của term-core menu (thêm `composer.rs`, `hint.rs`).
- Commit: `feat(win): reply box on waiting toasts, one checked send path with the Inbox, typed only into a recognised empty prompt, Enter held unless the prompt holds exactly that text (WIN-NTF11)`
