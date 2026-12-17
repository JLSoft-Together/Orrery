# WIN-FIX16 report: DONE (4/4)

## Mục 1: Changes không tự nạp lại (MED)
- Nguyên nhân thật: `WatchHandle` giữ `_guard` (notify watcher). `cx.spawn(async move |..| h.ticks.recv()...)` chỉ bắt field `h.ticks` (capture rời field), nên `h` (cùng `_guard`) bị drop ngay khi closure `.map(|h| ...)` kết thúc, watcher chết, không bao giờ có tick. Không phải lọc sự kiện hay đường dẫn `\\?\`.
- Chứng minh: `the_watcher_ticks_for_every_external_git_change` (FsWatcher thật, repo tạm: file mới, `git add`, sửa file, merge conflict) XANH; `view::an_external_git_change_reloads_the_open_view` ĐỎ (refreshes 0 dù watcher thứ 2 trên cùng repo có tick); test `harness::a_foreground_task_wakes...` xanh loại trừ lỗi harness.
- Sửa: `WatchHandle::tick()` (`vm/watch.rs`), dùng trong `features/changes/view.rs` và `features/gitlog/view.rs` (Git Log có cùng lỗi, ngoài danh sách phạm vi, sửa 1 dòng).

## Mục 2: hộp xác nhận native theo ngôn ngữ UI
- Nguyên nhân: core mặc định locale `vi` (`HostCore::locale`), UI không bao giờ báo cho core.
- Sửa: `CoreSource::with_locale` (gọi `ccm:locale` ngay sau khi core tạo, trước khi boot; `window/core_boot.rs` truyền locale UI) + `notify_sync::push_locale` (đổi ngôn ngữ lúc chạy qua `prefs_store::update`).
- Test `tests/fix_1216_core.rs` (core thật có desk, thư mục tạm riêng, feed 127.0.0.1:9): `without_a_locale_the_core_keeps_its_vietnamese_default` chứng minh nguyên nhân; `the_first_dialog_of_an_english_profile_is_english`; `changing_the_language_while_running_changes_the_dialogs`. Chưa có bản "đỏ" của 2 test sau trên code cũ (sửa code trước khi chạy), bằng chứng đỏ là test thứ nhất.

## Mục 3: tab Staged trống
- `ChangesView::empty_keys` chọn thông báo "Nothing staged in this file" / "Nothing unstaged in this file" (en + vi, key `changes.noStaged.*`, `changes.noUnstaged.*`); khối có id `chg-nodiff`.
- Test `the_staged_tab_of_a_file_without_staged_changes_says_so` kiểm khoá chọn qua state. CHƯA NHÌN ảnh; `debug_bounds` không trả gì cho view trần trong harness nên không kiểm được hiển thị thật.

## Mục 4: Ctrl+A ô nhập 1 dòng
- Hỏng thật: `TextInput` chưa có chọn hết. Thêm `all` (Ctrl+A chọn hết, gõ thay thế, Backspace/Delete xoá, mũi tên/Home/End bỏ chọn, Ctrl+C copy, Ctrl+V thay, tô nền accent). Test `ctrl_a_selects_the_whole_line_and_typing_replaces_it` dùng `simulate_keystrokes` / `simulate_input`. Test này chạy sau khi đã sửa (chưa có bản đỏ).

## Test thật
- `--test fix_1216`: 5 pass. `--features host --test fix_1216_core`: 3 pass. `--lib vm::watch vm::notify_sync ui::i18n ui::kit::input`: 9 pass. `--test arch`: 5 pass (sau khi thêm key i18n). `clippy --all-targets --features host -- -D warnings`: sạch.

## Ngoài phạm vi (đã sửa)
- `apps/win/src/features/gitlog/view.rs` (1 dòng), `src/vm/core_source.rs`, `src/window/core_boot.rs`, `i18n/en.json`, `i18n/vi.json`. Không sửa gì ngoài `apps/win`.

## Index / commit
- `.code_index/win-git.md`: thêm "WatchHandle::tick() phải bắt cả handle (guard)", "core locale đồng bộ từ UI qua with_locale / push_locale". (main làm)
- Commit: `Fix Changes auto-reload (dropped file watcher), sync UI language to core dialogs, staged-tab empty notice and Ctrl+A in text input`
