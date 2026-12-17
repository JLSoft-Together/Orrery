# WIN-FIX16: sửa lỗi gói bấm thử TRY13 tìm ra
Nguồn: `WIN-TRY13-report.md` (cách tái hiện).
1. MED: màn Changes không tự nạp lại khi git đổi từ ngoài (`git add`, `git merge` ra conflict, tạo file mới). Tìm nguyên nhân THẬT trước (watcher không bắn, sự kiện bị lọc, so đường dẫn lệch, hay view bỏ qua), chứng minh bằng test trên core thật + repo git tạm, rồi mới sửa. Gom sự kiện, không poll dày; màn không hiện thì không nạp.
2. Hộp xác nhận native (xoá nhánh, drop stash, cho phép thư mục) phải theo ngôn ngữ UI đang chọn, kể cả đổi ngôn ngữ lúc app đang chạy và lần mở đầu chưa có `notify.json`.
3. Tab Staged trống mà file chưa có phần staged: hiện thông báo trống, không để trắng.
4. Ctrl+A trong ô nhập 1 dòng: kiểm bằng `simulate_keystrokes`; hỏng thì sửa, không hỏng thì ghi bằng chứng.
- Không làm: shell mở ở HOME thật (đúng thiết kế), breadcrumb theo `cd` trong cmd.exe.
- Phạm vi: `apps/win/src/features/changes/**`, `apps/win/src/vm/{watch,notify_sync,git_*}.rs`, `apps/win/src/ui/kit/input.rs`, phần watcher / locale hộp thoại ở core nếu nguyên nhân nằm đó (báo trong report), test mới `tests/fix_1216.rs`. Cấm: `ui/{theme,tokens,fonts}*`, `ui-base/**`, `features/files/**`, `ui/kit/{code*,markdown}*`, `core-desk/src/preview/{secrets*,ipc_guard*,commit.rs}`, `host-core/src/remote/**`.
- Model: sonnet. Report: `WIN-FIX16-report.md`.

## Nhật ký
- Mục 1 xong: nguyên nhân thật là `WatchHandle._guard` (notify watcher) bị drop ngay vì closure `cx.spawn` chỉ bắt field `h.ticks` (capture rời), watcher chết; sửa bằng `WatchHandle::tick()` (changes + gitlog view). Test đỏ trước: `view::an_external_git_change_reloads_the_open_view` (refreshes 0).
- Mục 2 xong: core mặc định locale vi vì UI không bao giờ báo; `CoreSource::with_locale` lúc boot + `notify_sync::push_locale` khi đổi. Test `fix_1216_core` (3 test).
- Mục 3 xong: `empty_keys` chọn thông báo noStaged / noUnstaged (en + vi); test `the_staged_tab_...`.
- Mục 4 xong: ô nhập chưa có chọn hết; thêm Ctrl+A (chọn hết, gõ thay thế, Backspace/Delete xoá, mũi tên bỏ chọn, Ctrl+C copy); test `ctrl_a_selects_...`.
