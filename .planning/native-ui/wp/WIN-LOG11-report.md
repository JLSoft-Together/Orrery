# WIN-LOG11 report (vòng 2)

Trạng thái: PARTIAL. CHƯA COMPILE, CHƯA CHẠY TEST (cấm build). Chưa nhìn ảnh.
Nhãn: TEST = có test viết sẵn (chưa chạy); ĐỌC = chỉ đọc code đối chiếu; CHƯA = chưa làm.

## Tiêu chí
| Mục | Nhãn | Ghi chú |
|---|---|---|
| Mở từ launch (hàng Git Log) | TEST | `the_launcher_log_row_opens_a_log_tab_for_its_project` emit `LaunchEvent::Quick`; hàng chỉ hiện khi project là repo (fixture không có repo nên không bấm qua phím) |
| Mở từ palette `cmd.log` | TEST | `the_palette_command_opens_a_log_tab` |
| ToolTab::Log lưu / khôi phục, tab lạ không hỏng layout | TEST | layout_ops `log_tabs_dedupe_save_and_restore`, layouts `log_tabs_round_trip...` |
| Bảng ảo 24px, trang 500, tự tải thêm | TEST | `reaching_the_end_loads_the_next_page` (phụ thuộc cuộn trong test window, có thể phải chỉnh) |
| Graph canvas lane 12, chấm 3,5, HEAD rỗng, 8 màu | TEST hình học (model/tests.rs); vẽ canvas ĐỌC | |
| Cột author / ngày ẩn khi hẹp | TEST phần tính (columns_for); đo bề rộng thật ĐỌC | |
| Phím j k ↑↓ PgUp PgDn Home End | TEST | `keys_move_the_selection...` |
| Enter mở diff full, Esc rời | TEST | `enter_opens_the_full_diff_and_escape_leaves_it` |
| `[` `]` đổi file | TEST | `file_keys_step...` |
| Alt+↑↓ đổi commit, F7 hunk | TEST phần model (key_of, move_target, step_hunk); view ĐỌC | |
| Ctrl+C copy hash | ĐỌC | clipboard chưa test |
| Lọc text, Clear | TEST | `a_filter_goes_flat...` |
| Regex lỗi: lỗi trang giữ refs | TEST | `a_bad_regex_keeps_the_refs...` |
| Lọc branch, user, path | ĐỌC | menu + input |
| Ngày preset 24h / 7d / 30d | ĐỌC | |
| Ngày custom from/to YYYY-MM-DD, sai thì báo tại ô và không query | TEST | `custom_dates_report...` + `valid_day` tests |
| Reply cũ bị bỏ | TEST | vm `a_stale_page_reply_is_dropped...` và view `a_reply_for_an_older_filter...` |
| Debounce 250ms là 1 Task đè | TEST gián tiếp | 2 lần lọc liên tiếp, `kit::Timer` |
| Refresh theo watcher, pane ẩn thì hoãn | TEST | `a_hidden_pane_runs_no_git...`, `a_shown_pane_refreshes...` |
| Chia dọc 0,2 đến 0,8, side 200 đến 720, nhớ qua prefs | TEST clamp + prefs; kéo chuột ĐỌC | `the_split_and_side_width_are_clamped_and_remembered`; prefs `log_side`, `log_split` (struct-level `#[serde(default)]`, có sanitize) |
| Menu chuột phải (copy hash / message / show diff) | ĐỌC | |
| Chip branch/user bấm lần 2 đóng menu | TEST toggle + Esc; mouse-down ĐỌC | root mouse-down chỉ đóng menu chuột phải (theo ChangesView) |
| start tool "log" (main_win.rs) | ĐỌC | |
| Xoá `launch.q.logLocked` | Xong | rg không còn chỗ dùng |
| Cây file + diff commit | TEST unit (detail, filediff) + ĐỌC render | |
| Tự soi hình | CHƯA | chưa chụp |

## Đối chiếu API (tiền lệ tại HEAD)
- canvas(prepaint, paint): ui/kit/chart.rs:112, chart_small.rs:26. Đo bề rộng dùng `cx.refresh_windows()` (ui/i18n.rs:78, features/settings/frame.rs:36) thay `window.refresh()`.
- paint_path, PathBuilder, paint_quad + corner_radii: ui/kit/chart.rs:30-62.
- `.h(relative(..))`: features/disk/map.rs:38. on_drag + on_drag_move + DragMoveEvent + EmptyView: ui/kit/split.rs:37-52. cursor_row_resize: ui/kit/splitter.rs:129.
- `kit::Timer::set`: app/toasts.rs:123. `TextInput::search`: features/rail/view.rs:103. `set_invalid`, `named`: định nghĩa ui/kit/input.rs:62-67, chưa có chỗ gọi khác.
- `.overflow_y_scroll()`: features/agent/picker.rs. uniform_list + track_scroll: features/files/render.rs. `scroll_to_item(Nearest)`: ui/kit/code_view.rs.
- `hsla_of(th.tokens.x)`: ui/kit/banner.rs:41; model_1..8: ui-base theme/generated.rs:178.
- Chuột phải MouseDownEvent.position: features/changes/render_inline.rs:69. write_to_clipboard: render_inline.rs:143.
- `#[serde(other)]` trên enum tag nội: serde chỉ cho phép đúng ở enum internally/adjacently tagged; ui-api/src/error.rs:17 là bản tương tự.
- jiff `Zoned::offset().seconds()`: không có tiền lệ trong repo, đã xác nhận trong jiff-0.2.43 (zoned.rs:2046, tz/offset.rs:332).
- Test: `cx.draw` và `window.refresh` tests/board_p45.rs:53,260; `advance_clock` board_p45.rs:235; `add_window_view` tests/diff_inline.rs:25; `update_in` tests/launch_lch7.rs.

## Điểm còn nghi
- tests/git_log.rs: `cx.draw` cố định 1100x760; test tải thêm trang phụ thuộc cuộn; hidden-pane test dùng entity không gắn cửa sổ; `window.focus` trong `update_in` để simulate_keystrokes.

## Đã đổi
Vòng 1: host-core git_log; vm/git_log*, services, layouts; features/gitlog; ToolTab::Log; launch quick; cmd.log; i18n p4.
Vòng 2: vm/prefs.rs; gitlog (diff_full, set_day, split dọc, divider); i18n p4 + xoá logLocked; window/main_win.rs; tests/git_log.rs.

## Ngoài phạm vi
- Nút "Open Log" khi Changes rỗng (features/changes).
- `.code_index/win-git.md`, `wp-status.json`.

Lệnh test sau: `cargo test -p host-core git_log`; trong apps/win `cargo test --lib` rồi `cargo test --test git_log`.
Commit đề xuất: `feat(win): read-only Git Log pane with graph, filters, custom dates, persisted split, full diff (WIN-LOG11)`
