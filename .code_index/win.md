# win: app Windows GPUI (`apps/win`, khung sớm)

Khung app native Windows theo wireframe Orca (`.planning/native-ui/wireframe-orca/`), cây module SPEC-05 §1.2. Workspace Cargo riêng, toolchain 1.100.1, pin `gpui-kit =0.13.0` + `gpui-pre =0.3.16` (`apps/win/GPUI_PIN.md`). Chạy được trên mac. Kit + token + syntax: `win-kit.md`. Report: `.planning/native-ui/wp/WIN-SKELETON-report.md`. Board, banner, snooze / ghi chú, rail peek / phím / 3 bề rộng, workspace P5, chip clash P8: `win-monitor.md`. Core thật in-process: `win-host.md`. P8-P11 (kênh ccm, trang công cụ, Settings): `win-tools.md`.

## Đường vào

| Việc | File |
|---|---|
| `main` | `boot::run` (xem `core-instance.md`): `boot/single.rs::start` trước mọi thứ. Bản `host` đi `host_core::facade::instance_acquire`, `publish(&CoreSlot)` chờ core ready; không `host` thì `core_instance` trực tiếp; `boot/tauri_compat.rs` giữ plugin 4.x. |
| Cờ | `boot/args.rs::parse` (`--fixture`, `--load=30x6` (LoadSource, churn 300 ms), `--core=addr`, `--peers`, `--theme`, `--locale`, `--open=a,b`, `--shell`, `--chat`, `--page=inbox\|orbit\|usage\|gallery`, `--select=<sid>` (Quỹ đạo + chi tiết), `--overlay=new\|jump\|palette\|settings[:general\|shortcuts\|about]`, `--query`, `--find`, `--tool=changes\|files\|diff:<sid>\|changes:<path>`, `--reveal=path:line`, `--size`, `--no-cache`, `--no-prefs`) |
| Cửa sổ | `window/main_win.rs::run`, `install_globals`, `apply_start_ui`; `window/qa_shot.rs` (feature `qa-shot`); `window/gallery.rs`. Bounds, đóng = ẩn: `win-window.md` |
| Root | `app/root.rs` (dựng, render, title), `app/root_ops.rs` (`run(Command)`, overlay, `view_diff`, `review`), `app/keymap.rs` (+ `shortcut_rows` cho Settings), `app/commands.rs` |
| Ghép | `app/tools.rs::AppToolPanes { services, vm }` (Changes nhận `ChangesDeps`, `comment_targets`: session local có provider + cwd cùng repo), `app/notify_hub.rs`, `app/os_hub.rs` (`OsHub`: theme -> titlebar, tray + `OsEvent`, `win-tray.md`; `AUMID`, `instance_key`, `app/settings_win.rs::open_settings(cx, page, …)`, `app/confirm.rs` (`ConfirmClose`: đóng pane / xoá session đã xong, chỉ sau hộp xác nhận) |

## Tầng

| Tầng | File chính |
|---|---|
| Nguồn phiên | `vm/source.rs` (`SourceMsg::Host`), `vm/feed.rs`, `vm/host_view.rs`, `vm/host_tree.rs`, `vm/host_usage.rs`, `vm/core_feed.rs`, `vm/core_source.rs` (mặc định, xem `win-host.md`), `vm/dev_core.rs` (WS, backoff max 10s, đọc timeout 250 ms để gửi lệnh, xin `toolSpans.get` 2h khi nối), `vm/commands.rs` (`CoreCommand`: `terminal.alias`, `terminal.dismiss`, `toolSpans.get`; `ChannelCommands` / `RecordingCommands`), `vm/fixture.rs`, `vm/fixture_peers.rs`, `vm/fixture_orbit.rs` (span, usage mẫu, `load` + `LoadSource`) |
| DTO, cây | `vm/dto.rs` (+ `ToolSpan`, `usage.*`, `resetsAt`), `vm/state.rs` (span max 4000 upsert theo id, `UsageState` + `rev`), `vm/status.rs`, `vm/tree.rs` (`apply_pins`) |
| Quỹ đạo, Usage | `vm/orbit.rs` (`build_sessions`, `segments` 10 phút, `StatusFilter`, `OrbitFilter` tìm bỏ dấu `vm/fold.rs`), `vm/orbit_lanes.rs` (lane theo máy + project, cần bạn trước, ghim lên đầu, hàng agent), `vm/orbit_detail.rs` (timeline agent 30 phút, file đã đụng từ `path`/`access` của span, hoạt động), `vm/usage.rs` (token hôm nay / 7 / 30 ngày, theo ngày / model / project, limit + giờ reset; không ước tính chi phí) |
| Git đọc | `vm/git.rs` (types, `GitSource` có method ghi mặc định `Unavailable`, `is_valid_ref_name`), `vm/git_parse.rs` (status `-z` có `staged` / `unstaged`, worktree, `parse_branches`, `commit_summary`), `vm/git_process.rs` (`exec` có stdin + stderr, timeout 10s kill, `top_level` cache, `diff_side` Unstaged / Staged), `vm/git_patch.rs::DiffPatch` (tách hunk, `patch(i)`), `vm/diff.rs::parse_diff` |
| Git ghi | `vm/git_write.rs`: chỉ `add`, `restore`, `rm --cached`, `apply [--cached] [--reverse]`, `clean -f` (1 file untracked), `commit -m` (60s), `switch` (tên qua `is_valid_ref_name`); lỗi = `Rejected(3 dòng stderr đầu)`. Test repo tạm thật. `vm/git_sample.rs::SampleGitSource` (fixture, giữ trạng thái + `log()`) |
| Theo dõi file | `vm/watch.rs`: `RepoWatcher` (`FsWatcher` = notify đệ quy, thread riêng gom 400 ms, max 2s, bỏ `target`, `node_modules`, `.git/objects`…; `.git/index`, `HEAD`, `refs` vẫn tính), `ManualWatcher` (test), `NoWatcher` (fixture) |
| Ghi chú diff | `vm/comments.rs` (`DiffComment`, `CommentTarget`, `build_prompt` max 6000 ký tự, snippet 4 x 200, `is_stale`), `vm/notes.rs` (`NoteStore`: `FileNoteStore` `<prefs>/diff-notes-v1/<fnv repo>.json` max 100, `MemoryNoteStore`; stale tính lại khi nạp) |
| Khác | `vm/worktrees.rs`, `vm/files.rs`, `vm/prefs.rs` (+ `pinned` max 200, `changes_side` / `files_side: SidePanel { width, collapsed }`, `code_wrap`), `vm/prefs_store.rs`, `vm/notify.rs`, `vm/services.rs` (+ `watcher`), `vm/pane_input.rs` (+ `insert` = dán không Enter, `PidBook`), `vm/machines.rs`, `vm/launch.rs`, `vm/model.rs` |
| OS (`os/`) | thuần: `instance.rs` (`class_name`, `fnv64`), `links.rs` (`orrery://session/<m>/<id>`), `toast.rs::toast_xml`, `badge.rs::badge_rgba`, `theme.rs::colorref`, `cfg(windows)` trong `os/win/` (toast WinRT, tray message-only window + menu, `dialog.rs` MessageBox + hook CBT, AUMID). `build.rs` nhúng icon + VERSIONINFO chỉ khi host + target là Windows |
| Feature | `orbit/` (`view.rs` state + lọc, `render.rs` lane / session / agent `uniform_list` + menu chuột phải, `detail.rs` panel chi tiết), `usage/`, `rail/` (`menu.rs`: Mở, Đổi tên inline, Ghim, Xem thay đổi, Xem trong Quỹ đạo, Đóng pane / Xoá khỏi danh sách qua xác nhận), `workspace/` (chip "Xem thay đổi (N)" ở header pane session -> `WorkspaceEvent::ViewDiff`), `inbox/`, `launch/`, `changes/` (`model.rs` thuần, `view.rs`, `actions.rs` ghi git, `comments.rs`, `render.rs`, `render_diff.rs`), `files/` (syntax, wrap, `resizable_split`), `settings/` (11 trang, `win-tools.md`), `palette/`, `statusbar/` |
| Terminal | `term/session.rs`, `term/view.rs`, `term/input.rs`, `term/paint.rs` |
| Terminal vẽ | `term/{rows,cache,font,element}.rs`, ảnh `tests/golden/term/` |

## Bất biến

- Git ghi chỉ khi chủ nhân bấm; discard file / hunk và switch khi cây bẩn phải qua hộp xác nhận (`Confirm`); mọi lệnh git chạy `background_spawn`, `busy` khoá nút. Không `push`, `reset`, `--force`.
- Ghi chú diff: `PaneInput::insert` chỉ khi bấm "Gửi cho agent" (nhiều pane thì chọn trong menu), dán không Enter (DCM-005).
- Không tự mở Changes / file khi session xong lượt: chỉ chip ở header pane, card Inbox, thông báo; mở khi chủ nhân bấm.
- Changes tự tải lại theo `RepoWatcher` (đã gom), không poll.
- Thông báo chỉ khi cửa sổ không active + prefs bật. "Review with Codex" chỉ khi bấm, chỉ local.
- Phím: `ctrl-shift-o` Quỹ đạo, `ctrl-shift-u` Usage, round 6 xem `win-monitor.md`; `ctrl-k` / `ctrl-j` không bind trong Terminal; `ctrl-b` ẩn cột trái, `alt-z` wrap (Files, Changes), `ctrl-enter` commit (Changes).
- Quỹ đạo / rail: chọn session chỉ hiện chi tiết, pane chỉ mở khi bấm nút / menu. Đóng pane hay xoá session đã xong luôn qua `ConfirmClose`; không có kill process của core (core chưa có lệnh).
- Usage chỉ hiện số từ `usage.*` / `limits`; chưa có dữ liệu thì empty state, không ước tính.
- Thông báo xin quyền (`waitingFor` chứa `permission` hoặc câu hỏi kind Permission) = `NotifyKind::Security`: bỏ giới hạn / gom, id riêng mỗi lần, thread `security`, toast `scenario=reminder`.
- Worktree mới: `git worktree add [-b] <repo>-wt/<branch>` chỉ khi bấm Tạo (timeout 130s), rồi mở session ở đó. `orrery://` chỉ đăng ký HKCU ở bản release (hoặc `ORRERY_WIN_PROTOCOL=1`).
- Galaxy `#000000`. Không comment trong code.

## Liên kết

SPEC-05, SPEC-04, SPEC-08a P7, SPEC-11, `.planning/PLAN-orca-ui.md`. Crate chỉ đọc: `apps/core/crates/ui-base`, `term-core`. Kit mac: `mac.md`, `mac-kit.md`.
