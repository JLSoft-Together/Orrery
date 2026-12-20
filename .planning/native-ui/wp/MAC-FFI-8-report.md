# MAC-FFI-8 report: gom notify 8 s, head actions, provider lịch sử, RestorePicker (mac)

Chưa commit. Chi tiết file: `.code_index/mac-ffi-gaps.md` mục MAC-FFI-8.

## Bảng việc

| Việc | Trạng thái | Chi tiết |
|---|---|---|
| 1. NTF-003 gom notify 8 s | Xong | ffi `notify_group_ffi.rs` (`notify_group_join`, `notify_group_window_ms`, `notify_group_names_shown`) bọc `core_vm::notify::grouping`; Swift `OrreryBridge/NotifyGroupCore.swift`; `Notifier.grouped` gom done / waiting trong 8 s thành 1 thông báo (id = tag `ccm-group|<mốc>`, title "N xong, M chờ", tên max 4 + "(+k)", mở session dẫn đầu, gỡ bản lẻ qua `replaces`) |
| 2. PHD head_actions | Xong một phần | ffi `head_actions_ffi.rs` (`head_actions_plan`) bọc `core_vm::workspace::head_actions`; mac đo bề rộng header, chip mode ẩn khi hẹp (core `pinned_shown`), menu "Thao tác khác" thêm mục từ core `menu_keys` mà mac có (đổi mode, hàng đợi prompt) |
| 3. Provider cho record lịch sử | Xong | `SessionRecord.provider: Option<String>` (record cũ None, không ghi khi None), ghi từ agent main trong `record_of`, đọc lại ở `parse_record`, TS `provider?: Provider`; mac dùng provider thật trước, fallback suy từ model |
| 4. RestorePicker LAY-009 / 010 | Treo | xem dưới |

## Treo và lý do

- PHD-014 / 015 (nhãn "thiếu MCP", nút "Nạp lại MCP"): core có `pane_state::mcp_missing` + `reload_mcp` nhưng cần `McpFacts` theo id pty (`reg.mcp_state(pty_id)`); id pty chỉ nằm trong `FeatureTerminal/HubTerminalView.paneId`, header pane (`FeatureWorkspace`) không thấy, và mac không có `WorkspaceService` host-core. Cần: export `CoreHandle.mcp_pane_state(pty_id)` + hook id pty từ terminal lên `WorkspaceHooks`.
- PHD-004 (menu git branch / WorktreeMenu): thuộc P7, core chưa có danh sách hành động branch cho header; chưa làm.
- Mục menu attach / turn / tools / worktree / phone: mac chưa có tính năng tương ứng nên `PaneHeadPlan.more` bỏ qua các phím này (giữ `chat`, `prompts`; `split` đã có trong phần bố cục của menu).
- LAY-009 / 010 RestorePicker: core có `workspace::restore` (`RestoreMode`, `startup_plan`, `show_picker`, `RestorePicker`, `last_summary`) và win dùng (`apps/win/src/app/root_restore.rs`, `features/launch/restore_view.rs`), nhưng dữ liệu vào là `LastWorkspace` / `LastProject` của core persist, còn mac lưu bố cục bằng `SavedLayout` riêng (`FeatureWorkspace/Model/LayoutStore.swift::startLayout`) và chưa có `RunInfo` (lần chạy đầu / tắt không sạch). Làm đúng cần: map `SavedLayout` sang danh sách project + số agent, pref `restoreMode` ask / auto / off thay `restoreOnStart`, nguồn `RunInfo` từ host, lọc tab theo project được chọn khi mở. Không chỉ là export ffi nên để gói sau.

## Quyết định cần chủ nhân

- Gom nhóm chạy trước giới hạn project: event done / waiting đã gộp (>= 2 session trong 8 s) không tính vào `NotifyPolicy` (max 3 / project / 60 s) vì thông báo gộp thay thế bản cũ cùng tag. Event lẻ vẫn qua policy như win.
- Thông báo gộp không có nút trả lời (nhiều session), chỉ mở session dẫn đầu (ưu tiên đang chờ).

## Kiểm

- `cargo test --locked -j 4 -p ffi-swift -p core-store -p core-monitor`: xanh (test mới: `notify_group_ffi` 3, `head_actions_ffi` 3, `history::provider_round_trips_and_old_records_have_none`). Không đụng core-vm nên không chạy `-p core-vm`; golden không đổi (field None không serialize).
- `cargo clippy -j 4 -p ffi-swift -p core-store -p core-monitor -- -D warnings`: sạch.
- `JIN_MAX_THREADS=4 node scripts/mac-core.mjs`: sinh lại `OrreryCore.swift` + xcframework (arm64 debug).
- `swift build --build-tests -j 4` xanh; `swift test --skip-build --no-parallel` full suite 1421 test, 0 lỗi (mới: `NotifyGroupTests` 2, `PaneHeadTests` 2, `ResumeProviderTests` 1).
- `mac-arch-check` 25 (không tăng), `native-arch-check` 0, `index-check` ok.
- `npm run qa -- --no-native`: 8/10. 2 FAIL có sẵn, không do gói này: (1) typecheck `@ccm/pwa` cần `cargo build -p core-remote-wasm --target wasm32-unknown-unknown` mà máy chưa cài target wasm32 (`can't find crate for core`); (2) `layer-rules::ffi_swift_uses_only_facade` báo `ffi-swift/src/handle.rs:76` gọi `host_core::preview::ipc::install` (có từ commit 679dd0fd, gói này không sửa file đó). `@ccm/shared` typecheck + vitest pass.
- Snapshot: không đổi UI tĩnh nên không ghi baseline mới. Không gửi notification thật, không chạy app.

## File

- Rust: `ffi-swift/src/notify_group_ffi.rs` (mới), `ffi-swift/src/head_actions_ffi.rs` (mới), `ffi-swift/src/lib.rs`, `core-store/src/extra.rs`, `core-store/src/persist/history.rs`, `core-monitor/src/monitor/publish.rs`; TS `packages/shared/src/types.ts`.
- Swift: `OrreryBridge/NotifyGroupCore.swift` (mới), `OrreryBridge/HeadActionsCore.swift` (mới), `FeatureNotify/Notifier.swift`, `FeatureWorkspace/Model/PaneHeadPlan.swift`, `FeatureWorkspace/Views/PaneHead.swift`, `FeatureDisk/{ResumeProvider,HistoryData,HistoryFeedData}.swift`, `Router/AppModel+HistoryResume.swift`, `Localizable.xcstrings` (3 key `notify.group.*` en + vi), binding sinh `OrreryFFI/OrreryCore.swift`.
- Test: `FeatureNotifyTests/NotifyGroupTests.swift` (mới), `FeatureWorkspaceTests/PaneHeadTests.swift`, `FeatureDiskTests/ResumeProviderTests.swift`.
