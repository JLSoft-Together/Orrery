# win: app Windows GPUI (`apps/win`, khung sớm)

Khung app native Windows theo wireframe Orca (`.planning/native-ui/wireframe-orca/index.html`), cây module SPEC-05 §1.2. Workspace Cargo riêng (`apps/win/Cargo.toml`, `Cargo.lock` riêng, toolchain 1.100.1), pin `gpui-kit =0.13.0` + `gpui-pre =0.3.16` (`apps/win/GPUI_PIN.md`). Chạy được trên mac để dev / test / chụp. Report: `.planning/native-ui/wp/WIN-SKELETON-report.md` (Round 1-3).

## Đường vào

| Việc | File |
|---|---|
| Cờ dòng lệnh | `boot/args.rs::parse` (`--fixture`, `--core=addr`, `--peers`, `--theme`, `--locale`, `--open=a,b`, `--shell`, `--chat`, `--page=inbox`, `--overlay=new\|jump\|palette\|settings`, `--query`, `--find`, `--tool=changes\|files\|diff:<sid>\|changes:<path>`, `--reveal=path:line`, `--size`, `--no-cache`, `--no-prefs`) |
| Mở cửa sổ, global (prefs, theme, i18n), `Services` | `window/main_win.rs::run`, `install_globals`, `apply_start_ui` |
| Chụp offscreen (feature `qa-shot`) | `window/qa_shot.rs::schedule` (env `ORRERY_WIN_SHOT`, `_DELAY_MS`); `--overlay=settings` chụp cửa sổ Settings |
| Root | `app/root.rs::Root` (dựng, render, title), `app/root_ops.rs` (`run(Command)`, overlay, `view_diff`, `review`, launcher lưu prefs), `app/keymap.rs`, `app/commands.rs` |
| Ghép feature | `app/tools.rs::AppToolPanes` (impl `ToolPanes`: tạo `ChangesView` / `FilesView`, `reveal`, `focus`), `app/notify_hub.rs::NotifyHub`, `app/settings_win.rs::open_settings` (1 cửa sổ, dùng lại nếu đang mở) |

## Tầng

| Tầng | File chính |
|---|---|
| Nguồn phiên | `vm/source.rs::SessionSource`, `vm/dev_core.rs` (WS, backoff max 10s), `vm/fixture.rs`, `vm/fixture_peers.rs` |
| DTO + reducer + cây | `vm/dto.rs`, `vm/state.rs`, `vm/status.rs`, `vm/tree.rs::{build_all, build_with}` (máy > project > worktree > session > subagent; `build_with` nhận `WorktreeTable`: cwd trong worktree phụ gộp về project chính) |
| Git (trait) | `vm/git.rs` (`GitSource`, `GitFileChange`, `GitWorktree`, `parse_status` -z, `parse_worktrees`), `vm/git_process.rs` (`ProcessGitSource`: `git -C`, chỉ đọc, `GIT_OPTIONAL_LOCKS=0`, timeout 10s kill; `SampleGitSource` cho fixture), `vm/diff.rs::parse_diff` (max 20 000 dòng) |
| Worktree | `vm/worktrees.rs` (`WorktreeTable::lookup` đi ngược lên thư mục cha, `WorktreeIndex::{ensure, refresh}` hỏi 1 lần mỗi cwd, refresh min 5s); `VmModel::{set_git, refresh_worktrees}` chạy `git worktree list --porcelain` nền, Root gọi refresh khi cửa sổ được focus |
| File | `vm/files.rs` (`FileSource`, `LocalFileSource`, `SampleFileSource`, ẩn `.git`, đọc max 2 MB, nhị phân = có byte 0 trong 8 KB đầu) |
| Prefs | `vm/prefs.rs::Prefs` (file `prefs-v1.json` ở config dir, env `ORRERY_WIN_PREFS_DIR`; theme, locale, `term_font` 10..22 mặc định 13, `default_agent`, `last_agent`, model theo agent, `group_weights`, `notifications`), `vm/prefs_store.rs` (Global, `update` ghi nền sau 400 ms) |
| Thông báo (O13) | `vm/notify.rs` (`NotifyTracker` chỉ báo khi đổi trạng thái sau lần đầu, `NotifyPolicy` max 3 / project / 60s rồi gom "+N", `Notification` id `session:<máy>/<id>` + thread `project:<tên>`, trait `Notifier`, `LogNotifier` stub, `RecordingNotifier`) |
| Dịch vụ | `vm/services.rs::Services` (`input`, `git`, `files`, `notifier`; `dev(fixture, peers)`) |
| Máy, trả lời, launch | `vm/machines.rs`, `vm/pane_input.rs`, `vm/launch.rs` (`LaunchAgent` serde, `models()`, `WorktreeChoice`, `LaunchRequest::command` chỉ token an toàn, `REVIEW_COMMAND`, `launch_argv`) |
| Store | `vm/model.rs::VmModel` (gom batch, 1 timer tuổi chung, worktree index) |
| Feature | `rail/` (`rows.rs::show_model` ẩn tag model trước khi cắt tên), `workspace/` (`layout.rs`: `TabKind::Tool(ToolTab)`, `drop_to_new_group`, `weights` / `apply_weights`; `view.rs` thao tác; `render.rs` vẽ + mép thả; `tools.rs::{ToolPanes, resolve_link}`), `inbox/` (`ViewDiff`, `Review`), `launch/` (`model.rs` worktree Tạo mới / Có sẵn / Gốc + model, `parts.rs` các khối), `changes/` (`ChangesView`, diff ảo hoá), `files/` (`tree.rs` cây lười + `find`, `view.rs`, `render.rs`), `settings/` (`SettingsView`, `apply_theme`, `apply_locale`, `step_term_size`), `palette/`, `statusbar/` |
| Terminal | `term/session.rs`, `term/view.rs` (`TermEvent::OpenFile`, cỡ chữ từ prefs), `term/input.rs` (link URL mở trình duyệt, link file phát event), `term/paint.rs` (`measure(font)` xoá cache dòng khi đổi cỡ) |

## Bộ kit (SPEC-04 §5, khớp kit mac)

| Nhóm | API (`crate::ui::kit::*`) |
|---|---|
| Token | `Space` (+ `TREE_INDENT` 10), `Radius`, `Size` (+ `DROP_EDGE`, `TREE`, `GUTTER`, `CODE_ROW`, `SETTINGS_W/H`, `STEP`), `Type`; màu qua `Theme`, `theme::mix` |
| Chữ, icon | `text`, `body`, `caption`, `heading`, `mono`, `truncate`, `strong`, `icon`, `icon_lg`, `text_width`, `tag_width`; `Tone` |
| Nút, chip | `button`, `icon_button`, `chip`, `filter_chip`, `tone_chip`, `kbd`, `segmented` + `segment`, `button_row` |
| Trạng thái | `status_icon`, `status_badge`, `status_label`, `attention_badge`, `count`, `tag`, `dot`, `meter` |
| Danh sách, khung | `list_row`, `indent` (bước `TREE_INDENT`, max độ sâu 6), `fold_slot`, `menu_section`, `panel`, `card`, `code_block`, `code_line` + `CodeLine` + `LineTone` (gutter, dấu +/-, tô match tìm), `page_header`, `group_header`, `sidebar`, `chrome_bar`, `tab_strip`, `tab`, `pane_header`, `seam` + `seam_hit`, `drop_edge`, `rule`, `vrule`, `scrim` |
| Nổi, hộp thoại | `popover`, `menu_item`, `tip`, `dialog`, `field_group`, `option_card`, `radio`, `field_box`, `DragGhost` |
| Nhập, rỗng | `TextInput` (IME), `text_field`, `empty_state`, `shimmer` |

## Bất biến

- Feature chỉ ghép kit + token: `tests/arch.rs` chặn số đo / màu / font thô (kể cả chuỗi `font(` trong tên hàm), `.child("…")`, import chéo feature, comment, file > 400 dòng, khoá i18n thiếu `en` / `vi`. Feature không gọi nhau: Root ghép qua event + `ToolPanes`.
- Git chỉ đọc (`status`, `diff`, `worktree list`), luôn chạy nền (`background_spawn`), không bao giờ trên luồng UI. Tạo worktree mới chỉ qua `claude --worktree` (Claude tự tạo), Codex / Shell bị chặn kèm lý do.
- "Review with Codex" chỉ chạy khi chủ nhân bấm (ngoại lệ 9), chỉ session local, mở tab `codex review --uncommitted` ở cwd session.
- Inbox: nút trả lời chỉ gọi `PaneInput` khi bấm (ngoại lệ 6). Máy ghép: tạo session / review bị chặn tới SPEC-11.
- Thông báo chỉ gửi khi cửa sổ không active và prefs bật; cùng session thay thế nhau (id), gom theo project (thread).
- `ctrl-k`, `ctrl-j` không bind trong `Terminal`; terminal dùng `ctrl-shift-c/v/f`; Files dùng `ctrl-f` (context `Files`).
- Không vòng lặp nền ngoài timer tuổi chung; worktree refresh theo focus, max 1 lần / 5s.
- Galaxy: canvas / chrome / surface / terminal `#000000`. Không comment trong code.

## Liên kết

SPEC: `SPEC-05-win-gpui.md`, `SPEC-04-design-system.md`, `SPEC-08a/08b`, `SPEC-11-desktop-pairing.md`, `.planning/PLAN-orca-ui.md`. Crate chỉ đọc: `apps/core/crates/ui-base`, `term-core`. Kit mac: `mac.md`.
