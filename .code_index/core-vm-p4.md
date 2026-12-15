# core-vm: model P4.0 + P4 Monitor (WP-02.18, 02.19, 08.P4.2 rail)

View-model thuần cho notify, toast, share mode, resources, away, summary phone, port từ `apps/web/src/features/{notify,resources,history,remote}` + `core/lib/{breaks,shareMode}.ts` + `core/stores/toasts.ts`. Không IO, không đồng hồ thật (`now` tiêm vào). Golden: target trong `apps/web/src/golden/targets.ts`, runner `apps/core/crates/core-vm/tests/golden_fns/p40.rs`. Unit: `tests/p40_model.rs`.
Report: `.planning/native-ui/wp/WP-02.18-report.md`, `WP-02.19-report.md`, `WP-08.P4.2-report.md`.

## notify (`apps/core/crates/core-vm/src/notify/`)
- `grouping.rs` (`join_group`, cửa sổ 8s, tối đa 4 tên), `badge.rs` (`needs_answer` = menu / permission / question, `should_flash`), `level.rs` (`NotifyLevel`, `level_for` chọn root dài nhất, `parse_levels` bỏ `all`, max 500), `breaks.rs` (`break_anchor(day_started_at, now_ms, offset_min)` thay `setHours(0)` local bằng offset tiêm vào, `break_slot`, `next_break_at`, 45 phút).
- Quyết định gửi notification theo 9 kind + quiet hours + toast on/off vẫn nằm ở `core-toast` (Rust có sẵn); `core-vm` chỉ giữ phần lọc theo project + gom nhóm + badge.

## derive
- `counts.rs`: bản tray (`tray_payload`, `tray_counts`, `clean_question`, `clip` theo code point, `tray_mask_secrets` = `mask_text` + 6 regex secret qua `Re`). Tách khỏi `text::mask_secrets` (đó là mask log).
- `away.rs`: `summarize_activity` thuần + `AwayTracker` (`leave` / `note_status` / `back`; host cấp `still_away`, `now`, danh sách terminal có cờ `live`).
- `resources.rs`: `port_rows`, `format_bytes` / `format_cpu` (chỉ locale en / vi, nhóm nghìn tay), `span_parts`, `is_busy_daemon`, `ResourcesView` (report, conflict đã dismiss, tab, focus port). Kiểu report dùng `core_store::resources`.
- `remote_summary.rs`: `build_summary(SummaryInput, rev) -> RemoteSnapshot` (struct typed, thứ tự field = thứ tự key JS nên `summary_hash` trùng chuỗi `JSON.stringify`), `question_of` (mask + max 300 UTF-16), `groups_of_tab`. `menu` là `serde_json::Value` (key sắp xếp, không giữ thứ tự chèn của JS, chỉ ảnh hưởng hash khi có menu).

## toasts + share mode
- `toasts.rs::ToastQueue`: max 3 hiện, `push` / `dismiss` / `remove` (im lặng) / `hold` / `fire` / `dismiss_top`; trả `TimerOp::{Arm, Clear}` cho host đặt timer, timeout 0 không arm, mặc định 6000 ms. Action là descriptor (`id`, `label`), callback do UI giữ.
- `share_mode.rs::ShareMode`: `set` / `toggle` trả `StoreWrite` (key `ccm.shareMode`, `"1"` hoặc xoá); `shown` dùng `mask_text`, `shown_name` trả `•••`.

## Bất biến
- Số trong JSON ra qua `remote::ser_num` (số nguyên không có `.0`).
- Contract summary phone: host-core đọc `rev` (u64), `tabs[].panes[].{key, sessionId, menu(object), question}`; test `summary_contract_for_ten_workspace_states` giữ 10 trạng thái.
- Không port `useNotifications` (434 dòng, trộn watcher + OS), `useRemotePush` / `useRemoteSummary` (watcher Vue): thuộc host service WP-01.15a / 01.15b.

## P4 Monitor còn lại (WP-02.19)
- `derive/board.rs` (boardV95: `file_action`, `lane_sessions`, `done_row` / `sort_done` / `split_done`, `clip_status`, `column_template`; `clock_label` nhận `offset_min`), `derive/orbit.rs` (paneV93: orbit subagent, `meter_state`, `turn_summary`), `derive/compact.rs` (viết mới, không có TS lib: `compact_view` chia waiting / working / others, snooze xếp cuối, job bị chặn, `wait_display` trả key i18n thay cho component, `duration_label`).
- `derive/quota.rs` (quotaBar + accountQuota; không port `resetLabel` vì phụ thuộc `Intl` theo locale + timezone), `derive/quota_eta.rs` (forecast, `ForecastMemo`, quotaEta), `derive/phone_chip.rs`, `derive/cli_version.rs` (`compare_versions` kiểu `parseInt`, khác `update::compare_semver`), `derive/provider.rs` (model / effort label, badge, `context_pct_of`, `quiet_for`).
- `derive/menus.rs`: `card_menu`, `node_menu`, `canvas_menu` trả cây `MenuEntry` trung tính, icon là tên lucide (`"Pencil"`); runner golden đổi icon thành `{ "$fn": "" }` vì spy chỉ ghi tên hàm rỗng.
- `menu_queue.rs` (menuToast + store menuQueue): `MenuQueue::answer_toast` chỉ gọi picker khi `menu_sig` khớp (không có đường gõ phím khác), picker là closure host đăng ký. `menu_sig` / `toast_options` dùng lại `derive::inbox_answer`.
- `nav.rs` (Recent / Edits / Bookmarks / Trail, max 50 / 50 / 300 / 100), `sys_sample.rs` (parse, level, slot, `SysPoll` cổng poll 3 s: chỉ chạy khi có watcher + cửa sổ hiện, trả `PollOp`).
- Golden: 17 target (`board_lib`, `pane_v93`, `quota_bar`, `quota_eta`, `quota_forecast`, `account_quota`, `phone_chip`, `cli_version`, `menu_toast`, `menu_queue_lib`, `nav_lib`, `sys_format`, `sys_slots`, `card_menu`, `map_menu`, `model_lib`, `provider_lib`); runner `tests/golden_fns/p4_monitor.rs`; unit `tests/p4_monitor_model.rs`. `quota_bar`, `quota_forecast`, `account_quota` là `tz_free: false` (test dựng ngày bằng giờ local).

## Rail chung (WP-08.P4.2)
- `derive/rail_ui/` (apps/core/crates/core-vm/src/derive/rail_ui/): `collapse.rs` (railCollapse, `is_rail_toggle_key`), `tools.rs` (railTools: `foot_mode_for`, `split_tools`, `tool_detail`), `text.rs` (rowText), `select.rs` (railSelect + `selection_menu` với `TPlural` truyền cả số nhiều), `drag.rs` (`drop_target` -> `RailDropAim`), `view.rs` (railView: `build_sections`, `filter_cluster`), `reorder.rs` (clusterReorder), `project.rs` (monogram / `run_counts` / `last_active` / `ago_of`; `project_tone` đã ở `rail/order.rs`), `snooze.rs` (`RailSnooze` trong bộ nhớ + `load_saved` / `saved_json` cho `ccm.railSnooze`, `SinceNow::{Unknown, Gone, At}` thay `undefined` / `null`).
- `derive/rail_menu.rs` (railMenu: `project_menu`, `row_menu`, `group_menu`, `empty_menu`, `compact_entry`) + `derive/pane_menu.rs::canonical_menu` (phần canonical của paneMenu, WP-02.20 dùng lại). Cây `MenuEntry` ở `derive/menus.rs`.
- `PeekCtl` / `rail_live` / `rail_mode` / `rail::build_rail` đã có từ WP-02.9, không làm lại.
- Golden: 9 target mới (`rail_collapse`, `rail_tools`, `row_text`, `rail_select`, `rail_drag`, `rail_view`, `cluster_reorder`, `project_row`, `rail_menu`), runner `tests/golden_fns/p4_rail_ui.rs`; kết quả `filter_cluster` / `build_sections` trong runner được ghép lại từ JSON gốc theo key để input thiếu field không sinh field thừa. Unit `tests/p42_rail_ui.rs` (snooze, phím toggle).
