# ORCA-FIX12A: report

Trạng thái: DONE 3/4 mục (1, 2, 3). Mục 4 không làm, lý do bên dưới. Test xanh, ảnh đã tự xem. Clippy: xem mục Test.

## Đã đổi (`apps/win/`)

| File:dòng | Nội dung |
|---|---|
| `src/features/changes/compact.rs` (mới, 50) | `OpenDiffFn`, `set_compact` / `is_compact`; `pick_file` (gọn: đánh dấu hàng + `window.defer` gọi mở tab, không tải diff; đầy đủ: `select` như cũ); `shown_counts` (chỉ khi view đầy đủ, diff của file đang chọn đã tải xong, không lỗi); `settle_wanted` (chỉ view đầy đủ, khi `Phase::Ready`, lấy cờ file rồi `select`) |
| `src/features/changes/wanted.rs` (mới, 20) | Global `want_file` / `wanted_file` / `take_file` (repo + path, so bằng `same_path`), cùng kiểu `gitlog/wanted.rs` |
| `src/features/changes/view.rs:63, :130, :176` | trường `compact`; load xong ở chế độ gọn không tự chọn file đầu (không tải diff thừa) |
| `src/features/changes/render.rs:16, :49-55, :113-140, :262-268` | hàng file: icon theo đuôi `Icon::for_file`, `+a -r` (`row::counts_el`), dấu đã stage (`row::mark_el`), bấm hàng gọi `pick_file`; header gọn bỏ nút ẩn danh sách, Unstaged / Staged, tuỳ chọn diff, wrap, tóm tắt thành "N tệp"; thân gọn chỉ `side_panel_el` (danh sách + ghi chú + ô commit), không `resizable_split` / vùng diff; selector `changes` / `changes.compact` |
| `src/features/changes/row.rs` | `actions_shown(selected)` (bỏ `staged`: nút stage không còn là chỉ báo); `staged_mark` (Staged = chấm Done, Partial = chấm Waiting, có tooltip + aria); `line_counts` (bỏ phía 0, cả 2 bằng 0 thì không vẽ); `counts_el` chữ X2S, `+` màu Done, `-` màu Error như `DiffLineCounts` của Orca; `mark_el` ô rộng cố định để cột chữ trạng thái thẳng hàng. 3 unit test |
| `src/features/gitlog/compact.rs` (mới, 71) | `OpenCommitFn`, `set_compact` / `is_compact`, `pick_commit` (gọn: đánh dấu hàng + mở tab; đầy đủ: `select_index` + focus như cũ), `settle_wanted` (chuyển khối `wants_push` cũ từ render vào đây, thêm cờ commit; view gọn bỏ qua cả 2), `open_wanted_commit` (dùng `LogState::reveal` + `check_reveal` có sẵn: tự bỏ lọc, tải thêm trang, báo "chưa tải" nếu không thấy), `short_hash`. 1 unit test |
| `src/features/gitlog/wanted.rs` | thêm `want_commit` / `wants_commit` / `take_commit` |
| `src/features/gitlog/view.rs:59, :126, :184` | trường `compact`; view gọn bỏ `LogCmd::Commit` (core-vm tự chọn commit đầu khi tải trang, nếu không chặn thì sidebar tải chi tiết + diff file đầu) |
| `src/features/gitlog/render.rs:81, :236-246, :295, :309-330` | hàng commit gọi `pick_commit`; `compact_body` chỉ bảng commit (graph + list) có focus + phím; không thanh lọc, không cột refs, không chi tiết; selector `gitlog` / `gitlog.compact` |
| `src/features/gitlog/push.rs:58` | `open_wanted_push` từ chối khi gọn (cùng dòng, không thêm dòng) |
| `src/features/workspace/side_view.rs:21, :30, :76-89, :139-146` | `AdoptFn` + `set_adopt` / `has_adopt`: view mới tạo trong sidebar được đưa qua hook trước lần vẽ đầu; `view(tab)` trả view cache của project hiện tại (cho test) |
| `src/app/root_side.rs` | `adopt` (downcast `ChangesView` / `LogView`, gắn cờ gọn + callback); `open_changes_at` (đặt cờ file, mở `ToolTab::Changes` bằng `open_tool` cũ); `open_commit_at` (đặt cờ commit, `open_log` cũ); `side_right_slot` cài hook 1 lần |
| `src/ui/icons.rs` | `Icon::for_file(path)` (lấy đoạn cuối của path rồi xét đuôi) + 1 unit test. Không thêm biến thể / svg |
| `i18n/en.json`, `vi.json` | `changes.mark.staged`, `changes.mark.partial` |
| `tests/side_compact_fix12a.rs` (mới, 129) | 4 test (dưới) |

Không có view thứ 2: cùng `ChangesView` / `LogView`, chỉ thêm cờ `compact` (Option callback). Sidebar không import feature changes / gitlog; nối ở tầng app (`root_side.rs`).

## Test số thật (trong `apps/win`)

| Lệnh | Kết quả |
|---|---|
| `bash ../../.jin/logs/wc.sh f12a-lib1 test --locked -j 2 --lib -- features::changes::row features::gitlog::compact ui::icons side_right` | exit 0, 10 đạt |
| `... wc.sh f12a-t4 test --locked -j 2 --no-fail-fast --test side_compact_fix12a --test side_right_fix11a --test fix11b_rows --test git_log --test gitlog_refs` | exit 0, 5 bộ, 63 đạt |
| `... wc.sh f12a-t5 test --locked -j 2 --no-fail-fast --lib --test changes_git8_flow --test changes_git8_write --test changes_safety --test ui_round4 --test ui_round5 --test diff_orca --test diff_orca_rows --test orca_parity --test i18n_keys --test diff_split --test diff_inline --test diff_select` | 12 bộ test xanh (85 đạt); `--lib` 1143 đạt, 1 đỏ `features::files::md_inline::tests::shown_upper_keeps_every_byte_offset` (file gói FIX12C đang sửa, không đụng) |
| `... wc.sh f12a-clip3 clippy --locked -j 2 --all-targets -- -D warnings` (chạy 3 lần, lần 2 sau khi chờ 2 phút) | exit 1, chỉ 1 lỗi `mistyped literal suffix` ở `src/ui/kit/editor_scrollbar.rs:44:70` (file gói FIX12C, không đụng); không lỗi / cảnh báo nào ở file của gói. Lib dừng ở lỗi đó nên target test (`side_compact_fix12a.rs`) chưa được clippy lượt này, main cần chạy lại sau khi FIX12C sửa |

Test mới `side_compact_fix12a.rs`:
1. Changes trong sidebar: `is_compact`, danh sách lấp hết thân sidebar, không có `chg-side-u`, không tự chọn / tải diff; bấm `chg-file-1` thì tab đang mở là `ToolTab::Changes{orrery}`, view tab đầy đủ, chọn đúng file và đã tải diff, sidebar đánh dấu file đó và vẫn không có diff.
2. Git log trong sidebar: `is_compact`, hàng đầu nằm ngay dưới header (<= 48, có thanh lọc thì > 80), không tải chi tiết lúc đầu; bấm `log-row-1`: sidebar đánh dấu, vẫn không chi tiết; tab `ToolTab::Log{orrery}` đầy đủ, chọn đúng commit và có chi tiết của commit đó.
3. `want_push` (FIX11A #5): trong cùng 1 update chuyển sidebar sang tab Log (chưa có view) rồi `open_log_push`: view sidebar gọn không có form push, tab mới có form push, cờ đã dùng hết.
4. Hàng Changes (tab đầy đủ): `chg-counts-0` có, nằm phải tên và trước ô nút; `chg-counts-1` không có (không dữ liệu); `chg-staged-{i}` có đúng với file `staged` trong dữ liệu mẫu.

Bỏ dòng sửa thì đỏ: test 1, 2 dựa vào selector / API chỉ có sau sửa (`changes.compact`, `is_compact`, `gitlog.compact`) và hành vi mở tab; bỏ `LogCmd::Commit` filter thì test 2 đỏ (đã gặp thật trong lúc làm: `commit_info()` có giá trị). Test 3 phụ thuộc thứ tự vẽ nên bản cũ có thể đỏ hoặc xanh tuỳ lượt reply; giờ thì chắc chắn. Không đổi tạm code về bản cũ để đo (theo luật).

## Ảnh

`D:\work\web\claude-code-monitor\.jin\shots-fix12a\`: `win-side-right`, `win-side-right-log`, `win-changes-stash`, mỗi cảnh neutral-dark + neutral-light, vi, 1280 (6 ảnh, 0 lỗi; lệnh: `cargo test --locked -j 2 --features qa-shot --test scene_shots -- --ignored`, `ORRERY_SCENES_ONLY` phải ghi tên đầy đủ `<cảnh>--<theme>--vi--1280`). Đã xem: side-right dark, side-right-log light, changes-stash light.

- Changes gọn: header 1 dòng (project, nhánh, "5 file", stash, tải lại), danh sách lấp hết chiều cao, ô commit dưới cùng, không còn vùng diff bị cắt. Icon theo loại (rows.rs code, notes.md text), chấm xanh trước chữ A ở file đã stage, nút stage / discard ẩn khi không rê / chọn.
- Git log gọn: header + graph cung + danh sách commit, không thanh lọc, không cột refs, không chi tiết.
- Tab Changes đầy đủ (stash): hàng đang chọn có `+5 -2` (xanh / đỏ, chữ nhỏ) trước chữ M, chấm stage ở worktrees.rs, các hàng khác không có số.

## Còn lại / lệch

- **Mục 4 (đầu sidebar ngang titlebar) không làm.** Phải đổi `app/root_view.rs` (sidebar thành cột cao hết cửa sổ, nằm ngoài hàng dưới titlebar) và `app/titlebar.rs` (dải tab / vùng kéo không chạy qua phía trên sidebar, nút cửa sổ dời vào đầu sidebar). Cả 2 file ngoài phạm vi gói; vùng kéo + snap của titlebar (`occlude`, hit test caption) do `titlebar.rs` quản, đổi ở đây có rủi ro phá kéo cửa sổ / Aero Snap mà không có test bounds cho caption. Đề xuất gói riêng cho `root_view` + `titlebar`.
- `+a -r`: core chưa có numstat cho Changes (`GitFileChange` không có số dòng, `GitSource` không có hàm numstat; `core-desk/preview/changes.rs::parse_numstat` chỉ dùng cho kênh preview). Theo brief không bịa số: chỉ hàng đang chọn trong view đầy đủ có số (từ diff đã tải của mặt đang xem); sidebar gọn không có số. Muốn đủ mọi hàng như Orca cần thêm `GitSource::numstat` ở `vm/git*` (ngoài phạm vi).
- `Icon::for_file` lặp lại logic của `features/files/kind.rs::file_icon` (module `kind` private, feature khác, ngoài phạm vi). Đề xuất: `kind.rs::file_icon` gọi `Icon::for_file` (gói FIX12C / main), xoá bản trong files.
- Chấm đã stage thay nút stage làm chỉ báo; nút stage / discard chỉ hiện khi rê chuột, hàng đang chọn hoặc focus bàn phím. Orca tách khu Staged riêng, mình chưa tách.
- Git log gọn vẫn đánh dấu commit đầu do core-vm tự chọn khi tải trang (chỉ đánh dấu, không tải chi tiết).
- Hook `set_adopt` cài lười trong `side_right_slot` (mỗi frame kiểm `has_adopt`, rẻ) vì chỗ tạo `SideRightView` ở `app/root.rs` ngoài phạm vi.

## Ngoài phạm vi

- Lỗi test lib `features::files::md_inline` (FIX12C).
- Mục 4 cần `app/root_view.rs`, `app/titlebar.rs`.

## Đề xuất `.code_index`

- `win-workspace.md`, dòng sidebar phải thêm: "Changes / Git log trong sidebar ở chế độ gọn (`compact`): chỉ danh sách file / bảng commit, bấm mở `ToolTab` qua `Root::open_changes_at` / `open_commit_at` + cờ global (`changes::wanted`, `gitlog::wanted::want_commit`); view gọn không lấy cờ push / file / commit | `apps/win/src/app/root_side.rs::adopt`, `features/workspace/side_view.rs::set_adopt`, `features/changes/compact.rs`, `features/gitlog/compact.rs`; test `side_compact_fix12a.rs`".
- `win-git.md`: "Hàng Changes: icon `Icon::for_file`, `+a -r` chỉ khi có diff đã tải (`row::line_counts`), chấm đã stage (`row::staged_mark`), nút chỉ hiện khi rê / chọn / focus (`row::actions_shown`). LogView gọn bỏ `LogCmd::Commit`".
- `_meta.md`: "FIX12A 18/12: sidebar phải chế độ gọn cho Changes / Git log, cờ push không bị sidebar lấy, hàng Changes theo Orca (icon đuôi, +a -r, chấm stage)".

## Commit message đề xuất

feat(win): compact Changes and Git log in the right sidebar opening diffs and commits as tool tabs, push request kept for the log tab, Orca file rows with type icons, line counts and staged mark

## File đã sửa

- `apps/win/src/features/changes/{compact.rs (mới), wanted.rs (mới), mod.rs, view.rs, render.rs, row.rs}`
- `apps/win/src/features/gitlog/{compact.rs (mới), wanted.rs, mod.rs, view.rs, render.rs, push.rs}`
- `apps/win/src/features/workspace/side_view.rs`
- `apps/win/src/app/root_side.rs`
- `apps/win/src/ui/icons.rs`
- `apps/win/i18n/{en,vi}.json`
- `apps/win/tests/side_compact_fix12a.rs` (mới)
- `.planning/native-ui/wp/ORCA-FIX12A.md` (Nhật ký)
