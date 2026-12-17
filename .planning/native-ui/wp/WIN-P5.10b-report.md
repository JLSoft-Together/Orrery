## WIN-P5.10b — PARTIAL

### Đã đổi
- `vm/launch_prefs.rs` mới: MruEntry (machine, path, at; max 60, key = machine + dir_key), touch/forget/order_keys (dùng `core_vm::shortcuts::mru::mru_order`), recent_paths (max 8), sanitize. `Prefs` +3 field `launch_templates`, `project_defaults`, `project_mru` (serde default, vẫn `prefs-v1.json`, file cũ đọc được, sanitize qua `clean_templates` / `clean_defaults` của core-vm).
- `vm/launch.rs`: `LaunchAgent::parse`; `LaunchRequest` +`options` (core `LaunchOptions`), `prefill`, `account`; `command()` thêm `--permission-mode` / `-s` / `--effort`; model template chỉ vào lệnh khi `is_safe` (không để lệnh thành None rồi rơi về shell).
- `features/launch/extras.rs` (+ `extras/tests.rs`): chọn / bỏ template theo agent, project default (`choose_for` / `remember_choice`), recent theo máy, account (>= 2 đã đăng nhập, chỉ đổi khi khác pick hiện tại), cảnh báo limit 30 phút (`full_at` của Root), `TemplateDraft` + `save_template` (max 12) / `remove_template`, id không trùng.
- `template_form.rs` (form tạo / sửa / xoá, TextInput + TextArea, Enter lưu, Ctrl+Enter trong prompt lưu, Esc về launcher, bỏ qua phím khi IME đang composing), `extras_parts.rs` (hàng Recent, Templates, Account, banner limit), `view.rs` nối; `LaunchEvent::Templates`, `Create(Box<..>)`.
- Switcher: `entries_ordered` (project hiện tại, rồi MRU, rồi thứ tự cây), `Switcher::after_current` (mở lần đầu chọn project kế tiếp, `mru_start`), `current_project`.
- `app/root_launch.rs`: `touch_project` (switcher, launch, open_project), `launch_extras`, `launch_with_account` (gọi `ccm:accounts-pick` xong mới mở pane), `prefill_when_ready` (chờ bracketed paste max 32 x 250ms rồi dán, không Enter; hết hạn thì toast `tpl.prefillLost`), `fill_text` thay `single_line` (giữ mọi dòng, chỉ bỏ control, max 20000 ký tự, chuỗi rỗng thì trả false).
- Patch nhỏ ngoài `launch/`: `app/root_ops.rs` (launcher dựng extras, xử lý Templates / Create, bỏ `launch` cũ), `app/root_modes.rs` (+1 dòng `touch_project` trong `open_project`), `term/input.rs` (+`bracketed_paste()`), `ui/kit/textarea.rs` (+`is_composing()`), `features/workspace/layout.rs` (`model_value`), `core-vm/workspace/templates.rs` (`permissions` / `efforts` thành pub), i18n `p5/{en,vi}.json` +20 key.

### Tiêu chí 8/10 (LCH-001..010 trong phạm vi)
### Audit / Review
| Mã | KQ |
|---|---|
| LCH-002 | đạt (dùng `full_at` của Root, 5h, trong 30 phút) |
| LCH-003 | đạt (chip, tạo / sửa / xoá, max 12, tên 30, prompt 2000, xem trước tham số) |
| LCH-004 | đạt (tên, model, quyền theo agent, effort, prompt multi-line; sai thì core cleaner bỏ field, model sai hiện lỗi) |
| LCH-005 | đạt (project default lưu khi Create, áp khi chọn project; template đã xoá thì rơi về agent đó không template) |
| LCH-006 | PHẦN: hàng Recent (max 8, theo MRU máy đang chọn, bỏ project không còn); "yêu thích" chưa có nguồn favorites trên win |
| LCH-007 | CHƯA làm (resume list; win còn ResumeSheet riêng) |
| LCH-008 | CHƯA làm (hàng mở nhanh: dev URL, trình duyệt, Git Log, Home chưa có host action) |
| LCH-010 | PHẦN: chip account từ `ccm:accounts-list`; win chưa có account theo pane nên chọn = đổi pick global của provider (giống Settings) ngay lúc Create |
| MRU switcher | đạt (PRJ-005 MRU 60); Shift+Delete quên project chưa làm (`forget` có sẵn, chưa nối) |
| Agent choice | đạt: không còn gộp 1 dòng, giữ nhiều dòng; xem "ngoài phạm vi" về dấu cách cuối |
Edge: project đã xoá (MRU / recent bỏ qua, switcher lấy từ cây), máy remote (không có template default, account, MRU recent riêng theo machine; Create remote vẫn bị block như cũ), danh sách rỗng (không hiện hàng), Esc (form -> launcher -> đóng), IME (guard composing trên cả 3 ô), prefill không bao giờ submit.

### Test
- `cargo test --locked -j 8 --no-fail-fast` (apps/win, trước patch Box): 0 fail (lib 773). Sau patch: lib + fix_1217 + launch_p510 + launch_p510b + ui_round3 = 809 pass.
- Mới: `extras/tests.rs` (13), `launch_prefs` (5), switcher (+2), `tests/launch_p510b.rs` (5 gpui test), sửa 1 test cũ `launch_p510` (fill_text).
- `cargo clippy --all-targets --locked -j 8 -- -D warnings`: lib + test của crate sạch sau khi sửa 3 lỗi của con; còn 1 lỗi có sẵn `tests/fix_1217.rs:265` (`assert_eq!(.., false)`, bool_assert_comparison), file của gói WIN-FIX, con không đụng.
- Gate `npm run qa`: bỏ qua (chỉ sửa Rust apps/win + core-vm, đã chạy cargo test / clippy tương ứng).

### Nhìn
CHƯA NHÌN (không chạy app / chụp ảnh). Cần chủ nhân duyệt launcher (hàng template, form, account, banner limit).

### Ngoài phạm vi cần main xử lý
- `vm/pane_input.rs::clean_paste` dùng `trim_end` nên dấu cách cuối của text drop (`"a.png "`) vẫn mất khi insert; muốn giữ phải sửa ở đó.
- `tests/fix_1217.rs:265` clippy.
- File gốc CRLF: các file con sửa giữ CRLF; file mới (`launch_prefs.rs`, `extras*.rs`, `template_form.rs`, `extras_parts.rs`, tests) là LF.
- Chưa có DeepSeek trong launcher (như cũ); LCH-006 favorites, LCH-007, LCH-008 để gói sau.

### Commit message đề xuất
feat(win): launch templates with form and project defaults, recent projects row, account chips, 30 minute limit warning, MRU-ordered project switcher, full multi-line fill for dropped files (WIN-P5.10b)

## Review vòng 1
- HIGH 1 xong: `TermOpen::Agent` (host-core `term_hub.rs`) + `PaneOpen::Agent` + `LocalLaunch` mang `permission` / `effort` tới `LaunchOpts` của SpawnSpec; ffi-swift map `None`. Test: `term_hub::agent_launch_carries_permission_and_effort`, `ui_round8::template_permission_and_effort_reach_the_hub_open_request` (đi qua `hub_agent`). Test mới không biên dịch được trên code cũ (thiếu field), tức fail trước.
- MED 2 xong: `launch_with_account` kiểm kết quả pick (`pick_failed`: Err hoặc `ok:false`), lỗi thì toast `launch.accountFailed` và không mở pane. Test `failed_account_switch_stops_the_launch_with_a_toast`.
- MED 3 xong: refetch `ccm:accounts-list` ngay trước pick, nếu đã là account đó thì bỏ qua pick; caption `launch.account.note` (en + vi) nói rõ đổi account mặc định của provider. Không khôi phục pick sau launch (đúng như caption). Test `account_already_current_at_launch_time_is_not_switched_again`, `account_switch_picks_then_opens_the_pane`.
- MED 4 xong: `LaunchRequest.project` (project gốc) dùng cho MRU. Test `worktree_launch_touches_the_main_project_in_the_mru`.
- MED 5 xong: `active_terminal()` None thì toast; hết deadline 8s thì toast. Test với PaneHost giả: chưa bracketed thì không gửi byte nào, sau khi bật `?2004h` gửi đúng `ESC[200~..\r..ESC[201~` không có `\r` ngoài bracket; hết 9s thì không gửi và có toast.
- LOW 6: prompt qua `clean_text` trong `sanitize_templates` và `TemplateDraft::build`. LOW 7: `mru_key` chỉ lowercase cho máy local. LOW 8: `sanitize_defaults` bỏ template id không còn (hoặc khác agent), `forget` (không dùng) đã xoá. LOW 9: test MRU 60 từ list tay, test switcher assert current (fixture chỉ có 1 project local nên không dựng được case current khác B ở mức integration; case bỏ qua current nằm ở unit `after_current`). LOW 10: template ẩn khi máy không phải local (launch remote vốn bị block, template không có nghĩa), test `remote_machines_have_no_templates`.
- Clippy `tests/fix_1217.rs:265` đã sửa. Còn lỗi clippy có sẵn của agent khác: `tests/ui_round6.rs:2` unused import `PaletteKind`.
