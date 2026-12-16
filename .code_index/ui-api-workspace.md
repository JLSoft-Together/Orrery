# ui-api workspace: client typed cho layouts / restore / cmdhist (WP-08.P5.5)

Khung chung: `ui-api.md`. Domain P3: `ui-api-p3.md` (Req / Resp của `ccm:layouts-*`, `ccm:cmdhist-*`, `ccm:run-state`, `ccm:dirs-exist` đã typed từ WP-02.1 / 02.3 / 02.17c). Model: `core-vm-workspace-p56.md` (`SavedLayout`, `RestoreMode`, `gone_dirs`). Report: `.planning/native-ui/wp/WP-08.P5.5-report.md`.

## File

| File (`ui-api/src/workspace/`) | Nội dung |
|---|---|
| `link.rs` | trait `WorkspaceLink { call(channel, args), pref(key), set_pref(key, value) }`; `impl for HostCore` (`call_inside`, lỗi `not ported` -> `NotFound`, prefs `PrefOp::Set`) |
| `layouts.rs` | `list` (`Vec<SavedLayout>`, bỏ mục không đọc được), `save(&LayoutDraft) -> SaveOutcome::{Saved(SavedLayout), Rejected(error)}`, `delete`, `set_open_on_start` |
| `restore.rs` | `run_state -> RunInfo`, `dirs_exist` (dedupe bằng `unique_dirs`, `None` khi rỗng / handler trả null), `gone` (`BTreeSet`), `mode` / `set_mode` (`ccm.workspace.restoreMode`), `login_hint_off` / `set_login_hint_off` |
| `history.rs` | `list`, `add`, `remove` trên `CmdHistEntry` |
| `mod.rs` | `CHANNELS` (9 kênh client dùng) |

## Bất biến

- Native shell gọi `ui_api::workspace::*` với `&HostCore` (hoặc `WorkspaceLink` giả), không tự ghép `Value`; kết quả là kiểu của `core-vm`.
- `ui-api` giờ phụ thuộc thêm `core-vm`, `core-prefs` (cạnh có sẵn trong `layer-rules` `RULES`).
- Không kênh mới: 9 kênh đã `typed` trong `channels.tsv`; module này là lớp client typed phía gọi.
- Route::Native cho tool MCP: `RoutedWorkspace::phase()` = P5 khi `core.is_native()` từ WP-01.18; WP này chỉ thêm test (xem dưới).

## Test

- `ui-api/tests/workspace_api.rs` 7 (layouts round-trip, draft bị từ chối, bỏ mục hỏng, restore + thư mục mất, mode / login hint, cmdhist, mọi call dùng kênh đã khai) trên `Desk::standard` thật.
- `host-core/tests/routing.rs::native_shell_answers_every_workspace_mcp_tool_from_the_service` (headless native, 10 tool qua HTTP MCP + route P5 của 10 action tool).
- `host-core/src/workspace/service/tests_p55.rs` 5: `hand_back` (ngoại lệ 2), `open_session` (ngoại lệ 5), menu click (ngoại lệ 6) không gõ khi chưa có thao tác.
