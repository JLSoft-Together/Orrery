# WIN-GIT8: hộp commit, stash, merge dở, conflict trong Changes (Win)

Trạng thái: PARTIAL. CHƯA COMPILE, CHƯA CHẠY TEST, CHƯA NHÌN. Đã chạy: `rustfmt --check` (parse sạch, không soát lệch định dạng), `native-arch-check` (không vi phạm mới), script so key i18n của `features/changes` + `git_flow.rs` (đủ en + vi). Vài hành vi git thử tay trên repo tạm: `[ab].txt` khớp glob, `restore` file unmerged bị git từ chối, amend giữa merge bị git từ chối.

## Đã đổi
- `host-core/src/git_ops.rs` (mới, có test): lớp mỏng trên core-desk cho head_unpushed, merge state, abort, stash push, Recycle Bin, đọc / ghi text.
- `vm/git_flow.rs` (kiểu + hàm thuần), `vm/git_guard.rs` (bản đã thấy: index, file, cây), `vm/git_host.rs`, `vm/git_host_off.rs`.
- `vm/git.rs`: `GitError::{Blocked, Stash}`, method mới; chữ ký `commit` và `discard` đổi. `vm/git_process.rs`: huỷ được, kill cả cây process (`taskkill /T`), stdin ghi ở thread riêng, commit timeout 180s (trước 60s). `vm/git_write.rs`, `vm/git_sample.rs`.
- `features/changes`: mới `flow`, `commit`, `conflict`, `render_flow`, `render_conflict`; sửa actions, secret, view, model, model_inline, opts, render, render_diff, comments, tones. i18n `p11`.
- Một đường cho mỗi lệnh: commit / stage / discard file đã track ở `git_write`; stash / abort / merge state / ghi file conflict ở core-desk.

## Chống áp lên nội dung khác thứ đang thấy
- Commit, amend: so HEAD, branch, và blob trong index với lúc nạp danh sách; lệch thì từ chối, nạp lại. HEAD đổi thì tự bỏ tick Amend.
- Discard file: so nội dung + mtime + index với lúc mở hộp. File trên 64 MB chỉ so size + mtime.
- Abort, stash: so index, danh sách file, size + mtime từng file, loại merge.
- Conflict: so nội dung + mtime trước khi ghi; nút giữ số bản của khối đang hiện.
- Giới hạn: kiểm rồi mới chạy git, nên còn khe rất ngắn giữa 2 bước, git không có lệnh gộp.

## 3 lỗi có sẵn, đã sửa, có test tái hiện (chưa chạy)
1. Thiếu `GIT_LITERAL_PATHSPECS=1`: discard `[ab].txt` xoá cả `b.txt`.
2. SecretGuard coi diff lỗi là sạch. Giờ dừng commit, cả khi diff bị cắt ở 8 MB.
3. Stage / unstage all và toggle đụng file conflict.

## Tiêu chí
| Tiêu chí | Kết quả |
|---|---|
| CMT-001 ô nhiều dòng, nháp theo repo | Chỉ đọc code. Placeholder không có tên branch; ô tự cao max 6 dòng, không kéo |
| CMT-002 nút + số file | Có test (unit `flow.rs`) |
| CMT-003 Ctrl+Enter | Chỉ đọc code |
| CMT-004 Amend khi HEAD chưa push, kiểm lại trước khi chạy | Có test phần bỏ tick khi HEAD đổi; phần chạy git chỉ đọc code |
| CMT-005 Cancel | Chỉ đọc code |
| CMT-006 kết quả, lỗi giữ nháp | Có test cho lỗi SecretGuard; lỗi khác chỉ đọc code |
| SecretGuard trước commit, kể cả amend | Có test commit; amend chỉ đọc code, chỉ quét phần đã stage như web |
| STS-001 dialog stash | Chỉ đọc code |
| STS-003 lỗi theo code | Chỉ đọc code |
| CHG-014 discard có lý do, preview 12 dòng | Có test preview. File untracked giờ vào Recycle Bin, thay `git clean` |
| CHG-016 trạng thái, Open Log | Chỉ đọc code |
| CHG-017 banner + Abort | Chỉ đọc code. Squash không có Abort vì cần `git reset` |
| CNF-001, 002, 006 thẻ, 2 / 3 cột, lỗi | Chỉ đọc code. Hiện max 40 khối, 200 dòng mỗi bên, có ghi số còn lại |
| CNF-003 take, CRLF, mtime | Có test hàm thuần và host-core; qua view chưa có. File lẫn CRLF / LF bị từ chối |
| CNF-004 Edit | Chỉ đọc code |
| CNF-005 Mark resolved | Chỉ đọc code |
| Test repo tạm: commit / amend / cancel / stash / abort / conflict qua view | CHƯA LÀM (mới có commit, discard cơ bản trong `git_write.rs` và 4 test ở `changes_safety.rs`) |

## Điểm nghi ngờ khi compile
- `git_guard.rs`: closure `refused` dùng cho nhiều lỗi io; hash tuple tham chiếu.
- `git_write.rs::commit_seen`: `Some(cancel.as_ref())` từ `&Arc<AtomicBool>`.
- `view.rs`: kiểu closure `cx.subscribe(&commit_input, ..)`; `commit.rs`: `default_global` qua `&mut Context`.
- `conflict.rs`: mượn `v.state` trong `fill_guard` và `take`; `&local_offset_min` thành `&dyn Zone`.
- `render.rs::confirm_layer`: `[Vec, Vec].concat().join`; `.tooltip` trên `kit::checkbox`.
- Lệnh: `cargo test --locked -j 6 --lib` và `cargo test --locked -j 6 --test changes_safety --test ui_round4 --test ui_round5 --test diff_split --test diff_inline --test diff_select --test arch` trong `apps/win`; `cargo test --locked -j 4 -p host-core git_ops` trong `apps/core`.
- Một test trong `changes_safety` đưa 1 file tạm vào Recycle Bin thật.

## Ngoài phạm vi (main làm)
- Nối `ChangesView::set_open_log(Rc<dyn Fn(&str, &mut App)>)` trong `app/tools.rs`; hàm nên spawn như `open_source`. Chưa nối thì nút không hiện.
- core-desk `preview/exec.rs`: khi huỷ chỉ kill process git, không kill cây dù `kill_tree = true`; app Tauri có thể phải chờ hook xong mới trả về (đọc code, chưa thử). Win không dùng đường này.
- core-vm `merge.rs::marker_lines`: làm mất nhãn sau `|||||||` của khối chưa giải.
- `.code_index/win-git.md`: thêm git_flow, git_guard, git_host, flow, commit, conflict; bỏ `clean -f`.

## Commit đề xuất
feat(win): commit box with drafts, amend and cancel, stash dialog, merge banner and conflict view, writes checked against what was shown (WIN-GIT8)
