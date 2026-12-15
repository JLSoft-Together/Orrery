# core-vm: view-model monitor thuần (WP-02.6, 02.7, 02.13)

Đường vào: `apps/core/crates/core-vm/src/lib.rs`. Crate thuần: không IO, không đồng hồ thật. `now_ms` (monotonic) và `wall_ms` (epoch) tiêm từ ngoài. Deps: `core-store`, `serde`, `serde_json`. Bản TS gốc: `GOLDEN_TARGETS` trong `apps/web/src/golden/targets.ts`.

## Sơ đồ module

```
lib.rs
 ├ client.rs ── client/{seq, urgent, flush}   Client, SeqGate, is_urgent, FlushPolicy
 ├ state.rs                                   MonitorState::apply(events, now_ms), Focus
 ├ entities.rs ── entities/{map, kinds, activity, tool_spans, peers, peers_recent, extras, favorites, time}
 ├ frame.rs                                   Rev, SliceMask, Changes, Frame, FrameSink, VmSnapshot, DerivedView, HeaderSlice
 ├ graph.rs                                   port commitGraph
 ├ diff.rs ── diff/{model, parse, blocks, word, fold, split, opts}
 └ derive.rs ── derive/{pricing, recap, timeline, usage}   file rỗng, chờ WP-02.10
```

## Entities (WP-02.7)

- `entities/map.rs::EntityMap<T: Entity>`: `BTreeMap` theo id. List tự sort.
- `EntityMap::apply_ops(&[EntityOp]) -> KeyDelta`: `Upsert` (qua `sanitize`), `Remove`, `Patch` (qua `touched_by` / `apply_patch`). Op cùng id trong batch gộp trước, ghi một lần.
- `KeyDelta` (upsert / remove, `merge`, `is_empty`) là thứ `Changes` mang lên frame.
- Entity không đổi giữ nguyên `Arc` (`Arc::ptr_eq`), không vào `KeyDelta`.
- Đã port: terminals, agents, activity, toolSpans, peers, extras, favorites; `kinds.rs::terminal_order`, `peers.rs::peer_link_id`, `time.rs::parse_ms`.

## State

- `state.rs::MonitorState::apply(events, now_ms) -> Changes`: gom op theo loại, `flush_entities`, clear `focus.agent` khi agent bị xoá, `activity.push`.
- `hydrate(snapshot, &mut Changes)`: snapshot thay toàn bộ store, bật SNAPSHOT + slice liên quan.
- Chưa port: usage, history, promptSearch, ui feed. snoozes / resources / sensitive lưu thô.

## Client, seq, flush (WP-02.7)

- `client.rs::Client::receive(m, now_ms, wall_ms) -> Received { Applied | Queued { due, urgent } | Dropped | Resync }`. Snapshot / direct apply ngay; event thường vào `queue` rồi `FlushPolicy::next` trả `due`.
- `flush(wall_ms)` áp cả queue thành một batch. `set_visible`: hiện thì flush ngay, ẩn thì chờ `HIDDEN_FLUSH_MS`.
- `client/seq.rs::SeqGate` + `Accept { Apply { immediate }, Drop, Resync }`: seq liền sau thì apply; nhảy seq chưa chờ thì `Resync`; còn lại `Drop`. `lost()` trả true một lần.
- `client/urgent.rs::is_urgent`: terminal waiting / error / đang focus; agent waiting / error / completed / đang chọn / thuộc terminal focus; `AgentRemoved` của agent đang chọn.
- `client/flush.rs::FlushPolicy`: hằng số port `connection.ts:25-35` (`FRAME_MS`, `HEAVY_*`, `HIDDEN_FLUSH_MS`, ...).

## Frame (WP-02.7)

- `frame.rs::Frame { rev, base_rev, full, changes, terminal_order, order_changed, header, urgent }`; `Frame::merge` gộp hai frame liền nhau (`full` khi `rev != base_rev`).
- `Changes { terminals, agents, links, activity_appended, slices: SliceMask }`.
- `SliceMask` bit: SNAPSHOT, TERMINALS, AGENTS, LINKS, ACTIVITY, TOOL_SPANS, EXTRAS, FAVORITES, LOADING, FOCUS, USAGE, HISTORY, SEARCH, SETTINGS, REPLIES, STALE.
- `VmSnapshot { rev, stale, state: Arc<MonitorState> }`; `FrameSink::on_frame`.
- `HeaderSlice {}` rỗng, WP-02.8 điền. `DerivedView { Header, Groups, Rail, Inbox, Usage }`.

## Pump (host-core, WP-02.7)

`apps/core/crates/host-core/src/monitor/pump.rs::Pump` (thread `orrery-vm-pump`; `monitor/source.rs::PumpSource`; test `monitor/pump_tests.rs`).

- `Pump::start(TrustedTap, Arc<dyn FrameSink>)`, `with_source(..., PumpConfig)`; kênh `sync_channel` 4096 (`CHANNEL_CAPACITY`).
- Listener `try_send` lỗi (kênh đầy) tăng `lost` -> `on_lost`: frame STALE, `client.lost()`, `resync()`.
- `resync()`: `PumpSource::resync` gửi `{"type":"resync"}` qua `TrustedTap::send`, parse snapshot. `send(ClientMessage::Resync)` chỉ bật cờ.
- Snapshot đầy xoá `stale`. `terminal_order` gửi khi đổi hoặc khi full.
- `snapshot()` clone `Arc` dưới `RwLock`; `set_focus`, `set_visible`, `observe(view) -> ObserveGuard` (đếm refcount).

## Commit graph, diff (WP-02.6 Lượt 2, WP-02.13)

- `graph.rs`: `extend_graph(&GraphState, &[CommitLink]) -> GraphPage`, `clamp_lane`, `flat_rows`, `graph_width`; `MAX_LANES` 30.
- `diff/parse.rs::parse_unified_diff`, `hunk_patch`, `first_changed_line` -> `model.rs::DiffFile` / `DiffHunk` / `DiffLine`. Số là i64; quá 18 chữ số kẹp i64::MAX.
- `diff/blocks.rs::change_blocks`, `split_modified`, `view_blocks`, `block_at`, `block_patch`.
- `diff/word.rs::word_diff` (`WORD_DIFF_LIMIT`): cột UTF-16 khớp JS; GPUI đổi sang byte / char ở lớp hiển thị.
- `diff/fold.rs::fold_rows`; `diff/split.rs::split_model`, `map_row`, `connector_path`, `visible_fragments`, `mid_row`, `scroll_top_for`.
- `diff/opts.rs::read_diff_opts(stored, old_layout)` / `write_diff_opts`: đọc `ccm.workspace.diffOpts` và key cũ `ccm.workspace.diffLayout`; caller truyền chuỗi vào.
- Bench `tests/diff_unit.rs` (ignored): parse 5 MB, release 4,6 ms, limit 50 ms.

## Golden harness (WP-02.6 Lượt 2)

- Nguồn: spy vitest `apps/web/src/golden/{golden,setup,targets}.ts`. Sinh: `node scripts/golden-export.mjs`; `--check` không ghi, đỏ khi lệch hoặc `sourceHash` handwritten sai. Handwritten không bị ghi đè.
- Fixture `tests/golden/<module>/<case>.json`, `format: orrery-golden/1`. Tên `@<tz>` cho module không `tz_free`.
- `tests/golden.rs::golden_cases_match_web`: so `compare.float` / `unordered` / `known_diff`. `asserted` là cổng: `"$"` gate tất cả, `rows[0].lane` / `[].id` gate path đó; ngoài cổng chỉ in `observed`. Module có case `Skip` trong khi có case chạy thì đỏ. `GOLDEN_MODULE=<m>` lọc.
- `tests/golden_fns/mod.rs::call(module, fn, args, env)`: `None` = `Skip`. Đã có: commit_graph, diff, diff_blocks, split_diff, entities. session_sort, usage Skip đến WP-02.8 / 02.10. `support.rs`: `Env`, `tz_offset_min` (LA theo DST), `parse_iso_ms`.
- Lệnh: `cargo test --locked -j 4 -p core-vm --test golden`; `node scripts/golden-export.mjs --check`.

## Test khác

`tests/batch.rs` (24), `stores.rs` (15), `peers.rs` (12), `replay.rs` (3), `entities_fuzz.rs` (2 000 batch ngẫu nhiên, kiểm `Arc::ptr_eq`), `diff_unit.rs` (11). Helper: `tests/vm_common/mod.rs`.

## Bất biến

- Mọi thời gian đi qua tham số; core-vm không đọc đồng hồ.
- Sai seq bị `Drop`; snapshot luôn apply ngay.
- Op no-op không `make_mut`, giữ `Arc`.
- Status lạ: TS map `unknown`; Rust typed từ chối cả message.
- Kênh đầy = mất event: Pump phải stale + resync, không bỏ im lặng.
- So chuỗi dùng UTF-16 code unit thay `localeCompare`; collation chốt WP-02.8.

## Liên kết

Spec `.planning/native-ui/SPEC-02-ui-api-core-vm.md`. Report `.planning/native-ui/wp/WP-02.6-report.md` (Lượt 2), `WP-02.7-report.md`, `WP-02.13-report.md`. Index kế: `host-core-native.md`, `term-core.md`. Còn: WP-02.8 (HeaderSlice), WP-02.10 (derive/*).
