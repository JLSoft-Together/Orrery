# win-e2e-orca: test parity Orca + cảnh ảnh Orca (ORCA-OP10, `apps/win/tests`)

Module cha: `win-e2e.md` (adapter E2E + snapshot L4). Report: `.planning/native-ui/wp/ORCA-OP10-report.md`.

| Việc | File |
|---|---|
| Đo bounds `Root` thật so SPEC-12b | `apps/win/tests/orca_parity.rs`, `apps/win/tests/orca_parity_parts.rs` |
| Danh sách lệch Orca có lý do (`DEVIATIONS`); test đỏ khi có lệch mới, hoặc lệch đã hết mà chưa xoá dòng | `apps/win/tests/orca_parity_support/mod.rs` |
| Cảnh Orca: `win-chat`, `win-workspace-single`, `win-settings-page`, `git-log` | `apps/win/tests/scene_support/orca.rs` |
| Chọn theme cho ảnh: env `ORRERY_SCENES_THEMES` (danh sách cách nhau bằng dấu phẩy) | `apps/win/tests/scene_shots.rs` |

## Bất biến

- Lệch mới so với Orca phải có dòng trong `DEVIATIONS` kèm lý do. Lệch đã hết thì xoá dòng đó.
- Chạy test với `--nocapture` để in bảng bounds.

## Test trên mac (W1)

- `git_exec.rs` unix: `process_group(0)` + `kill -KILL -pgid`.
- Phím test theo `cfg!(target_os)`; `ignore` ngoài Windows: orca_parity titlebar, `rail_ctrl_f_*`.
- Animation gpui: test slide `sleep` + `refresh()`.
