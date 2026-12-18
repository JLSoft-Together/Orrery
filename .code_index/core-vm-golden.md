# core-vm-golden: golden harness và test khác (`apps/core/crates/core-vm`)

Phần golden của `core-vm.md`. Crate: `core-vm.md`.

## Golden harness

- Golden JSON là spec cố định (không còn nguồn TS web để sinh lại). Sửa tay, rồi `node scripts/golden-check.mjs` kiểm `golden.lock`; module đổi có chủ đích thì `node scripts/golden-check.mjs --accept <module> --reason "<lý do>"`.
- Fixture `tests/golden/<module>/<case>.json`. Tên `@<tz>` cho module không `tz_free`.
- `tests/golden.rs`: so `compare.float` / `unordered` / `known_diff`. `asserted` là cổng; `[]` (output chỉ đi vào hàm spy khác) gate cả output. Module có case `Skip` khi có case chạy thì đỏ. `GOLDEN_MODULE=<m>` lọc.
- `tests/golden_fns/mod.rs::call(module, fn, args, env)`: commit_graph, diff, diff_blocks, split_diff, entities, session_sort, session_groups, monitor_rows, header_status, attention, inbox, inbox_answer, status, usage, usage_view, recap, timeline, rail*, secret_mask, fold, ws_* (0 Skip). `rows.rs::Row` = JSON lỏng cho `SessionLike` / `TreeNode`. `support.rs`: `Env`, `tz_offset_min`, `val`, `opt_arg`.
- `usage_view`: callback trong input ghi `{ "$fn", "calls" }`, Rust đọc qua `support.rs::FnTable`; `runningCommands` dùng case handwritten.
- Lệnh: `cargo test --locked -j 2 -p core-vm --test golden`; `node scripts/golden-check.mjs`.
- Lock + bless (WP-09.2): `tests/golden/golden.lock` (hash sha256 từng module, đúng `scripts/lib/golden-lock.mjs` + `golden_fns/lock.rs`) và `CHANGES.tsv`; test `golden_lock`. Đổi case có kiểm soát: sửa tay rồi `golden-check.mjs --accept <m> --reason "..."`. Bless: (cargo `--features bless --bin golden-bless`, ghi lại case lệch từ output Rust, `golden_fns/{runner,bless}.rs`).

## Test khác

`tests/batch.rs` (24), `stores.rs` (15), `peers.rs` (12), `replay.rs` (3), `entities_fuzz.rs` (2 000 batch, `Arc::ptr_eq`), `diff_unit.rs` (11), `derive.rs` (5), `collate.rs` (1), `inbox.rs` (3). Helper: `tests/vm_common/mod.rs`.

