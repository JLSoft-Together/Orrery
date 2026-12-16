# win-monitor: board, banner, đánh dấu session, rail P4, workspace P5 (`apps/win`, round 6)

Phần Monitor + Workspace thêm ở round 6. Khung app: `win.md`, kit: `win-kit.md`. Report: `.planning/native-ui/wp/WIN-SKELETON-report.md` (Round 6).

## VM thuần (`apps/win/src/vm`)

| File | Việc |
|---|---|
| `board.rs` | `BoardColumn` (Running / Needs / Failed / Done, idle + ended + stale vào Done), `board(sessions, filter, snoozed)` (lọc như Quỹ đạo trừ status; snooze xếp cuối, ghim trước), `running_commands` (agent có `currentTool`, working / waiting, bỏ stale / ended; lệnh = `currentToolSummary` cắt 120; lâu nhất trước) |
| `away.rs` | `AwayTracker::leave / back` (≥ `AWAY_MIN_SECS` 120), `AwaySummary` (đã xong = Working lúc rời, giờ Idle / Done; đang chờ; đếm activity `terminal.started/ended`, `agent.completed/failed`) |
| `marks.rs` | `Snoozes` (local, nhả khi hết hạn hoặc `statusSince` đổi; gộp với `state.snoozes` của core), `clean_note` (max 1000), `set_local_note` (max 200), `move_pin` |
| `model_marks.rs` | `impl VmModel`: ghim (`pin_order` giữ thứ tự, `set_pins`, `move_pin`), `rename`, `dismiss`, `set_note` (local + có kênh lệnh: patch + `terminal.note`; còn lại `prefs.notes`), `note_of`, `snooze` (+ `terminal.snooze`), `apply_snoozes` (trừ khỏi `waiting` của cây) |
| `layouts.rs` | `SavedLayout` / `SavedGroup` / `SavedTab` (session, shell cwd, changes, files), `upsert` max 20, `clean_name` max 60 |
| `dto_marks.rs` | `PortConflict` (`resources.conflicts`, `key()`), `SnoozeEntry`, `SnoozesData` (`snooze.updated`) |
| `prefs.rs` | thêm `notes`, `layouts`, `rail_mode: RailMode` (Full / Compact / Icons), `orbit_board`, `board_compact`, `commands_open` |

## Feature

| Chỗ | Việc |
|---|---|
| `features/orbit/board*.rs` | `board.rs` cột + thẻ (meter, file đang đụng, dots subagent, nút "..."), `board_model.rs` thuần (GroupBy status / project / agent qua core-vm `lane_sessions`, done timeline, freeze, phím mũi tên), `board_state.rs`, `board_actions.rs` (hover freeze, lọc project, popover), `board_menu.rs` (menu thẻ + notice 1,8 s), `board_done.rs` (3 dòng + "N nữa") |
| `features/orbit/commands.rs` | thanh + bảng lệnh đang chạy, phím `` ` `` (không khi đang gõ ô tìm) |
| `features/orbit/view.rs` | `board_mode`, `board_compact`, `commands_open`, `compact`, `OrbitEvent::ExitCompact` |
| `features/rail/{view,render}.rs` | 3 bề rộng (`mode_width`, `flatten_mode`), nút `rail-mode` |
| `features/rail/select.rs` | chọn nhiều (Ctrl / Cmd, Shift dải `range_ids`), `bulk`; round 7: mọi hàng session kéo được (`kit::DraggedSession`), thả lên hàng ghim = đổi thứ tự ghim, thả vào workspace = mở (`Layout::drop_session` vào nhóm, `drop_session_edge` nhóm mới) |
| `features/rail/peek.rs` | peek 400 ms + grace 120 ms, `peek_facts`, `kit::floating` |
| `features/rail/keys.rs` | round 7: `ctrl-shift-r` (`FocusRail`) đưa focus vào rail; ↑ ↓ chọn (không mở), Shift+↑ ↓ mở rộng chọn từ anchor, `i` bật / tắt peek, Enter mở, Alt+↑ ↓ đổi thứ tự project (`vm/project_order.rs`, lưu `prefs.project_order` theo máy + đường dẫn, max 200) |
| `features/rail/menu.rs` | thêm Ghi chú (sửa inline chung ô đổi tên, cờ `noting`), Snooze 15 / 60 / bỏ (chỉ local cần bạn) |
| `features/workspace/layout_ops.rs` | `ClosedTab`, `place_back`, `to_saved`, `restored` (dùng lại Tab cùng loại, giữ shell đang chạy, bỏ session mất) |
| `features/workspace/ops.rs` | MRU, `close_tab` + stack 10, `reopen_closed`, focus mode theo tab (`focus_tab`), `save_layout` / `restore_layout`, `focus_project`, `new_shell_in` |
| `features/workspace/overview.rs` | lưới MRU, `step`, thả Ctrl (ModifiersChanged) thì chuyển; round 7: gõ để lọc (`set_overview_query`, bỏ dấu, Backspace, Esc xoá lọc rồi mới đóng), thẻ có tail 3 dòng terminal (`tail_lines`, cắt 48) |

## Round 8

- Overview lọc bằng `TextInput` (IME, dán, caret): `Overview.input` + subscribe `InputEvent::Changed`; panel dùng `capture_key_down` cho `nav_key` (Tab / ↑ ↓ / Enter / Esc; ← → chỉ chuyển thẻ khi ô lọc trống, có chữ thì đi caret).
- Peek mở bằng `i`: `rail/keys.rs::list_geom` đọc `UniformListScrollHandle` (top, cao viewport, cao hàng = contents / số hàng, offset cuộn), `row_mid_y` kẹp trong list; ↑ ↓ / Shift gọi `scroll_to_item(Nearest)`.
- P8 CLSH-001/002: `vm/clash.rs::clashes_for` (file `edit` của session này mà session khác còn chạy cũng `edit`, từ `tool.span`), `summarize` 3 file + "và N khác"; chip ở header pane (`features/workspace/clash.rs`, tone waiting + icon Shield), bấm mở popover (`kit::floating`), bấm ngoài đóng. QA `--clash=<sid>`. Chưa có bỏ qua file, toast clash mới, tạo worktree.

## App

`app/banners.rs` (banner vắng mặt + port 15 phút, hộp lưu / xoá layout), `app/root_modes.rs` (`run_r6`: mở lại, overview, focus, compact, rail mode, layout, project), `app/confirm.rs` (`ConfirmClose.more` cho đóng nhiều). `Overlay::SaveLayout`, `Overlay::DeleteLayout`, `PaletteKind::Projects`.

## Bất biến

- Board, peek, chọn nhiều, banner: không tự mở pane; pane chỉ mở khi bấm nút / chip / Enter.
- Round 7: Inbox + thông báo OS bỏ session local đang snooze (`inbox::model::hide_snoozed`, `notify_hub::inputs`); hết snooze thì hiện lại. Layout "mở khi khởi động" (`prefs.start_layout`, lệnh palette `StartLayout`, `Root::restore_start_layout` chờ dữ liệu đầu max 5s, chỉ khi workspace trống, không có `--open` / `--shell`).
- Đóng nhiều luôn qua 1 hộp xác nhận. Xoá layout qua xác nhận. Khôi phục layout không giết shell đang chạy.
- Snooze chỉ session local; số "cần bạn" trừ session snooze. Ghi chú máy ghép lưu local, không gửi.
- Phím: `ctrl-shift-t` mở lại pane, `ctrl-alt-t` terminal mới, `ctrl-tab` overview, `ctrl-shift-enter` focus, `ctrl-alt-p` project, `ctrl-shift-m` compact, `ctrl-shift-b` bề rộng rail, `` ` `` command panel (Quỹ đạo).
- QA: `--board`, `--compact`, `--rail=`, `--peek=`, `--multi=`, `--focus`, `--away`, `--overlay=projects|layout|overview`.

## WP-05.10: nhận frame (`apps/win/src/vm`)

- `sequencer.rs::FrameSequencer` (bản Rust của mac `FrameSequencer`): `check(full, rev, base_rev) -> Verdict::{Apply, Drop, Gap}`; full thì apply; delta `base_rev == last` apply; `rev <= last` drop; lệch hoặc frame đầu không full thì `Gap` 1 lần rồi drop mọi delta tới khi có full.
- `touched.rs`: `Touched::of(&Changes, full)` (id terminal / agent upserted + removed, `SliceMask`; full thì chỉ bit SNAPSHOT), `VmChanged::{Slices(SliceMask), Rows(Vec<String>)}`; `VmModel: EventEmitter<VmChanged>`.
- `core_source::sink(tx, resync)`: Frame -> sequencer -> `Feeder::convert` -> `try_send` Events / Host / `SourceMsg::Touched` (Touched gửi sau Events). Gap thì `resync` (thread riêng gọi `vm.send({"type":"resync"})`, `resync_of`). Changes rỗng thì không gửi gì.
- `VmModel::apply_batch` gộp mọi `Touched` trong lô, emit `VmChanged` sau khi áp state, rồi `cx.notify()` 1 lần.
- Bất biến: pump + flush policy (hidden 1000 ms, heavy 300 ms, urgent 16 ms) ở `host-core` / `core-vm::client`, app không tự gộp theo thời gian; sink không bao giờ chờ UI (channel unbounded, chỉ khoá `Feeder` trên thread pump).
- Lệch spec 5.3: chưa có `Entity<RowModel>`; list lọc theo id trong `VmChanged::Rows`. `VmModel` giữ `SessionSource` thay vì `VmHandle` trực tiếp.
- Test: `tests/vm_frames.rs` (burst 2001 frame, row id, Changes rỗng, hidden 1000 ms bằng `core_vm::client::Client` thật, gap resync 1 lần).
- WP-08.P4.6 (orbit): `features/orbit/compact{,_model}.rs` compact thật (3 nhóm Waiting / Running / Other từ `core_vm::derive::compact::compact_view`, snooze 15 phút, bấm dòng thoát compact + mở pane), `edit.rs` đổi tên inline (bấm tên / F2 / menu) + popover ghi chú (menu), `signals.rs` chip card focus (quiet, denied, limit, mode). Pin / snooze / OpenSession khoá `(machine, id)`: `marks::pin_key` (local = id trần để giữ prefs cũ), `VmModel::toggle_pin_of`, `OrbitEvent::{OpenSession, ViewDiff}(SessionRef)`. Test `tests/compact_p46.rs`.
