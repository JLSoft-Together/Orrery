# win: app Windows GPUI (`apps/win`, khung sớm)

Khung app native Windows theo wireframe Orca (`.planning/native-ui/wireframe-orca/index.html`), cây module theo SPEC-05 §1.2. Workspace Cargo riêng (`apps/win/Cargo.toml`, `Cargo.lock` riêng, `rust-toolchain.toml` = 1.100.1), cặp pin `gpui-kit =0.13.0` + `gpui-pre =0.3.16` (`apps/win/GPUI_PIN.md`). Chạy được trên mac (backend GPUI macOS) để dev / test / chụp. Report: `.planning/native-ui/wp/WIN-SKELETON-report.md` (Round 1 + Round 2).

## Đường vào

| Việc | File |
|---|---|
| Vào app, cờ dòng lệnh | `apps/win/src/boot/args.rs::parse` (`--fixture`, `--core=addr`, `--peers`, `--theme`, `--locale`, `--open=a,b`, `--shell`, `--chat`, `--page=inbox`, `--overlay=new\|jump\|palette`, `--query`, `--find`, `--size`, `--no-cache`) |
| Mở cửa sổ, global, máy ghép fixture, `PaneInput` | `apps/win/src/window/main_win.rs::run`, `install_globals`, `apply_start_ui` |
| Chụp offscreen (feature `qa-shot`) | `apps/win/src/window/qa_shot.rs::schedule` (env `ORRERY_WIN_SHOT`, `ORRERY_WIN_SHOT_DELAY_MS`) |
| Root: rail + trang (Workspace / Inbox) + overlay (palette / session mới) | `apps/win/src/app/root.rs::Root`, `app/keymap.rs::bindings`, `app/commands.rs::{commands,sessions,worktrees,catalog}` |

## Tầng

| Tầng | File chính |
|---|---|
| Nguồn dữ liệu | `vm/source.rs::SessionSource`, `vm/dev_core.rs::DevCoreSource` (WS `/ws`, backoff max 10s), `vm/fixture.rs` (máy local: 3 session orrery + 2 màn ANSI), `vm/fixture_peers.rs` (mac-mini full LAN, win-pc chat offline, câu hỏi) |
| DTO + reducer | `vm/dto.rs` (thêm `GitDiffStat`), `vm/state.rs::MonitorState`, `vm/status.rs`, `vm/tree.rs::{build_all,build_machine}` (máy > project > nhánh > session > subagent, `youngest` cho timer) |
| Máy, trả lời, mở session | `vm/machines.rs` (`PeerRole` view/chat/full, `MachineLink`, `MachineReach`, `MachineInfo`, `PendingQuestion`, `SessionRef`), `vm/pane_input.rs` (`PaneInput`, `DevPaneInput`, `UnavailablePaneInput`, `AnswerOutcome`), `vm/launch.rs` (`LaunchAgent`, `LaunchRequest`, `launch_argv`) |
| Store | `vm/model.rs::VmModel` (gom batch, `set_machines`, `state_of`, `questions_of`, 1 timer tuổi chung `tick_interval` 1 s / 30 s) |
| Feature | `features/rail/` (máy ghép + role tag), `features/workspace/` (`layout.rs` thuần: `move_tab`, `resize_seam`, `reset_seam`, `TabKind::Local(LocalLaunch)`), `features/inbox/` (`model.rs` thuần: `build`, `InboxState::answer`, `counts`), `features/launch/` (`model.rs::NewSession`, `view.rs::NewSessionView`), `features/palette/` (`PaletteView` dùng `TextInput`), `features/statusbar/` |
| Terminal | `term/session.rs::TermSession::spawn` (shell hoặc `claude` / `codex`), `term/view.rs` (render, find bar, action `Copy` / `Paste` / `Find`), `term/input.rs` (phím, IME, chuột chọn chữ, link Ctrl/Cmd + click, `paste_bytes`), `term/select.rs` (alacritty `Selection`, `spans`, `reveal`), `term/find.rs` (`find_hits`, `FindState`), `term/paint.rs` (`Overlay`: chọn / match / link) |

## Bộ kit (tên theo SPEC-04 §5, khớp kit mac)

| Nhóm | API (`crate::ui::kit::*`) |
|---|---|
| Token | `Space`, `Radius`, `Size` (thêm DIALOG 640, OPTION 40 / 36, PAGE_HEAD 48, SEAM_HIT 8, FIND_W, INBOX_MAX), `Type` (thêm LG 15) ở `ui/tokens.rs`; màu qua `Theme`, `theme::mix` |
| Terminal palette | `ui/term_palette.rs::for_theme`: light = nền `#fbfbfc` + ANSI tối (giống mac), dark = token, galaxy = đen |
| Chữ, icon | `text`, `body`, `caption`, `heading`, `mono`, `truncate`, `strong`, `icon`, `icon_lg`; `Tone` |
| Nút, chip | `button`, `icon_button`, `chip`, `filter_chip`, `tone_chip`, `kbd`, `segmented` + `segment`, `button_row` |
| Trạng thái | `status_icon`, `status_badge`, `status_label`, `attention_badge`, `count`, `tag`, `dot`, `meter` |
| Danh sách, khung | `list_row`, `indent`, `fold_slot`, `menu_section`, `panel`, `card(tint)`, `code_block`, `page_header`, `group_header`, `sidebar`, `chrome_bar`, `tab_strip`, `tab`, `pane_header`, `split_divider`, `seam` + `seam_hit`, `rule`, `vrule`, `scrim` |
| Nổi, hộp thoại | `popover`, `menu_item`, `tip`, `dialog`, `field_group`, `option_card` + `OptionSpec`, `radio`, `field_box`, `DragGhost` / `drag_ghost_at` |
| Nhập | `TextInput` (entity: IME qua `EntityInputHandler`, caret, dán, `InputEvent::Changed`; logic thuần `ui/text_edit.rs::TextEdit`), `text_field` (chỉ hiển thị) |
| Rỗng | `empty_state`, `shimmer` |

## Bất biến

- Feature chỉ ghép kit + token: `tests/arch.rs` chặn `px(`, màu thô, `font(`, `.child("…")`, import chéo feature, comment, file > 400 dòng, khoá i18n dùng trong code phải có ở cả `en` lẫn `vi`.
- Nút trả lời ở Inbox chỉ gọi `PaneInput` khi chủ nhân bấm (ngoại lệ 6); dựng Inbox không bao giờ gửi (test `building_never_answers_and_click_answers_once`, `tests/ui_flows.rs`). Một câu đã `Sent` thì khoá nút; `Unavailable` cho bấm lại. Máy role view: nút tắt.
- Máy ghép: mở pane / tạo session chỉ khi `can_open_pane` (local hoặc online + role full); tạo session trên máy ghép bị chặn (`LaunchBlock::Remote`) tới SPEC-11.
- `ctrl-k`, `ctrl-j` không bind trong `Terminal` (`NoAction`); terminal dùng `ctrl-shift-c/v/f` (mac `cmd-c/v/f`). Phím terminal chỉ xử lý khi chính terminal đang focus (find bar không gửi phím vào PTY).
- Không vòng lặp nền ngoài timer tuổi chung (1 s khi có session < 60 s, còn lại 30 s; chỉ notify khi cây đổi). Không timer theo từng dòng.
- Galaxy: canvas / chrome / surface / well / terminal = `#000000`. Font UI: hệ thống (`Segoe UI Variable Text` + fallback `Segoe UI`, mac `.SystemUIFont`), SPEC-04 không bundle font UI mặc định.
- Không comment trong code; "tại sao" ghi ở đây hoặc report.

## Liên kết

SPEC: `.planning/native-ui/SPEC-05-win-gpui.md`, `SPEC-04-design-system.md`, `SPEC-11-desktop-pairing.md`, `.planning/PLAN-orca-ui.md`. Crate chỉ đọc: `apps/core/crates/ui-base`, `apps/core/crates/term-core` (links, copy, search). Kit mac tương ứng: `mac.md`.
