# WIN-NTF11: toast OS có ô gõ trả lời (NTF-011, NTF-012)

- Mục tiêu: agent local đang chờ thì toast Windows có ô nhập + nút Gửi; bấm Gửi hoặc Enter trong ô thì chữ được gõ vào đúng pane kèm Enter qua `host_core::facade::notice_reply`.
- Spec: SPEC-08a dòng 246, 247; SPEC-05 phần toast; ngoại lệ 10 và 8 ở `docs/core-principle.md`. Index: `.code_index/win-tray.md` mục WP-05.7, `native-toasts.md`.
- Có sẵn: `apps/core/crates/host-core/src/ui.rs::{NoticeReply, NoticeReplyEvent}`, `services/answer.rs::notice_reply` (kiểm item / stamp / pane, refusal toast `reply-refused`), `services/notify.rs::reply_in`; win `os/toast.rs::{toast_xml_with, ReplyUi, REPLY_INPUT_ID}`, `os/reply.rs::{reply_args, parse_reply_args, plan, log_line}`; mẫu `Activated` + `UserInput` ở spike: `spikes/native/s4-tray-win/src/win/toast.rs` (giữ `ToastNotification` sống, `IPropertyValue::GetString`).
- Thiếu: `host/bridge.rs::notification` bỏ `Notice.reply`; `vm/notify.rs::Notification` chưa có trường reply; `os/win/toast.rs` chưa nghe `Activated`.
- Quyết định main: dùng sự kiện `Activated` trong tiến trình (app đang chạy), KHÔNG làm COM activator. Danh sách toast giữ sống phải có max (vd 32, thay cùng tag) và nhả khi Dismissed / Failed / withdraw. Deep link của nút và của thân toast (activationType protocol) phải giữ nguyên, không bị xử lý 2 lần.
- An toàn (bắt buộc có test): chỉ gửi sau thao tác Gửi; chữ giữ nguyên, không mask, max 2 000 ký tự, 1 dòng; pane đã đóng / item đã đổi thì từ chối và báo lỗi, không gõ vào pane khác; chữ gõ không vào log, `Debug`, panic message hay crash report nào; gọi `notice_reply` ngoài thread UI và không chặn thread toast; callback lỗi không được panic qua biên WinRT. Toast kiểu quyền (permission) không có ô gõ. Chế độ chia sẻ màn (mask) thì theo core.
- Phạm vi: `apps/win/src/{host/bridge.rs,vm/notify.rs,os/toast.rs,os/reply.rs,os/win/toast.rs,app/notify_hub.rs,window/core_boot.rs}`, `apps/win/Cargo.toml` (chỉ feature của crate `windows`, không crate mới), test `apps/win/tests/`. Sửa host-core chỉ khi thiếu luật an toàn, ghi rõ.
- Nhìn thấy được: có, nhưng toast thật cần chủ nhân bấm: ghi CHƯA NHÌN + các bước QA tay.

## Nhật ký

- 17/12: đọc luật, index, host-core, spike; chốt dùng sink `os::reply::install` + `Activated`, không sửa trait `Notifier`.
- 17/12: viết `os/reply.rs` (submit, refusal, `Kept` max 32), `os/win/toast.rs` (Activated / Dismissed / Failed), bridge, core_boot, i18n; host-core nâng max 2 000 ký tự cho đường toast, `Debug` của `NoticeReplyEvent` giấu text.
- 17/12: thêm test, rustfmt --check sạch, arch-check không có vi phạm mới. CHƯA COMPILE, CHƯA CHẠY TEST.
- 17/12: review vòng 1: cờ `ScreenAsk` fail-closed, gửi 2 bước có kiểm lại, max 8 001 byte, 3 LOW. Kết luận: ô gõ gần như không bao giờ hiện với Claude / Codex hiện tại. CHƯA COMPILE, CHƯA CHẠY TEST.
- 17/12: review vòng 2: Inbox win và toast chung 1 đường gửi (item + stamp + waiting, khoá theo pane), nhận ra ô nhập của agent (`composer.rs`), chờ màn yên max 3s, từ chối khi có nháp, guard RAII. CHƯA COMPILE, CHƯA CHẠY TEST.
