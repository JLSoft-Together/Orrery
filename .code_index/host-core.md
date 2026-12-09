# host-core + layer-rules (native UI, P1)

Phần không-Tauri của `apps/shell` (đích SPEC-01). WP-01.0 mới dựng khung: trait cho vỏ, action workspace, fake để test, façade rỗng. Module dời từ shell vào ở WP-01.1 trở đi.

## Đường vào

- `apps/core/crates/host-core/src/lib.rs`: re-export trait + type chính.
- `apps/core/crates/layer-rules/tests/edges.rs`: test quy tắc tầng (SPEC-00 mục 3.1, 3.2).

## File chính

| File | Nội dung |
|---|---|
| `apps/core/crates/host-core/src/ui.rs` | `HostUi` (27 hàm vỏ phải cài), `Target`, `Confirm`, `Pick`, `SaveAs`, `Notice`, `NoticeReply`, `Capture`, `UserDir`, `Attention`, `NullUi` |
| `apps/core/crates/host-core/src/effects.rs` | `UiEffects` (hiệu ứng UI thuần cho `WorkspaceService`), `NativeDialog` |
| `apps/core/crates/host-core/src/workspace/mod.rs` | `WorkspaceHost`, `WorkspaceAction` (38 biến thể, `ALL`, `as_str`, `parse`), `Caller`, `Asked`, `NullWorkspace` |
| `apps/core/crates/host-core/src/testing.rs` | `FakeUi`, `FakeEffects`, `FakeWorkspace` (bảng action -> `Value`, mặc định `Offline`), `WorkspaceCall`, `lock` |
| `apps/core/crates/host-core/src/facade.rs` | lối vào duy nhất của `ffi-swift`, rỗng ở P1 |
| `apps/core/crates/host-core/tests/actions.rs` | `ALL` khớp `handleOrrery('..')` của `apps/web/src`; action MCP (`pane_host.rs::tool_action`), telegram (`host_telegram.rs::orrery_action`), remote đều đã phân loại; inventory 27 chuỗi không qua `WorkspaceHost` |
| `apps/core/crates/host-core/tests/traits.rs` | object-safe `Arc<dyn HostUi>`, `Arc<dyn UiEffects>`, `Arc<dyn WorkspaceHost>`; hành vi fake |
| `apps/core/crates/layer-rules/tests/support/rules.rs` | bảng cạnh chuẩn `RULES`, token cấm, danh sách façade `FACADE` |
| `apps/core/crates/layer-rules/tests/support/check.rs` | đọc `Cargo.toml` / `Cargo.lock` bằng `toml`, quét mọi file .rs trong src của từng crate |

## Bất biến

- `host-core` không phụ thuộc `tauri*`, `gpui*`, `uniffi*`, `wry`, `objc2-app-kit`, `webview2-com`; `layer-rules` bắt cả cạnh `Cargo.toml` lẫn token trong source.
- Thêm crate mới dưới `apps/core/crates/` hoặc dep nội bộ mới: sửa SPEC-00 mục 1.1, 3.1 và `RULES` cùng PR, nếu không `manifests_follow_edge_table` báo "crate lạ" / "cạnh lạ".
- `core-*` cũ giữ đúng cạnh nội bộ hôm nay (chép trong `RULES`); `core-pty` được thêm `term-proto`.
- Thêm action workspace: sửa `WorkspaceAction` + page `handleOrrery` cùng lúc; test `all_matches_page_handlers` so 2 chiều.
- Chuỗi action mới trong `remote/` hoặc telegram phải nằm trong `WorkspaceAction::ALL` hoặc bảng `DIRECT` của `tests/actions.rs`.
- Dời `host_telegram.rs` / `remote/` sang `host-core` (WP-01.6, WP-01.7): cập nhật hằng `TELEGRAM`, `REMOTE_DIRS` trong `tests/actions.rs` nếu đường dẫn khác `hosts/telegram.rs`, `remote/`.
- `pub fn` trong `facade` phải có trong `FACADE` (SPEC-00 mục 5.3).
- `core_vm::` trong `host-core` chỉ ở thư mục workspace/service và module monitor (chưa có, P2 / P4.0).
- `tokio`, `serde_json` cùng major giữa Cargo.lock của apps/core, apps/shell, apps/win (khi có).
- `scripts/qa-fast.mjs` thêm `-p layer-rules` khi đổi `Cargo.toml` / `Cargo.lock` hoặc `.rs` trong `apps/core/crates/*/src`.

## Liên kết

- Spec: `.planning/native-ui/SPEC-01-host-core.md` mục 4, 5, WP-01.0; `.planning/native-ui/SPEC-00-architecture.md` mục 1, 3, 5.3.
- Vỏ hiện tại: `shell.md`, `shell-hosts.md`, `shell-remote.md`.
