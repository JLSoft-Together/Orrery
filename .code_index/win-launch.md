# win-launch: launch, template, Recent, account chip, cảnh báo limit (`apps/win`, WIN-P5.10b)

Form mở pane mới (launch) của app Windows: template, Recent, account chip, cảnh báo limit, project defaults. Khung app: `win.md`. Terminal nhận permission / effort: `win-host-term.md`. Lõi template và project defaults nằm ở core: `apps/core/crates/core-vm/src/workspace/templates.rs` (`LaunchTemplate`, `ProjectDefaults`, `LaunchOptions`).

## File chính

| File | Vai trò |
|---|---|
| `apps/win/src/features/launch/extras.rs::Extras` | Dữ liệu phụ cho form: `NewSession::with_extras`, `set_accounts`, `apply_default`; template (`templates_here`, `selected_template`, `set_template`, `toggle_template`, `replace_templates`); account chip (`accounts_here`, `set_account`, `account_change`); `recent()`, `remembered(defaults)`, `launch_extras()` |
| `apps/win/src/features/launch/extras.rs::SOON_SECS` | Ngưỡng cảnh báo limit 30 phút, qua `soon()` -> `Soon` |
| `apps/win/src/features/launch/extras.rs::parse_accounts` | Đọc danh sách tài khoản (`AccountChoice`) và tài khoản đang chọn theo máy |
| `apps/win/src/features/launch/extras.rs::TemplateDraft` | Bản nháp template: `blank`, `from_template`, `permission_options`, `effort_options`, `cycle_permission`; lỗi nhập qua `DraftError::key` |
| `apps/win/src/features/launch/extras/tests.rs` | Test của `extras` |
| `apps/win/src/features/launch/extras_parts.rs::clock` | Đổi giây epoch thành giờ hiển thị cho cảnh báo / Recent |
| `apps/win/src/features/launch/template_form.rs::FormState` | Form tạo, sửa, xoá template trong pane: `open_form`, `close_form`, `save_form`, `delete_template`, `draft`, `error`, `composing` |
| `apps/win/src/vm/launch_prefs.rs::MRU_MAX` | MRU tối đa 60 (`MruEntry`, `mru_key`, `touch`, `order_keys`); `RECENT_MAX` 8 qua `recent_paths` |
| `apps/win/src/vm/launch_prefs.rs::sanitize_mru` | Làm sạch khi nạp: `sanitize_mru`, `sanitize_templates`, `sanitize_defaults` (project defaults) |
| `apps/win/src/features/launch/resume.rs::NewSession::resumes_here` | Session đã kết thúc của project (tối đa 8, còn lại "xem thêm"), lấy từ `vm.state`, không IO |
| `apps/win/src/features/launch/resume.rs::NewSession::resume_request` | Dựng `LaunchRequest` resume, không prefill |
| `apps/win/src/features/launch/quick.rs::rows` | Hàng mở nhanh: Trình duyệt, Mở file, Thay đổi, Git Log, Duyệt, Home; hàng thiếu đích disabled kèm lý do |
| `apps/win/src/features/launch/quick_view.rs::browse` | Duyệt thư mục bằng `cx.prompt_for_paths`, không chặn UI |
| `apps/win/src/vm/launch.rs::resume_command` | `claude --resume <id>` hoặc `codex resume <id>` |
| `apps/win/src/app/root_launch.rs::launch_quick` | Mở tool Files hoặc Changes theo hàng |
| `apps/core/crates/core-vm/src/workspace/launch.rs::launch_resumables` | Lõi lọc danh sách session resume |

## Bất biến

- Dữ liệu prefs (MRU, template, project defaults) đi qua `sanitize_*` khi nạp, không tin giá trị lưu cũ.
- Cảnh báo limit chỉ là chữ hiển thị (`Soon`), không đổi model và không dừng session.
- Form template sửa nháp (`TemplateDraft`), chỉ ghi khi `save_form` chạy.
- Resume dùng `claude_session_id` / `codex_session_id` của terminal (`vm/dto.rs`), không dùng `Terminal.id`. Id phải là UUID trần (`core_vm::workspace::clean::is_agent_session_id`).
- Resume chỉ mở pane khi bấm, không gửi prompt. Session đang chạy không hiện trong danh sách.
- Thư mục được kiểm lại lúc bấm; không còn thì báo `launch.resume.gone`.

## Liên kết

Inbox menu: `win-inbox.md`. Mục lục: `win.md`.
