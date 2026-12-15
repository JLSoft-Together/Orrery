# core-vm rail + text: Rail model, rail live / peek / mode, secret_mask, fold (WP-02.9, WP-02.15)

Đường vào: `apps/core/crates/core-vm/src/derive/rail/mod.rs`, `apps/core/crates/core-vm/src/text/mod.rs`. Hàm thuần, không đồng hồ thật. Bản TS gốc: target `rail*`, `secret_mask`, `fold` trong `apps/web/src/golden/targets.ts`. Index chính: `core-vm.md`; workspace model: `core-vm-workspace.md`.

## File chính

| File | Nội dung |
|---|---|
| `apps/core/crates/core-vm/src/derive/rail/model.rs` | port type `railModel.ts`: `RailState`, `RailSession`, `RailPeer`, `RailRow`, `RailGroup`, `RailGroupProject`, `RailItem` (tag `kind`), `RailCheckout`, `RailCluster`, `RepoFacts`, `StateWord`, `Lines`. Struct lỏng (`#[serde(default)]`) để đọc JSON thiếu field |
| `apps/core/crates/core-vm/src/derive/rail/build.rs` | `build_rail(&RailInput)`: cluster theo repo / thư mục, checkout, group tab, ordinal, twin, remembered, `apply_order`. `RailInput` nhận callback `session_of`, `facts_of(dir, history)`, `label_of`, `tab_title_of`, `agent_label`, `run_of`, `peer_of` |
| `apps/core/crates/core-vm/src/derive/rail/mod.rs` | `pane_state`, `group_state`, `state_word`, `run_state`, `rail_items`, `row_lines`, `shows_checkouts`, `is_solo`, `tree_ids`, `tab_stop_of`, `latest_peer`, `peer_slot`, `is_peer_news`, `head_id` / `checkout_id` / `row_id`, `rail_badge` |
| `apps/core/crates/core-vm/src/derive/rail/order.rs` | `railOrder.ts` (`apply_order` qua trait `Ordered`, `pin_at`, `MAX_RAIL_ORDER`), `repo.ts` (`main_checkout`, `repo_facts`), `projectRow.ts::projectTone` (`project_tone`) |
| `apps/core/crates/core-vm/src/derive/rail/diff.rs` | `diff_items(prev, next) -> RailDelta { upserted, removed, order }` theo `RailItem::key` (gửi rail qua FFI dạng diff) |
| `apps/core/crates/core-vm/src/derive/rail_live/mod.rs` | `railLive.ts`: `LiveRow`, `LiveExtras`, `attn_kind_of`, `status_group_of`, `compare_needs` / `sort_needs` / `needs_of` / `recent_first` (trait `NeedsRow`, `collate::DEFAULT`), snooze (`snooze_choices`, `clamp_snooze`, `snooze_until`, `is_snoozed_at`, `prune_snoozed`), `build_live_rows` |
| `apps/core/crates/core-vm/src/derive/rail_live/sections.rs` | `detail_of`, `compact_elapsed`, `time_label`, `layout_of` (project / status / job), `needs_layout`, `freeze_layout`, `collapsed_projects`, `is_signal_edge`, `filter_rows` (gập dấu qua `text::fold`) |
| `apps/core/crates/core-vm/src/derive/rail_peek.rs` | `railPeek.ts` + `rowText.ts::rowStatusOf`: `PeekCtl` (máy trạng thái thay `createPeekCtl`: `enter` / `leave` / `over_card` / `toggle` / `close` / `press` / `dispose`, đồng hồ tiêm qua `now_ms`, `tick(now_ms)` + `next_due()`, trả `PeekEvent`), `place_peek`, `short_cwd`, `mask_question`, `open_span_start`, `peek_content` |
| `apps/core/crates/core-vm/src/derive/rail_mode.rs` | `railMode.ts`: `rail_mode_for`, `next_rail_mode` (hysteresis 24 px), `rail_width`, `clamp_rail_width`, `parse_rail_width` (theo `Number()`), `stored_rail_width` (thay `localStorage`) |
| `apps/core/crates/core-vm/src/text/secret_mask.rs` | port `packages/shared/src/secretMask.ts`: `mask_secrets`, `mask_log` (= `createLogMasker(home, platform)(text)`), `find_tokens` |
| `apps/core/crates/core-vm/src/text/mask_text.rs` | port `apps/web/src/core/lib/mask.ts`: `mask_user_path`, `mask_email`, `mask_token`, `mask_text`, `MASK` |
| `apps/core/crates/core-vm/src/text/fold.rs` | `fold` = `toLowerCase` -> NFD -> bỏ `\p{M}` -> `đ` thành `d` (`paletteSearch.ts::fold`, `railLive.ts::foldText`); `strip_marks`. Bảng `fold_table.rs` (327 dải Mark + 2 019 ký tự tách được) sinh từ node 17 ICU 78; Hangul tách bằng công thức |

## Bất biến

- `fold` không dùng crate `unicode-normalization` (không có trong `Cargo.lock`, layer-rules của core-vm chỉ cho serde). Sinh lại `fold_table.rs` khi đổi Unicode: duyệt mọi code point, `MARKS` = dải `/\p{M}/u`, `BASE` = `s.normalize('NFD').replace(/\p{M}/gu, '') !== s` (bỏ Hangul `AC00..D7A3`, bỏ Mark).
- `secret_mask` trùng logic với `apps/core/crates/core-transcript/src/mask.rs` (`mask_secrets`, `mask_log`): spec đặt ở `ui-base` (D8) để `term-core` / `host-core` dùng chung; tạm ở `core-vm::text` vì phạm vi WP. Khi chuyển sang `ui-base`: dời nguyên thư mục `text/`, core-transcript gọi lại bản đó.
- `build_rail` giữ thứ tự `Map` JS bằng `Vec` thứ tự chèn; so sánh nhóm theo index tab (thay `tab === activeTab`). `facts_of(dir, true)` chỉ cho thư mục nhớ (`history`).
- `peer_slot` / `is_peer_news` theo truthiness JS; `RailRow.task` `None` khác `Some("")` (JS `null` khác `''`).

## Golden

`apps/core/crates/core-vm/tests/golden_fns/rail.rs` (rail, rail_order, rail_repo), `rail_live.rs` (rail_live, rail_peek, rail_mode), `text.rs` (secret_mask, fold). Helper web `apps/web/src/golden/text.ts` + `text.test.ts` (10 case mask, 20 case fold tiếng Việt). `groupState` không spy (tên test có ` > `, export cắt sai): test Rust `apps/core/crates/core-vm/tests/rail.rs`. `createPeekCtl` không golden được (closure + timer): port test vào `tests/rail.rs`. Callback nhận pane: harness tra `FnTable` bằng JSON pane gốc trong input.

## Liên kết

Spec `.planning/native-ui/SPEC-02-ui-api-core-vm.md` B1, B2. Report `.planning/native-ui/wp/WP-02.9-report.md`, `WP-02.15-report.md`.

Cây sidebar + status bar native: `core-vm-rail-tree.md`.
