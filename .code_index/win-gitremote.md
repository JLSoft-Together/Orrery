# win-gitremote: PR panel, CI chip, issue, worktree (W8 G9)

Con của `win-git.md`. Dùng lại kênh core có sẵn (`ccm:gh-pr`, `ccm:gh-ci`, `ccm:gh-issues`, `ccm:wt-*`, `ui-api/src/git/github.rs`, `ui-api/src/worktree/`), win không viết lại logic git / GitHub.

| Việc | File |
|---|---|
| Dữ liệu thuần PR / CI / issue | `features/gitremote/data.rs`: `Pr`, `merge_gate` (Ready / Draft / Closed / Conflicts / Blocked / Checking), `MergeMethod`, `merge_args`, `Ci` + `CiState`, `Issue`, `Throttle` (`CI_MIN` 60 s), `error_key`, `quiet_code` |
| State + request | `features/gitremote/view.rs` `GitRemoteView`: `set_branch` (đổi nhánh thì load PR, cùng nhánh thì `refresh_if_due` max 1 lần / 60 s), `load_ci` theo `head_sha` của PR, `toggle(Tab)`, `merge`, `open_issue`. Mọi gọi qua `vm/git_remote::ask` (nền, tự đăng ký repo) |
| Vẽ | `render.rs` (chip CI + chip PR + nút Issue + popover: PR, danh sách run, phương thức merge, xoá nhánh), `render_issues.rs` (danh sách + chi tiết) |
| Worktree | `features/worktree/data.rs` (`WtRow` từ `wt-sweep scan`, `Compare` từ `wt-compare`, `can_remove`, `can_merge`, `eligible_paths`, `parse_remove`), `view.rs` `WorktreeView` (`merge`, `remove`, `sweep`), `render.rs` |
| Điểm gắn | `features/changes/view.rs` (`HeaderParts { views, on_branch }`, `set_header` ở `opts.rs`; `on_branch` gọi cuối `load` sau khi có `branches`), `changes/render.rs::header` (`.children(header)`), dựng ở `app/git_header.rs::parts` (features không import chéo), gọi ở `app/tools.rs` nhánh `ToolTab::Changes`. `Fetch<T>` dùng chung: `vm/fetch.rs` |
| i18n | `apps/win/i18n/w8/{en,vi}.json`, prefix `w8.` |
| Test | `tests/gitremote_w8.rs`, `tests/worktree_w8.rs`, hub giả có kịch bản `tests/w8_support/mod.rs` (không gọi GitHub thật) |

## Bất biến

- Hộp xác nhận nằm ở core (native, 1 lần): `gh-pr merge` (`ghMerge`), `wt-merge`, `wt-sweep remove` (`wtsweep`, liệt kê lệnh `git worktree remove`). UI win không hiện confirm thứ hai.
- Xoá worktree: chỉ `wt-sweep remove` (core confirm 1 lần, huỷ thì không chạy gì); không chạy `wt-cleanup run` (thư mục đã mất sau khi xoá, lệnh cleanup của `.orrery/worktree.json` chưa được hỗ trợ). `scan` / `remove` gửi `busy` + `sessions` lấy từ terminal đang mở (`app/git_header.rs::activity`, `WorktreeView::set_activity`) để core gắn lý do `open`. Nút Xoá tắt khi `clean != true` hoặc `eligible == false`.
- Merge PR chỉ khi `merge_gate == Ready`; `merging` chặn bấm đôi; `cancelled` im lặng.
- CI refresh theo sự kiện (đổi nhánh, mở panel, nút tải lại, sau merge) hoặc max 1 lần / 60 s qua `ChangesView::load`; không timer riêng. `refresh_if_due` bỏ qua khi pane chưa vẽ lại từ lần tick trước (`drawn`).
- Repo không phải GitHub / không có remote / core offline: không vẽ chip.
- Link chỉ mở khi `https://` (`safe_url`).
