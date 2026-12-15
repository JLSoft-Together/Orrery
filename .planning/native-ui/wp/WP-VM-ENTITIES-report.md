# WP-VM-ENTITIES report

Ngày 2026-12-16, máy mac. Mục tiêu: app mac bỏ `monitorAttach`, mọi entity monitor đi qua VM (`VmHandleFfi.observe` + `FrameDto`). Index: `.code_index/host-core-vm.md`, `core-vm.md`, `mac-core.md`, `host-core-native.md`.

## Thiết kế

- Mac `MonitorState` dùng: terminals (JSON thô), terminalOrder, agents, activity (cap 400), limits, codexLimits, spans (`SpanLog`), usage (`UsageSnapshot`), favorites, snoozes, portConflicts (từ `resources`). Links không dùng.
- Chọn JSON theo loại thay DTO có kiểu: model Codable của mac đã đúng shape wire, sanitize giữ nguyên (cùng serialize của `core_store`), không nhân đôi ~50 trường Terminal / Agent sang UniFFI. Test `no_secret` vẫn xanh (không trường nào có chữ `token`).
- Entity đọc từ snapshot của chính frame (`VmFrame.snapshot`, cùng `Arc` pump vừa ghi), không gọi lại Rust sau callback: không lệch rev, activity đúng số mới. Bỏ cách `terminalsJson(ids)` trong Task nền ở mac.

## Đã làm

- core-vm: `Changes.tool_spans` (`KeyDelta` id terminal có bucket span đổi / bị xoá), `ToolSpans::terminals()`; `state.rs` ghi delta ở `tool.span`, `toolSpans.data`, `terminal.removed`.
- host-core: `VmFrame.snapshot: Arc<VmSnapshot>` (PartialEq tay, so `Arc::ptr_eq`); `monitor/entities.rs` `EntityParts` + `entity_parts(snapshot, changes, full)`, `VmFrame::entities()`, `VmHandle::entities()`; facade export `EntityParts`.
- ffi-swift: `EntitiesDto`, `FrameDto.entities` (nil khi core chưa có data), `VmHandleFfi.entities()`; `FrameDto.stale` = `snapshot.stale` (trước đọc bit STALE nên frame hồi phục cũng báo stale).
- mac: `CoreEntities.swift` (parse + `updates` cho trạng thái kết nối), `MonitorState.apply(CoreEntities)`, `SourceUpdate.entities`, `MonitorStore` xử lý + gửi `toolSpans.get` sau full; `FfiCoreSource` chỉ còn VM (bỏ `monitorAttach`, `MonitorRelay`, `monitorSend`), `send` qua `VmHandleFfi.send`; `FfiVmFeed.attach(vm, entities:)`, terminal của `CoreDerived` lấy từ frame.
- Stale: frame `stale` thì `.connecting` (giữ state cũ, `isStale` true), full frame sau resync thì `.live` + thay toàn bộ. Core chưa có data thì không reset state cache.
- `monitorAttach` / `monitorSend` vẫn export (test `native_core.rs`, `native_boot.rs`).

## Test

- Rust (`cargo test --locked -j 2 -p core-vm -p host-core -p ffi-swift -p layer-rules --no-fail-fast`): core-vm 103, host-core 970 (thêm 4 ở `monitor/entities_tests.rs`), ffi-swift 7 (`native_core.rs` kiểm entities frame đầu + `entities()` + `send`), layer-rules 14; 0 lỗi.
- clippy `-p core-vm -p host-core -p ffi-swift --all-targets --no-deps -D warnings`: sạch. `golden-export.mjs --check`: ok (731 + 40).
- `apps/shell` 52 pass; `apps/win` 459 pass (không phải sửa).
- mac: `node scripts/mac-core.mjs` ok; `xcodebuild build test`: BUILD + TEST SUCCEEDED, 376 test, 0 lỗi (mới `CoreEntitiesTests` 6; bỏ test `MonitorRelay`; `CoreLiveTests` core thật chờ entities full: pass).
- `npm run qa -- --no-e2e`: cargo pass; `lint-ui-strings scan` đỏ ở 50 chuỗi literal trong view mac không đụng tới (có từ trước).

## Còn lại

- Links (peer) chưa có JSON entity (mac không dùng; id vẫn trong frame).
- Chưa chạy app thật với core sống (bundle `dev.ccm.orrery.shell.dev`).
- Win DevCore vẫn đọc `snapshot().state` khi nhận frame; có thể chuyển sang `VmFrame::entities()` / `VmFrame.snapshot` để hết lệch rev.
- `monitor_attach` có thể bỏ khỏi FFI khi không còn test dùng.
