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
| `features/orbit/board.rs` | 4 cột `uniform_list`, cột rỗng thu strip `BOARD_STRIP`, thẻ đầy đủ / gọn |
| `features/orbit/commands.rs` | thanh + bảng lệnh đang chạy, phím `` ` `` (không khi đang gõ ô tìm) |
| `features/orbit/view.rs` | `board_mode`, `board_compact`, `commands_open`, `compact`, `OrbitEvent::ExitCompact` |
| `features/rail/{view,render}.rs` | 3 bề rộng (`mode_width`, `flatten_mode`), nút `rail-mode` |
| `features/rail/select.rs` | chọn nhiều (Ctrl / Cmd, Shift dải `range_ids`), `bulk` (ghim / bỏ ghim / `RailEvent::CloseMany` / bỏ chọn), `DraggedPin` kéo đổi thứ tự ghim |
| `features/rail/peek.rs` | peek 400 ms + grace 120 ms, `peek_facts`, `kit::floating` |
| `features/rail/menu.rs` | thêm Ghi chú (sửa inline chung ô đổi tên, cờ `noting`), Snooze 15 / 60 / bỏ (chỉ local cần bạn) |
| `features/workspace/layout_ops.rs` | `ClosedTab`, `place_back`, `to_saved`, `restored` (dùng lại Tab cùng loại, giữ shell đang chạy, bỏ session mất) |
| `features/workspace/ops.rs` | MRU, `close_tab` + stack 10, `reopen_closed`, focus mode theo tab (`focus_tab`), `save_layout` / `restore_layout`, `focus_project`, `new_shell_in` |
| `features/workspace/overview.rs` | lưới MRU, `step`, thả Ctrl (ModifiersChanged) thì chuyển |

## App

`app/banners.rs` (banner vắng mặt + port 15 phút, hộp lưu / xoá layout), `app/root_modes.rs` (`run_r6`: mở lại, overview, focus, compact, rail mode, layout, project), `app/confirm.rs` (`ConfirmClose.more` cho đóng nhiều). `Overlay::SaveLayout`, `Overlay::DeleteLayout`, `PaletteKind::Projects`.

## Bất biến

- Board, peek, chọn nhiều, banner: không tự mở pane; pane chỉ mở khi bấm nút / chip / Enter.
- Đóng nhiều luôn qua 1 hộp xác nhận. Xoá layout qua xác nhận. Khôi phục layout không giết shell đang chạy.
- Snooze chỉ session local; số "cần bạn" trừ session snooze. Ghi chú máy ghép lưu local, không gửi.
- Phím: `ctrl-shift-t` mở lại pane, `ctrl-alt-t` terminal mới, `ctrl-tab` overview, `ctrl-shift-enter` focus, `ctrl-alt-p` project, `ctrl-shift-m` compact, `ctrl-shift-b` bề rộng rail, `` ` `` command panel (Quỹ đạo).
- QA: `--board`, `--compact`, `--rail=`, `--peek=`, `--multi=`, `--focus`, `--away`, `--overlay=projects|layout|overview`.
