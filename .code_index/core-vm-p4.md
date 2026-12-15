# core-vm: model P4.0 + P4 Monitor (WP-02.18, 02.19)

View-model thuần cho notify, toast, share mode, resources, away, summary phone, port từ `apps/web/src/features/{notify,resources,history,remote}` + `core/lib/{breaks,shareMode}.ts` + `core/stores/toasts.ts`. Không IO, không đồng hồ thật (`now` tiêm vào). Golden: target trong `apps/web/src/golden/targets.ts`, runner `apps/core/crates/core-vm/tests/golden_fns/p40.rs`. Unit: `tests/p40_model.rs`.
Report: `.planning/native-ui/wp/WP-02.18-report.md`.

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
