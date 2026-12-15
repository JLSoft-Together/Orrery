# win: app Windows GPUI (`apps/win`, khung sớm)

Khung app native Windows theo wireframe Orca (`.planning/native-ui/wireframe-orca/index.html`), cây module SPEC-05 §1.2. Workspace Cargo riêng, toolchain 1.100.1, pin `gpui-kit =0.13.0` + `gpui-pre =0.3.16` (`apps/win/GPUI_PIN.md`). Chạy được trên mac để dev / test / chụp. Kit + token + syntax: `win-kit.md`. Report: `.planning/native-ui/wp/WIN-SKELETON-report.md` (Round 1-4).

## Đường vào

| Việc | File |
|---|---|
| `main` | `main.rs`: `os::acquire_instance(instance_key)` trước mọi thứ (Secondary thì thoát), `os::set_app_id(AUMID)` |
| Cờ | `boot/args.rs::parse` (`--fixture`, `--core=addr`, `--peers`, `--theme`, `--locale`, `--open=a,b`, `--shell`, `--chat`, `--page=inbox\|gallery`, `--overlay=new\|jump\|palette\|settings[:general\|shortcuts\|about]`, `--query`, `--find`, `--tool=changes\|files\|diff:<sid>\|changes:<path>`, `--reveal=path:line`, `--size`, `--no-cache`, `--no-prefs`) |
| Cửa sổ | `window/main_win.rs::run`, `install_globals`, `apply_start_ui`; `window/qa_shot.rs` (feature `qa-shot`); `window/gallery.rs` |
| Root | `app/root.rs` (dựng, render, title), `app/root_ops.rs` (`run(Command)`, overlay, `view_diff`, `review`), `app/keymap.rs` (+ `shortcut_rows` cho Settings), `app/commands.rs` |
| Ghép | `app/tools.rs::AppToolPanes { services, vm }` (Changes nhận `ChangesDeps`, `comment_targets`: session local có provider + cwd cùng repo), `app/notify_hub.rs`, `app/os_hub.rs` (`OsHub`: theme -> titlebar, số chờ -> tray, `OsEvent` -> mở session / hiện cửa sổ / thoát; `AUMID`, `instance_key`), `app/settings_win.rs::open_settings(cx, page, …)` |

## Tầng

| Tầng | File chính |
|---|---|
| Nguồn phiên | `vm/source.rs`, `vm/dev_core.rs` (WS, backoff max 10s), `vm/fixture.rs`, `vm/fixture_peers.rs` |
| DTO, cây | `vm/dto.rs`, `vm/state.rs`, `vm/status.rs`, `vm/tree.rs` |
| Git đọc | `vm/git.rs` (types, `GitSource` có method ghi mặc định `Unavailable`, `is_valid_ref_name`), `vm/git_parse.rs` (status `-z` có `staged` / `unstaged`, worktree, `parse_branches`, `commit_summary`), `vm/git_process.rs` (`exec` có stdin + stderr, timeout 10s kill, `top_level` cache, `diff_side` Unstaged / Staged), `vm/git_patch.rs::DiffPatch` (tách hunk, `patch(i)`), `vm/diff.rs::parse_diff` |
| Git ghi | `vm/git_write.rs`: chỉ `add`, `restore`, `rm --cached`, `apply [--cached] [--reverse]`, `clean -f` (1 file untracked), `commit -m` (60s), `switch` (tên qua `is_valid_ref_name`); lỗi = `Rejected(3 dòng stderr đầu)`. Test repo tạm thật. `vm/git_sample.rs::SampleGitSource` (fixture, giữ trạng thái + `log()`) |
| Theo dõi file | `vm/watch.rs`: `RepoWatcher` (`FsWatcher` = notify đệ quy, thread riêng gom 400 ms, max 2s, bỏ `target`, `node_modules`, `.git/objects`…; `.git/index`, `HEAD`, `refs` vẫn tính), `ManualWatcher` (test), `NoWatcher` (fixture) |
| Ghi chú diff | `vm/comments.rs` (`DiffComment`, `CommentTarget`, `build_prompt` max 6000 ký tự, snippet 4 x 200, `is_stale`) |
| Khác | `vm/worktrees.rs`, `vm/files.rs`, `vm/prefs.rs` (+ `changes_side` / `files_side: SidePanel { width, collapsed }`, `code_wrap`), `vm/prefs_store.rs`, `vm/notify.rs`, `vm/services.rs` (+ `watcher`), `vm/pane_input.rs` (+ `insert` = dán không Enter), `vm/machines.rs`, `vm/launch.rs`, `vm/model.rs` |
| OS (`os/`) | thuần: `instance.rs` (mutex name, `WM_COPYDATA` encode / decode, `filter_args`), `links.rs` (`orrery://session/<m>/<id>`), `toast.rs::toast_xml`, `badge.rs::badge_rgba`, `theme.rs::colorref`; `cfg(windows)` trong `os/win/` (toast WinRT, tray message-only window + menu, single instance, DWM dark / caption color, AUMID). Ngoài Windows: `NoopShell`, `LogNotifier`. `build.rs` nhúng icon + VERSIONINFO chỉ khi host + target là Windows |
| Feature | `rail/`, `workspace/` (chip "Xem thay đổi (N)" ở header pane session -> `WorkspaceEvent::ViewDiff`), `inbox/`, `launch/`, `changes/` (`model.rs` thuần, `view.rs`, `actions.rs` ghi git, `comments.rs`, `render.rs`, `render_diff.rs`), `files/` (syntax, wrap, `resizable_split`), `settings/` (`view.rs` + `pages.rs`: General / Shortcuts / About), `palette/`, `statusbar/` |
| Terminal | `term/session.rs`, `term/view.rs`, `term/input.rs`, `term/paint.rs` |

## Bất biến

- Git ghi chỉ khi chủ nhân bấm; discard file / hunk và switch khi cây bẩn phải qua hộp xác nhận (`Confirm`); mọi lệnh git chạy `background_spawn`, `busy` khoá nút. Không `push`, `reset`, `--force`.
- Ghi chú diff: `PaneInput::insert` chỉ khi bấm "Gửi cho agent" (nhiều pane thì chọn trong menu), dán không Enter (DCM-005).
- Không tự mở Changes / file khi session xong lượt: chỉ chip ở header pane, card Inbox, thông báo; mở khi chủ nhân bấm.
- Changes tự tải lại theo `RepoWatcher` (đã gom), không poll.
- Thông báo chỉ khi cửa sổ không active + prefs bật. "Review with Codex" chỉ khi bấm, chỉ local.
- Phím: `ctrl-k` / `ctrl-j` không bind trong Terminal; `ctrl-b` ẩn cột trái, `alt-z` wrap (Files, Changes), `ctrl-enter` commit (Changes).
- Galaxy `#000000`. Không comment trong code.

## Liên kết

SPEC-05, SPEC-04, SPEC-08a P7, SPEC-11, `.planning/PLAN-orca-ui.md`. Crate chỉ đọc: `apps/core/crates/ui-base`, `term-core`. Kit mac: `mac.md`, `mac-kit.md`.
