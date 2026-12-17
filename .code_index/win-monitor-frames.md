# win-monitor-frames: nhận frame WP-05.10 và compact orbit (`apps/win/src/vm`)

Phần frame của `win-monitor.md`. Khung: `win.md`.

## WP-05.10: nhận frame (`apps/win/src/vm`)

- `sequencer.rs::FrameSequencer` (bản Rust của mac `FrameSequencer`): `check(full, rev, base_rev) -> Verdict::{Apply, Drop, Gap}`; full thì apply; delta `base_rev == last` apply; `rev <= last` drop; lệch hoặc frame đầu không full thì `Gap` 1 lần rồi drop mọi delta tới khi có full.
- `touched.rs`: `Touched::of(&Changes, full)` (id terminal / agent upserted + removed, `SliceMask`; full thì chỉ bit SNAPSHOT), `VmChanged::{Slices(SliceMask), Rows(Vec<String>)}`; `VmModel: EventEmitter<VmChanged>`.
- `core_source::sink(tx, resync)`: Frame -> sequencer -> `Feeder::convert` -> `try_send` Events / Host / `SourceMsg::Touched` (Touched gửi sau Events). Gap thì `resync` (thread riêng gọi `vm.send({"type":"resync"})`, `resync_of`). Changes rỗng thì không gửi gì.
- `VmModel::apply_batch` gộp mọi `Touched` trong lô, emit `VmChanged` sau khi áp state, rồi `cx.notify()` 1 lần.
- Bất biến: pump + flush policy (hidden 1000 ms, heavy 300 ms, urgent 16 ms) ở `host-core` / `core-vm::client`, app không tự gộp theo thời gian; sink không bao giờ chờ UI (channel unbounded, chỉ khoá `Feeder` trên thread pump).
- Lệch spec 5.3: chưa có `Entity<RowModel>`; list lọc theo id trong `VmChanged::Rows`. `VmModel` giữ `SessionSource` thay vì `VmHandle` trực tiếp.
- Test: `tests/vm_frames.rs` (burst 2001 frame, row id, Changes rỗng, hidden 1000 ms bằng `core_vm::client::Client` thật, gap resync 1 lần).
- WP-08.P4.6 (orbit): `features/orbit/compact{,_model}.rs` compact thật (3 nhóm Waiting / Running / Other từ `core_vm::derive::compact::compact_view`, snooze 15 phút, bấm dòng thoát compact + mở pane), `edit.rs` đổi tên inline (bấm tên / F2 / menu) + popover ghi chú (menu), `signals.rs` chip card focus (quiet, denied, limit, mode). Pin / snooze / OpenSession khoá `(machine, id)`: `marks::pin_key` (local = id trần để giữ prefs cũ), `VmModel::toggle_pin_of`, `OrbitEvent::{OpenSession, ViewDiff}(SessionRef)`. Test `tests/compact_p46.rs`.
