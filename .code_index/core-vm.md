# core-vm: view-model monitor thuần (WP-02.6, 02.7, 02.8, 02.10, 02.13)

Đường vào: `apps/core/crates/core-vm/src/lib.rs`. Crate thuần: không IO, không đồng hồ thật. `now_ms` (monotonic) và `wall_ms` (epoch) tiêm từ ngoài. Deps: `core-store`, `serde`, `serde_json`. Golden JSON là spec cố định, không còn bản TS gốc.

## Sơ đồ module

```
lib.rs
 ├ client.rs ── client/{seq, urgent, flush}   Client, SeqGate, is_urgent, FlushPolicy
 ├ collate.rs ── collate/latin.rs              Collator (DEFAULT, NAME), locale_compare
 ├ state.rs                                   MonitorState::apply(events, now_ms), Focus
 ├ entities.rs ── entities/{map, kinds, activity, tool_spans, peers, peers_recent, extras, favorites, time}
 ├ frame.rs                                   Rev, SliceMask, Changes, Frame, FrameSink, VmSnapshot, DerivedView
 ├ graph.rs                                   port commitGraph
 ├ diff.rs ── diff/{model, parse, blocks, word, fold, split, opts}
 ├ js.rs                                      js_space, js_trim, cut_utf16
 ├ derive/ {local, groups, header, attention, pricing, usage, usage_view, recap, timeline, inbox, inbox_answer, status, rail, rail_live, rail_peek, rail_mode}
 ├ text/ {secret_mask, mask_text, fold}       xem core-vm-rail.md
 └ workspace/ {layout, model, presets, snap, undo, stage, persist}   xem core-vm-workspace.md
```

## Entities (WP-02.7)

- `entities/map.rs::EntityMap<T: Entity>`: `BTreeMap` theo id. `apply_ops(&[EntityOp]) -> KeyDelta`: `Upsert` (qua `sanitize`), `Remove`, `Patch`. Op cùng id gộp trước, ghi một lần.
- Entity không đổi giữ nguyên `Arc` (`Arc::ptr_eq`), không vào `KeyDelta`.
- Đã port: terminals, agents, activity, toolSpans, peers, extras, favorites; `kinds.rs::terminal_order`, `peers.rs::peer_link_id`, `time.rs::parse_ms`.

## State

- `state.rs::MonitorState::apply(events, now_ms) -> Changes`: gom op theo loại, `flush_entities`, clear `focus.agent` khi agent bị xoá, `activity.push`.
- `hydrate(snapshot, &mut Changes)`: snapshot thay toàn bộ store, bật SNAPSHOT + slice liên quan.
- `usage: UsageStore` (buckets thứ tự chèn, roots, scan), `history: HistoryStore` (sessions, timeline, heatmap, toolStats); snapshot reset usage, invalidate history. promptSearch (slice PROMPT_SEARCH). Chưa giữ: ui feed. snoozes / resources / sensitive lưu thô.

## Derive (WP-02.8, 02.10)

Chi tiết: `core-vm-derive.md` (collate, groups, header, attention, pricing, usage, recap, timeline, inbox, inbox_answer, status). Pump host-core gọi `HeaderSlice::derive`, `build_rail`, `inbox_items`, `UsageView::compute` (`host-core-vm.md`).

## Client, seq, flush (WP-02.7)

- `client.rs::Client::receive(m, now_ms, wall_ms) -> Received { Applied | Queued { due, urgent } | Dropped | Resync }`. Snapshot / direct apply ngay; event thường vào `queue`, `FlushPolicy::next` trả `due`.
- `flush(wall_ms)` áp cả queue thành một batch. `set_visible`: hiện thì flush ngay, ẩn thì chờ `HIDDEN_FLUSH_MS`.
- `client/seq.rs::SeqGate`: seq liền sau thì apply; nhảy seq chưa chờ thì `Resync`; còn lại `Drop`. `lost()` trả true một lần.
- `client/urgent.rs::is_urgent`: terminal waiting / error / đang focus; agent waiting / error / completed / đang chọn / thuộc terminal focus.
- `client/flush.rs::FlushPolicy`: hằng số port `connection.ts:25-35`.

## Frame (WP-02.7)

- `Changes { terminals, agents, links, tool_spans, activity_appended, slices }`: `tool_spans` = id terminal có bucket span đổi (`tool.span`, `toolSpans.data` = terminal của data hoặc mọi bucket + terminal của từng span) / bị xoá (`terminal.removed`); `ToolSpans::terminals()`.
- `frame.rs::Frame { rev, base_rev, full, changes, terminal_order, order_changed, header, urgent }`; `Frame::merge` gộp hai frame liền nhau (`full` khi `rev != base_rev`).
- `SliceMask` bit: SNAPSHOT, TERMINALS, AGENTS, LINKS, ACTIVITY, TOOL_SPANS, EXTRAS, FAVORITES, LOADING, FOCUS, USAGE, HISTORY, SEARCH, SETTINGS, REPLIES, STALE.
- `VmSnapshot { rev, stale, state: Arc<MonitorState> }`; `FrameSink::on_frame`. `HeaderSlice` re-export từ `derive::header`.

## Pump (host-core, WP-02.7)

`apps/core/crates/host-core/src/monitor/pump.rs::Pump` (thread `orrery-vm-pump`; `monitor/source.rs::PumpSource`; test `monitor/pump_tests.rs`).

- `Pump::start(TrustedTap, Arc<dyn FrameSink>)`; kênh `sync_channel` 4096. Kênh đầy: frame STALE, `client.lost()`, `resync()`.
- `snapshot()` clone `Arc` dưới `RwLock`; `set_focus`, `set_visible`, `observe(view) -> ObserveGuard`.

## Commit graph, diff (WP-02.6 Lượt 2, WP-02.13)

- `graph.rs`: `extend_graph`, `clamp_lane`, `flat_rows`, `graph_width`; `MAX_LANES` 30.
- `diff/parse.rs::parse_unified_diff`, `hunk_patch`, `first_changed_line`; `blocks.rs`, `word.rs::word_diff` (cột UTF-16), `fold.rs`, `split.rs`, `opts.rs::read_diff_opts` / `write_diff_opts`.
- Bench `tests/diff_unit.rs` (ignored): parse 5 MB, release 4,6 ms, limit 50 ms.

## Bất biến

- Mọi thời gian và múi giờ đi qua tham số (`now_ms`, `Zone`); core-vm không đọc đồng hồ.
- Sai seq bị `Drop`; snapshot luôn apply ngay. Op no-op không `make_mut`, giữ `Arc`.
- Status lạ: TS map `unknown`; Rust typed từ chối cả message.
- Kênh đầy = mất event: Pump phải stale + resync, không bỏ im lặng.
- Sort nào web dùng `localeCompare` thì dùng `collate::DEFAULT` / `NAME`; `[].sort()` mặc định so UTF-16 code unit.

## Feedback theo thời gian (WP-04.16, O6)

`feedback.rs`: `phase`, `shown`, `Pending`; chi tiết `core-vm-feedback.md`.

## Liên kết

Golden harness, test khác: `core-vm-golden.md`. Spec `.planning/native-ui/SPEC-02-ui-api-core-vm.md`. Report `wp/WP-02.6-report.md`, `WP-02.7`, `WP-02.8`, `WP-02.10`, `WP-02.13`. Index kế: `host-core-native.md`, `term-core.md`. Index derive: `core-vm-derive.md`, rail + text: `core-vm-rail.md`, workspace: `core-vm-workspace.md`, QR / markdown / chart: `core-vm-geom.md`. Pump dẫn xuất + TermHub marks / menu: `host-core-vm.md`.
