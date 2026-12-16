# core-vm: view-model monitor thuần (WP-02.6, 02.7, 02.8, 02.10, 02.13)

Đường vào: `apps/core/crates/core-vm/src/lib.rs`. Crate thuần: không IO, không đồng hồ thật. `now_ms` (monotonic) và `wall_ms` (epoch) tiêm từ ngoài. Deps: `core-store`, `serde`, `serde_json`. Bản TS gốc: `GOLDEN_TARGETS` trong `apps/web/src/golden/targets.ts`.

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
- `usage: UsageStore` (buckets thứ tự chèn, roots, scan), `history: HistoryStore` (sessions, timeline, heatmap, toolStats); snapshot reset usage, invalidate history. Chưa giữ: promptSearch, ui feed. snoozes / resources / sensitive lưu thô.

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

## Golden harness

- Nguồn: spy vitest `apps/web/src/golden/{golden,setup,targets}.ts`. Sinh: `node scripts/golden-export.mjs`; `--check` không ghi. Handwritten không bị ghi đè, `sourceRef` + `sourceHash` bắt buộc.
- Fixture `tests/golden/<module>/<case>.json`. Tên `@<tz>` cho module không `tz_free`.
- `tests/golden.rs`: so `compare.float` / `unordered` / `known_diff`. `asserted` là cổng; `[]` (output chỉ đi vào hàm spy khác) gate cả output. Module có case `Skip` khi có case chạy thì đỏ. `GOLDEN_MODULE=<m>` lọc.
- `tests/golden_fns/mod.rs::call(module, fn, args, env)`: commit_graph, diff, diff_blocks, split_diff, entities, session_sort, session_groups, monitor_rows, header_status, attention, inbox, inbox_answer, status, usage, usage_view, recap, timeline, rail*, secret_mask, fold, ws_* (0 Skip). `rows.rs::Row` = JSON lỏng cho `SessionLike` / `TreeNode`. `support.rs`: `Env`, `tz_offset_min`, `val`, `opt_arg`.
- `usage_view` sinh từ helper `apps/web/src/golden/usageView.ts` (chạy store Pinia thật). Callback trong input ghi `{ "$fn", "calls" }` (`golden.ts::recordFns`, Rust `support.rs::FnTable`); `runningCommands` dùng case handwritten.
- Lệnh: `cargo test --locked -j 2 -p core-vm --test golden`; `node scripts/golden-export.mjs --check`.
- Lock + bless (WP-09.2): `tests/golden/golden.lock` (hash sha256 từng module, đúng `scripts/lib/golden-lock.mjs` + `golden_fns/lock.rs`) và `CHANGES.tsv`; test `golden_lock`. Đổi case có kiểm soát: `golden-export.mjs --diff --module <m>`, `--accept <m> --reason "..."`; chạy không cờ chỉ thêm case mới. Sau P12: `--bless <m> --reason ...` (cargo `--features bless --bin golden-bless`, ghi lại case lệch từ output Rust, `golden_fns/{runner,bless}.rs`).

## Test khác

`tests/batch.rs` (24), `stores.rs` (15), `peers.rs` (12), `replay.rs` (3), `entities_fuzz.rs` (2 000 batch, `Arc::ptr_eq`), `diff_unit.rs` (11), `derive.rs` (5), `collate.rs` (1), `inbox.rs` (3). Helper: `tests/vm_common/mod.rs`.

## Bất biến

- Mọi thời gian và múi giờ đi qua tham số (`now_ms`, `Zone`); core-vm không đọc đồng hồ.
- Sai seq bị `Drop`; snapshot luôn apply ngay. Op no-op không `make_mut`, giữ `Arc`.
- Status lạ: TS map `unknown`; Rust typed từ chối cả message.
- Kênh đầy = mất event: Pump phải stale + resync, không bỏ im lặng.
- Sort nào web dùng `localeCompare` thì dùng `collate::DEFAULT` / `NAME`; `[].sort()` mặc định so UTF-16 code unit.

## Feedback theo thời gian (WP-04.16, O6)

`feedback.rs`: `phase`, `shown`, `Pending`; chi tiết `core-vm-feedback.md`.

## Liên kết

Spec `.planning/native-ui/SPEC-02-ui-api-core-vm.md`. Report `wp/WP-02.6-report.md`, `WP-02.7`, `WP-02.8`, `WP-02.10`, `WP-02.13`. Index kế: `host-core-native.md`, `term-core.md`. Index derive: `core-vm-derive.md`, rail + text: `core-vm-rail.md`, workspace: `core-vm-workspace.md`, QR / markdown / chart: `core-vm-geom.md`. Pump dẫn xuất + TermHub marks / menu: `host-core-vm.md`.
