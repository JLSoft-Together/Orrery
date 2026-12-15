# HC-WIRE2 report: Compact, FrameDto tree / status_bar, ws.handoff / ws.merge

Ngày 2026-12-16. Không sửa core-vm, không commit.

## 1. Compact vào host-core (ngoại lệ 1, §11x)

- `workspace/service/compact.rs`: `start` (pane claude / codex, status `idle`, không prefill / compact đang chạy, rồi `deliver` gõ prompt handoff), `tick` (mỗi `WorkspaceService::tick`: `compact_tick` -> `Check` đọc file qua `ccm:read-file`, chỉ `kind == missing` chặn như web, rồi `/compact`; `Resumed` khi `compactions` tăng, gõ dòng đọc handoff), `sweep` mỗi 15 s (`COMPACT_SWEEP_MS`, quá 10 phút thì tắt auto + notice `timeout`), `cancel`, `stop_auto` (`WorkspaceService::compact_cancel` / `compact_stop_auto`).
- `compact_text.rs`: prompt / resume / 9 notice en + vi (copy `ui-base/i18n`), `CompactNotice` -> `ServiceIo::toast`.
- `ServiceIo`: `TermInfo.compactions` + `cwd`, `offset_min` (HostIo dùng `core_transcript::time::local_offset_ms`). Pref `ccm.compactAuto` (khác `0` là auto).
- `Acts::deliver` xoá `prefillAuto` sau khi gõ (nếu không sweep báo timeout giả sau 10 phút).
- `ws.compact` (`phone_ops.rs`, ghi log điện thoại, `act_error`: pane bận / state -> `busy`, không phải agent -> `notFound`) và `session.compact` (Telegram: `since` lệch -> `state`, prefill / compact -> `busy` kèm pane, còn lại `state`).
- Test (`tests_compact.rs`, 6): pane `working` / `waiting` / `stale` / `unknown` không nhận byte, không toast, không ghi flow (`a_busy_pane_receives_no_byte_from_compact`); chỉ claude / codex; prompt đúng 1 lần rồi `busy`; flow đủ 3 bước (handoff, `/compact\r`, `Read ... and continue.\r`) và tick lại không gõ thêm; file thiếu thì không gõ `/compact` và chỉ báo 1 lần; sweep 11 phút + cancel; auto tắt thì `/compact` và dòng resume không có Enter. Cộng 1 test `compact_text`.
- Số test: host-core lib 1109 pass (3 ignored) sau cả 3 mục.

## 2. FrameDto mang `tree` + `status_bar`

- `ffi-swift/src/vm_tree_dto.rs` (mới): `RailTreeDto` / `TreeNodeDto` / `AppPageDto`, `StatusCellDto` / `QuotaWindowDto`; `vm_dto.rs:37-38` thêm 2 field, `From<Frame>` map `f.tree` / `f.status_bar`. `lib.rs`: `#[macro_use] mod vm_dto` để dùng `word!`.
- Swift: `OrreryBridge/CoreTree.swift` (`CoreRailTree`, `CoreStatusCell`...), `CoreDerived.tree` / `.statusBar` (thay khi frame có, giữ khi vắng). Test fixture `CoreEntitiesTests` / `CoreDerivedTests` thêm 2 tham số.
- Test: ffi-swift lib 5 (2 mới: chuyển đổi tree, cell), `native_core` mở rộng (frame thật có cell `terminals` và node `m:local` kind `machine` sau `observe(Rail)`), Swift `testTreeAndStatusBarReplaceWhenPresentAndSurviveOtherFrames` pass (`swift test --filter OrreryBridgeTests`, sau `node scripts/mac-core.mjs`).

## 3. `ws.handoff` / `ws.merge`

- `handoff_merge.rs`: port `handoffMove.ts` (`is_handoff_name`, `parse_handoff_list` top 5, `handoff_prompt`) và `pipelineBoard.ts` (`wp_root`, `shell_quote`, `merge_command`, `WP_SCRIPT`).
- `ws.handoff`: `ccm:handoff-list` theo cwd, tên phải nằm trong top 5, busy nếu có prefill / compact, gõ `Read .planning/<name> and continue the work from where it stops.` KHÔNG Enter (exception 7). `ws.merge`: mở shell mới (`run_script`, giữ focus cũ), gõ `node ~/.claude/jin/scripts/wp-pane.mjs merge <n> --repo <root>` KHÔNG Enter; xoá `pendingCommand` để shell native không gõ 2 lần.
- Test (`tests_handoff.rs`, 5): tên / danh sách, lệnh merge + root worktree, handoff gõ không Enter và từ chối (tên sai, pane shell, pane không có), handoff busy khi Compact đang chạy, merge mở shell + gõ khi link sẵn sàng + tick lại không gõ thêm. `tests_phone` bỏ vòng assert `internal`.

## Kiểm (mỗi mục xanh)

- apps/core `cargo test --locked -j 2 -p host-core -p ffi-swift -p layer-rules`: host-core lib 1109 pass / 3 ignored, actions 6, headless 2, native_boot 3, routing 5, traits 5; ffi-swift 5 + 2 + 3 + 2; layer-rules 3 + 11; 0 fail. Clippy `-p host-core -p ffi-swift --all-targets --no-deps -D warnings` sạch.
- apps/shell `cargo test --locked -j 2`: 52 pass. apps/win `cargo check` ok (1 cảnh báo `rustls` deprecated có từ trước). `index-check` ok 94 file. File service lớn nhất: `phone.rs` 373 dòng.
- Không đổi `FACADE` / layer-rules (ffi-swift đã phụ thuộc core-vm).

## Treo

- Gõ tay vào pane để dừng auto (`stop_auto`): host đã có `WorkspaceService::compact_stop_auto`, nhưng vỏ native chưa gọi khi owner gõ trong pane. `compact_cancel` chưa có nút UI native.
- Bước `/compact` và dòng resume đi qua `flush_pending` / `deliver` như prefill khác: gate "bận" chỉ ở `start` + `Check` (status `idle`) giống core-vm, `Resumed` chạy khi `compactions` tăng không xét status (đúng web).
- Pane shell mới của `ws.merge` chưa persist trong `ccm.workspace.panes` cho tới khi có `sessionId` (giống `ws.open` shell); nếu prefs đổi trước khi shell có link thì `refresh` nạp lại và pane mất. Chưa gặp trong test.
- Chuỗi notice vi giữ "Anh" như web.
- Swift UI chưa dùng `CoreDerived.tree` / `statusBar` (chỉ bridge).
