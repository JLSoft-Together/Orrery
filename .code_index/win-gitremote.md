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
- Xoá worktree: với mỗi worktree có nhánh, `data::run_cleanups` gọi `wt-cleanup check`, có lệnh thì `wt-cleanup run` (core hỏi confirm lần đầu, huỷ thì im lặng, lỗi thì Note `cleanup-failed` kèm output và KHÔNG xoá), rồi mới `wt-sweep remove` (confirm 1 lần). `scan` / `remove` gửi `busy` + `sessions` chỉ từ terminal còn sống (`app/git_header.rs::live_activity`, bỏ `ended_at`; `WorktreeView::set_activity`) để core gắn lý do `open`. `WorktreeView::set_activity`) để core gắn lý do `open`. Nút Xoá tắt khi `clean != true` hoặc `eligible == false`.
- Merge PR chỉ khi `merge_gate == Ready`; `merging` chặn bấm đôi; `cancelled` im lặng.
- CI refresh theo sự kiện (đổi nhánh, mở panel, nút tải lại, sau merge) hoặc max 1 lần / 60 s qua `ChangesView::load`; không timer riêng. `refresh_if_due` bỏ qua khi pane chưa vẽ lại từ lần tick trước (`drawn`).
- Repo không phải GitHub / không có remote / core offline: không vẽ chip.
- Link chỉ mở khi `https://` (`safe_url`).

## R1 (22/12): phần G9 còn lại

| Việc | File |
|---|---|
| Data thuần PR / log / watch | `gitremote/ops.rs`: `title_from_branch`, `Bases::choices` (max 8, default đầu, bỏ head), `can_create`, `create_args`, `parse_log` (max 200 dòng), watch / unwatch / `deleteBranch` args |
| State + request | `gitremote/view_ops.rs`: `open_create`, `pick_base`, `create_pr`, `open_log`, `delete_branch`, `sync_watch` |
| Vẽ | `gitremote/render_ops.rs` (form tạo PR, xem log job, "chưa có PR" + nút tạo) |
| Chip CI ở rail | `gitremote/board.rs`: `CiBoard` Global (CI theo repo + nhánh, ghi ở `load_ci`), `rail_chip(key)` cho hàng worktree; gắn 1 dòng ở `features/rail/render.rs::worktree_row` |
| Worktree | `worktree/ops.rs` (`wt-diff`, `wt-config`, `wt-suggest`, `wt-approve`, `new_path`), `view_ops.rs` (`toggle_files`, `toggle_config`, `suggest`, `approve`, `open_create`, `create_worktree`), `ops_render.rs`. `app/git_header.rs` gắn `ProcessGitSource` |
| Test | `tests/gitremote_r1.rs`, `tests/worktree_r1.rs` |

- Tạo PR: core `gh-pr create` không có confirm; nút "Tạo pull request" trong form (hiện đủ head / base / title) là confirm duy nhất, `creating` chặn bấm đôi, lỗi giữ form. Body là TextInput 1 dòng (kit chưa có ô nhiều dòng).
- Xoá nhánh PR: chỉ khi PR đã đóng / merge; core confirm `ghMerge` 1 lần; huỷ thì im lặng.
- Watch CI: `gh-ci watch` đúng 1 lần mỗi sha khi CI `pending` (chỉ ở `load_ci`, tức pane đã vẽ), `unwatch` khi CI xong; không timer riêng, refresh vẫn max 1 lần / 60 s.
- Tạo worktree: `GitSource::add_worktree` ngoài UI thread (cùng đường màn Launch), đường dẫn `worktree_path` cạnh checkout CHÍNH (`ops::main_checkout` = entry đầu của `git worktree list`, đứng trong worktree phụ cũng không bị lồng), nút Tạo là confirm duy nhất, tên nhánh qua `is_valid_ref_name`.
- `wt-suggest` / `wt-approve`: core confirm 1 lần (`confirmRun`).
- Esc: popover PR và worktree `track_focus` + `on_key_down("escape")`, đóng cả form / chi tiết đang mở.
- Chip CI rail chỉ có dữ liệu của nhánh đã mở trong Changes hoặc có event (không polling thêm); chưa có mục menu rail riêng (menu "Xem thay đổi" đã dẫn tới Changes có chip PR / worktree).
- Event `ccm:gh-event` (`ci.done`) forward qua `vm/channels.rs`; `vm/ci_board.rs` (`CiDone`, `apply_event`) bỏ payload thiếu `root` / `branch` hoặc state lạ, so path đã chuẩn hoá dấu phân cách. Rail (`features/rail/ci_chip.rs::follow`) ghi board ngay (timeout / neutral gỡ chip), panel (`view_ops.rs::follow`) đổi state + tải lại run khi trùng repo, nhánh, sha. Win không tạo toast (core đã toast). Test `tests/s1_events_share.rs`.
- Review R1: core `gh-pr create` giờ confirm kind `ghCreate` (host-core `text/preview.rs`), `deleteBranch` tự kiểm (`pulls::deletable_head`: không default branch, không có PR open, có PR đóng cùng repo); `find` nhận `closed: true` (`find_closed_pr`) để nút Xoá nhánh hiện với PR đóng ngoài app (`GitRemoteView::closed`). `vm/ci_board.rs` chỉ giữ dữ liệu, chip vẽ ở `features/rail/ci_chip.rs` (icon + nhãn ngắn); đổi nhánh thì `unwatch` nhánh cũ. Log CI mỗi dòng truncate.
- Chip nhánh linked worktree: `ci_board::chip_state` tra theo thư mục worktree (`WorktreeTable`), fallback thư mục project. `repo_path` bỏ hoa thường trên Windows. `load_ci` có `ci_seq`, reply `status` cũ bị bỏ.
