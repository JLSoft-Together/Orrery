# WIN-LCH7 report

Trạng thái: **PARTIAL** (CHƯA COMPILE, CHƯA CHẠY TEST; cần main gộp patch `root_ops.rs` mới build được).

## Vòng 4 (HIGH: resume bị mất khi chạy có pane host; CHƯA COMPILE, CHƯA CHẠY TEST)
- Đường dây `resume` đầy đủ: `LaunchRequest.resume` -> `LocalLaunch.resume` (`workspace/layout.rs`, `from_request`; shell / review = None) -> `hub_agent` (`workspace/view.rs`) -> `PaneOpen::Agent.resume` (`term/remote.rs`) -> `term_open` (`term/hub.rs`) -> `TermOpen::Agent.resume` (`host-core/term_hub.rs`) -> `SpawnSpec.resume` (`launch()` bỏ `LaunchOpts` khi có resume) -> JSON `spawn.resume` (`term-core/client.rs::to_value`).
- Phía nhận (`host-core/pty/host/res.rs::resolve_with`): `resume` phải là UUID (`is_session_id`) và preset khác shell, sai thì `resolved ok:false message "preset"`. Lệnh ghép ở `agent_env/presets.rs::agent_command`: claude `claude --resume <id>`, codex `codex resume <id>`; nhánh resume KHÔNG nối `--model` / `--permission-mode` / `--effort` (`launch_flags` chỉ chạy khi không resume), nên model / permission / effort bị bỏ qua dù có gửi; win gửi None.
- Host từ chối: pane hub resume không còn `LocalFallback` (`view.rs` chỉ tạo fallback khi `resume.is_none()`, `TerminalView::hub_agent` nhận `Option<LocalFallback>`), nên lỗi hiện ở pane (`failed`) thay vì chạy cục bộ ở thư mục home. Không có pane host (dev) thì vẫn chạy local `claude --resume <id>` / `codex resume <id>` đúng lệnh resume.
- Khôi phục layout / mở lại tab vừa đóng: kiểm nhánh. `layout_ops::reopen_kind` đổi mọi `TabKind::Local` thành shell mở ở cwd cũ, `saved_tab` lưu `SavedTab::Shell { cwd }`, `kind_of` dựng lại `shell_in`; nên tab resume không bao giờ mở lại thành agent mới (cũng không resume lại, chỉ còn shell). Test `a_resumed_agent_tab_is_never_reopened_or_restored_as_a_new_agent`.
- Chỗ khác dựng `TermOpen::Agent`: `ffi-swift/src/term.rs:160` (`resume: None`), `host-core/workspace/service/pane_life.rs:31` dùng `..` nên không cần sửa, tests `term_hub/tests.rs`, `tests_life.rs` đã bổ sung `resume: None`.
- Test mới: `host-core/term_hub/tests.rs::agent_resume_reaches_the_spawn_spec_and_drops_the_launch_flags` (claude + codex, spec.resume, JSON `resume`, launch thường resume None); `term/hub.rs` `term_open` chuyển resume; `tests/ui_round8.rs::resume_reaches_the_hub_open_request_...` (claude + codex, launch thường None); `layout_ops.rs` test trên.
- LOW: `quick_view.rs` bỏ `&` thừa trong `visible(list, ..)` (2 chỗ); `extras.rs` 303 -> 299 dòng.
- Nghi ngờ compile: `TerminalView::hub_agent` đổi tham số sang `Option<LocalFallback>` (call site duy nhất `view.rs:~203`); `view.rs` `l.resume.is_none().then(|| LocalFallback { cwd: l.cwd.clone(), command })` chuyển `command` vào closure; `SpawnSpec::to_value` giả định không ghi khóa `launch` khi `None`; `LocalLaunch` thêm trường nên mọi literal đã sửa (3 trong `layout.rs`). Lệnh test sau khi gộp: `cargo test -p host-core term_hub`, `cargo test -p orrery-win --lib workspace`, `--test ui_round8`.

## Vòng 3 (sửa 7 mục review vòng 2; CHƯA COMPILE, CHƯA CHẠY TEST)
1. Enter / Up / Down chỉ chạy hàng đang chọn khi focus ở chính form (`self.focus.is_focused(window)`); focus trong ô gõ thì bỏ chọn, Up/Down để ô tự xử lý, Enter giữ nghĩa cũ (tạo session). Test `enter_in_the_branch_field_never_runs_the_selected_row` (tái hiện qua `set_mode(New)` focus ô branch).
2. Repo so bằng `core_vm::entities::dir_key` cả 2 phía (`root_launch.rs` chuẩn hoá `repos`, `quick::is_repo` chuẩn hoá project). Test `D:/w/x` với `D:\w\x`, khác hoa thường, dấu `/` cuối.
3. `resumes_here()` đọc cache `NewSession.resume_cache`, làm mới bằng `refresh_resumes()` gọi từ `new`, `with_extras`, `set_agent`, `select_machine`, `select_project` (mọi đường đổi project / agent / machine / extras).
4. `sel` về None khi đổi agent, project (`pick_project`), machine, mode, lưu template.
5. `quick()`, `resume()`, `launch_in()`, `create()`, nút Create đều chặn khi `busy()` (`creating` hoặc `checking`).
6. Resume kiểm thư mục lúc bấm bằng `cx.background_spawn(Path::is_dir)`; không còn thì không mở pane, hiện lỗi trong form (`launch.resume.gone`, en + vi). Hệ quả: test tích hợp resume thành công không viết được vì thư mục fixture (`/Users/dev/...`) không tồn tại thật; đường thành công chỉ được phủ bởi test `resume_request` (đơn vị) và test Home, CHƯA có test e2e resume mở pane.
7. Thêm hàng Dev URL disabled ("Dev URL cần pane trình duyệt, Windows chưa có"), đứng đầu hàng mở nhanh, không vào danh sách phím.
- Nghi ngờ compile thêm: `view.rs` `on_key` dùng `FocusHandle::is_focused(&Window)` với `window: &mut Window`; `quick_view.rs::resume` dùng `cx.background_spawn(async move { Path::is_dir })` rồi `cx.spawn(async move |this, cx| ...)` giống mẫu `create()`; `NewSession.resume_cache` là `pub(super)`.

## Vòng 2 (sửa theo review, thay thế các dòng cũ bên dưới khi mâu thuẫn)
- Session id thật: `vm/dto.rs::Terminal` thêm `claude_session_id`, `codex_session_id` (mọi chỗ dựng `Terminal {}` đều có `..Default::default()`; patch / merge terminal đi qua `apply_patch` bằng JSON nên mang trường mới, serde camelCase khớp core).
- Bỏ bản viết lại: xoá `is_session_id` (dùng `core_vm::workspace::clean::is_agent_session_id` trong `resume_command`), xoá `collect` / `within` / `for_project` cũ. `features/launch/resume.rs` gọi `core_vm::workspace::launch::launch_resumables` + dùng `ResumeItem` của core (re-export). Phần win giữ lại: `SessionTerm` snapshot (đã bỏ pane đang mở, cwd qua `safe_cwd`, max 400), `Extras.live_sessions` (session id của terminal CÒN SỐNG, lọc theo session id), 8 hàng + xem thêm, map sang `LaunchRequest` (qua `resume_command` + `is_safe`).
- Không ghi project defaults khi resume / Home / Duyệt thư mục: `NewSession.remember` (mặc định true), view đặt false trước khi emit, `remembered()` trả None. Không sửa `root_ops.rs`.
- Test mới dùng dữ liệu giống thật: terminal id khác session id, Codex `codex:x`, session đã resume đang chạy thì ẩn, 2 terminal cùng session id ra 1 hàng (bản mới nhất), terminal đang mở pane bị bỏ, session id rỗng / sai bị bỏ; test tích hợp `launch_lch7.rs` cập nhật theo.
- Điểm nghi ngờ thêm: `launch_resumables` nhận `&[LaunchTerm]` nên `resumes_here()` dựng lại `Vec<LaunchTerm>` mỗi lần gọi (max 400 phần tử, chỉ khi render / bấm phím); `LaunchTerm` không có `PartialEq` nên win giữ `SessionTerm` riêng cho `Extras` (derive `PartialEq`). Nhánh `LaunchEvent::Quick` do main thêm ở `root_ops.rs`.

## Đã đổi
- `apps/win/src/vm/launch.rs`: `LaunchRequest.resume: Option<String>`; `is_session_id` (UUID trần), `resume_command` (`claude --resume <id>` / `codex resume <id>`, qua `is_safe`); `command()` trả lệnh resume khi có `resume`; test mới.
- `apps/win/src/features/launch/resume.rs` (mới): `ResumeItem`, `collect(state, open)` (bỏ session đang chạy / đã mở pane / id không phải UUID / cwd có ký tự điều khiển / provider khác claude, codex; dedup giữ bản mới nhất; max 400), `for_project`, `visible` / `hidden` (max 8 + "xem thêm"), `when`; `impl NewSession`: `show_resume`, `resumes_here`, `resume_request`, `quick_ctx`, `quick_project`. Test: `resume/tests.rs`.
- `features/launch/quick.rs` (mới): `QuickKind`, `QuickRow` (disabled kèm key lý do), `rows(ctx)`, `action_for`, `is_repo`, `NavKey`, `step`. Test: `quick/tests.rs`.
- `features/launch/quick_view.rs` (mới): section "Tiếp tục session", section "Mở nhanh", điều hướng mũi tên, Enter chạy, Browse bằng `cx.prompt_for_paths` (async), Home, resume, `selected()`.
- `features/launch/view.rs`: `LaunchEvent::Quick(QuickAction)`; field `sel` / `more` / `browsing`; Up / Down / Enter; render 2 section; gõ branch thì bỏ `sel`.
- `features/launch/extras.rs`: `Extras.resumes`, `Extras.repos`. `model.rs`: `resume: None`. `mod.rs`: đăng ký `quick`, `quick_view`, `resume`, export `QuickAction`.
- `apps/win/src/app/root_launch.rs`: `launch_extras` điền `resumes` + `repos` (từ vm state, không IO); `launch_quick(action)` mở tool Files / Changes.
- `apps/win/i18n/en.json`, `vi.json`: 15 key `launch.resume*`, `launch.quick`, `launch.q.*` (thêm sau `launch.hint`).
- `apps/win/tests/launch_lch7.rs` (mới): 5 test gpui (resume bằng phím, không liệt kê live / id sai, Home, hàng disabled bị bỏ qua, Mở file).

## PATCH BẮT BUỘC cho main: `apps/win/src/app/root_ops.rs`
Trong `open_launcher_in`, `match ev` của `subscribe_in` (~dòng 237-248), thêm 1 nhánh cạnh `LaunchEvent::Dismiss => None,` (thiếu thì lỗi non-exhaustive match):

```rust
LaunchEvent::Quick(a) => {
    let a = a.clone();
    this.close_overlay(window, cx);
    this.launch_quick(a, window, cx);
    return;
}
```

`launch_quick` là `pub(super)` trong `root_launch.rs`.

## Tiêu chí brief
1. Tiếp tục session theo project, session đã kết thúc, resume trong pane mới: đạt (đọc code). Dùng `Terminal.id` làm session id vì dto win không có `claudeSessionId` / `codexSessionId` (id không phải UUID thì bị bỏ).
2. Hàng mở nhanh: Trình duyệt (disabled: win chưa có pane browser), Mở file (tool Files), Thay đổi (chỉ khi project là repo), Git Log (disabled: win chưa có pane log), Duyệt thư mục, Home: đạt. Dev URL: KHÔNG làm, win không có nguồn dev URL và không có đích browser.
3. Kiểm an toàn id + cwd: đạt. Session đang chạy không hiện: đạt. Max 8 + xem thêm: đạt.
4. Tải nền / đang tải / lỗi + thử lại / seq: không áp dụng, danh sách lấy đồng bộ từ `vm.state` trong bộ nhớ (không IO), lọc theo project lúc render nên đổi project không có kết quả cũ. Trạng thái rỗng: có (`launch.resume.none`).
5. Resume chỉ mở pane khi bấm, không gửi prompt: đạt (`prefill: None`).
6. Duyệt thư mục không chặn UI: đạt, dùng `cx.prompt_for_paths` (cùng nguồn `host_pump.rs` dùng) thay vì `HostUi::pick` vì `HostUi::pick` chặn thread gọi.
7. Phím: Up / Down qua các hàng, Enter chạy hàng đang chọn (không chọn thì tạo session như cũ), Esc như cũ: đạt.
8. Ảnh harness dark + light `docs/qa/native/win/LCH7/`: **CHƯA NHÌN** (cấm build).

## Điểm nghi ngờ khi compile
- `quick_view.rs` `browse`: kiểu `answer.await.ok().and_then(Result::ok).flatten()` chép từ `host_pump.rs:64-67`; `cx.prompt_for_paths` gọi qua deref `Context<Self>` sang `App`.
- `quick_view.rs` `resume_section` / `quick_section`: `kit::option_card(...).on_click(cx.listener(move ...))` closure `move` với `key.clone()`.
- `launch_lch7.rs`: `vm.update(cx, |m, _| m.state.terminals.push(..))` rồi mở launcher; giả định fixture không ghi đè `state` khi `run_until_parked`. Phím "up" / "down" giả định không có action binding nuốt trong key_context `NewSession`.
- `root_launch.rs`: `vm.worktrees.table.mains()` chỉ có repo đã được vm probe; project chưa probe thì ẩn hàng Thay đổi.
- Test `open_file_row_opens_the_files_tool_for_the_selected_project` cần patch root_ops mới đạt.
- Lệnh chạy sau khi gộp: `cargo test -p orrery-win --lib launch`, rồi `cargo test -p orrery-win --test launch_lch7 --test launch_p510 --test launch_p510b`.

## Ghi chú / ngoài phạm vi
- Handler `LaunchEvent::Create` trong `root_ops.rs` luôn ghi `project_defaults` theo project đang chọn trong form, kể cả khi bấm Home / Duyệt thư mục / resume. Agent giống nhau nên vô hại, nhưng Home / Browse ghi default cho project không liên quan. Muốn sạch: bỏ `remembered` khi `r.resume.is_some()` hoặc cwd lệch project (việc của chủ `root_ops.rs`).
- i18n thêm thẳng vào `en.json` / `vi.json` (không tạo file con vì `ui/i18n.rs` phải đăng ký).
- `native-arch-check`: 1 vi phạm có sẵn (`ui-base/.../generated.rs` 4122 dòng), không thuộc gói này. `rustfmt --check` chỉ báo khác biệt xuống dòng, cú pháp parse được.

## Đề xuất
- Index: `.code_index/win-launch.md` thêm dòng cho `features/launch/{resume,quick,quick_view}.rs`: resume list + hàng mở nhanh; bất biến: id chỉ UUID trần, cwd qua `safe_cwd`, resume không gửi prompt.
- Commit: `feat(win): continue finished sessions and quick open rows in the launch form (WIN-LCH7)`
