# core-vm derive: model dẫn xuất Monitor (WP-02.8, 02.10)

Đường vào: `apps/core/crates/core-vm/src/derive/mod.rs`. Hàm thuần, thời gian và múi giờ tiêm vào (`now_ms`, `Zone`). Bản TS gốc: `GOLDEN_TARGETS` trong `apps/web/src/golden/targets.ts`. Index chính của crate: `core-vm.md`.

## File chính

| File | Nội dung |
|---|---|
| `apps/core/crates/core-vm/src/collate.rs` | thay `localeCompare`: `DEFAULT` (variant), `NAME` (`sensitivity: 'base'`, numeric). Xấp xỉ ICU root, bảng Latin sinh từ node; `apps/core/crates/core-vm/tests/collate.rs` so 2 850 cặp. Không dùng `icu_collator` (layer-rules chỉ cho serde) |
| `apps/core/crates/core-vm/src/js.rs` | `js_space`, `js_trim`, `collapse_space`, `cut_utf16`: khoảng trắng và cắt chuỗi theo JS (`\s`, `trim`, `slice` theo UTF-16) |
| `apps/core/crates/core-vm/src/derive/local.rs` | trait `Zone` (closure hoặc `FixedZone`), `day_key`, `start_of_day`, `shift_day` |
| `apps/core/crates/core-vm/src/derive/groups.rs` | `SessionSort`, `sort_sessions`, `group_sessions`, `monitor_groups`, `ended_today`, `frozen_sort`, `running_commands`, `longest_command`; trait `SessionLike` (impl `TerminalSession`, `Arc<T>`; có `status_since`, `waiting_for`, `cwd` cho inbox) |
| `apps/core/crates/core-vm/src/derive/header.rs` | `worst_limit`, `limit_risk`, `limits_stale`, `HeaderSlice::derive(&MonitorState, now_ms, zone)` (gọi ở `host-core/src/monitor/derived.rs`) |
| `apps/core/crates/core-vm/src/derive/attention.rs` | `cache_state`, `format_usd`. `pricing.rs`: `price_of`, `estimate_cost`, `bucket_cost` |
| `apps/core/crates/core-vm/src/derive/usage.rs`, `apps/core/crates/core-vm/src/derive/usage_view.rs` | `UsageQuery` -> `UsageView::compute(buckets, roots, q)` |
| `apps/core/crates/core-vm/src/derive/recap.rs`, `apps/core/crates/core-vm/src/derive/timeline.rs` | `build_recap(&RecapInput)`, `recap_csv`; `lanes_for`, `tool_stats`, `ticks`, `format_ms` |
| `apps/core/crates/core-vm/src/derive/inbox.rs` | port `click-menu/lib/inbox.ts`: `inbox_items(&InboxInput<S: SessionLike>)`, `inbox_groups`, `next_inbox_item`, `inbox_tone`, `prune_dismissed`, `waiting_reason`. `InboxInput` nhận `pane_of` / `snoozed` là `&dyn Fn` |
| `apps/core/crates/core-vm/src/derive/inbox/model.rs` | `InboxReason` (+ `severity`), `InboxGroup`, `INBOX_GROUPS`, `inbox_group_of`, `InboxItem`, `InboxMenu`, `InboxClash`, `InboxPane`, `InboxNote` |
| `apps/core/crates/core-vm/src/derive/inbox/remote.rs` | port `packages/shared/src/inbox.ts`: `parse_remote_inbox`, `sort_inbox` (trait `InboxSortable`) |
| `apps/core/crates/core-vm/src/derive/inbox_answer.rs` | `inbox_answer_plan(item, entry, pane_running)`, `option_label`, `clean_answer_text`, `menu_sig` (FNV-1a trên UTF-16), `toast_options`, `menu_layout_key`. Menu vào là `AnswerMenu` (bản gọn của `term-core` `TermMenu`, host đổi sang) |
| `apps/core/crates/core-vm/src/derive/status.rs` | port `packages/shared/src/status.ts` (`wait_reason`, `map_registry_status`, `map_task_notification_status`, `main_agent_status`, `normalize_*`, `is_agent_finished`) + `core/lib/status.ts` (`status_meta` -> glyph, `label_key`, `StatusTone`; `is_quiet`) |
| `apps/core/crates/core-vm/src/derive/status/workflow.rs` | port `shared/agentStatus.ts` + `monitor/lib/agentStatus.ts`: `WorkflowStatus`, `clean_status_text`, `parse_agent_status`, `clean_agent_status`, `parse_status_event`, `is_status_stale`, `progress_pct` |

## Bất biến

- Sort nào web dùng `localeCompare` thì dùng `collate::DEFAULT` / `NAME`; `[].sort()` mặc định so UTF-16 code unit (`encode_utf16`).
- Thứ tự `Map` của JS giữ bằng `Vec` thứ tự chèn (inbox bucket, `live`); sort luôn `sort_by` ổn định, `Infinity - Infinity` coi là bằng.
- `iso(ms)` của inbox: `0` / NaN -> không có `since` (giống `ms ? ... : undefined`).
- `toolSummary.ts`, `sensitive.ts` không port vào core-vm: bản Rust đã có ở `core-transcript/src/toolsum.rs`, `core-sources/src/sensitive/settings.rs`, `core-desk/src/preview/deny.rs` (phía host sinh dữ liệu). `secretMask.ts` port ở `core-vm::text` (WP-02.15, xem `core-vm-rail.md`).

## Golden

`apps/core/crates/core-vm/tests/golden_fns/{inbox,inbox_answer,status}.rs`. Hàm callback trong input (`paneOf`, `snoozed`, `projectOf`) ghi thành `{ "$fn", "calls": [{ input, output }] }` (`apps/web/src/golden/golden.ts::recordFns`); Rust đọc qua `support.rs::FnTable`. Hàm shared không có test web thì bọc trong `apps/web/src/golden/shared.ts` + `shared.test.ts` (module golden `status`). Test thêm: `apps/core/crates/core-vm/tests/inbox.rs` (session thật `Arc<TerminalSession>`, khoảng trắng JS, `menu_sig`).

## Liên kết

Spec `.planning/native-ui/SPEC-02-ui-api-core-vm.md` mục B1. Report `.planning/native-ui/wp/WP-02.8-report.md`, `WP-02.10-report.md`. Index kế: `core-vm.md`.
