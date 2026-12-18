# G5-KEYS report

## 14 id trong NO_OP

| id | Kết quả | Ghi chú |
|---|---|---|
| wsSplitDown | NO_OP | Layout chỉ có nhóm cạnh nhau (MAX_GROUPS 4), chưa có split dọc. Cần đổi Layout sang cây, ngoài scope |
| wsShareMode | NO_OP | G13 |
| wsRecent | Done | Mở quick open (query rỗng đầu list là file gần đây) |
| wsOutline | NO_OP | Chưa có LSP / outline (G10) |
| wsUsages | NO_OP | Chưa có LSP (G10) |
| wsBookmark | NO_OP | Cần caret editor + kho bookmark + picker (G10) |
| wsNavBack | Done | Trail (`core_vm::nav`) ghi mỗi lần `open_file`; Ctrl+Alt+Trái |
| wsNavForward | Done | Ctrl+Alt+Phải |
| wsJumpSource | Done | Tab Changes đang active -> `ChangesView::open_source_now`; không có thì toast `keys.needChanges` |
| wsShowDiff | Done | Tab Files đang mở file -> `open_changes_at(root, rel path)`; không có thì toast `keys.needFile` |
| wsNotes | Done | Mở / tắt `NotesSheet` của cwd tab đang active (toggle) |
| wsGroupAdd | Done | Thêm nhóm shell ở cuối (cwd tab hiện tại); đủ max thì toast `keys.groupMax` |
| wsAccountNext | NO_OP | Pane đang chạy chưa đổi được account (G6 / G13) |
| wsDropTerm | NO_OP | Chưa có terminal thả xuống |

NO_OP còn 7 id: bấm phím thì toast `keys.notYet` (không còn im lặng); trang Shortcuts hiện tag "Chưa có" ở hàng đó.

## Đã đổi

- `app/keymap.rs`: bindings của Orrery gắn META `0x0EEE`; `install(cx)` (thay `bind_keys` mặc định trong `main_win.rs`), `reinstall(cx)` (giữ binding của kit, thay binding Orrery, `refresh_windows`), `stored(cx)`, `conflict_label` (core `find_conflict` + chord legacy), `shortcut_rows_for(&Bindings)`; `ShortcutRow` thêm `id`, `changed`, `missing`.
- `app/keymap_cmd.rs`: `NO_OP` 14 -> 7, thêm Handler `Notes`, `JumpSource`, `ShowDiff`, `GroupAdd`, `Nav(i32)`; Noop toast.
- `app/root_keys.rs` (mới): `not_yet`, `notes_here`, `jump_source`, `show_diff_here`, `group_add`, `nav_trail`, `rel_path`.
- `features/workspace`: `trail.rs` (mới: trail + `nav_step`, `active_location`), `grow.rs` (mới: `Layout::add_group`, `WorkspaceView::add_group`), `open_file` = `record_spot` + `reveal_file`, `ToolPanes::location` (default None, `AppToolPanes` đọc FilesView).
- `features/settings`: `keys_edit.rs` (`KeyHost`, ghi phím bằng `CaptureModel`, lưu prefs, reset từng hàng / tất cả), `keys_view.rs` (trang Shortcuts: click chord để ghi, `KeyCapture` + báo trùng / bị chặn inline, nút reset hàng `set-key-reset-N`, nút "Khôi phục tất cả" `set-keys-reset-all`, tag "Chưa có"). Selector `set-key-N`, hàng 44px giữ nguyên. Esc: huỷ ghi 1 lần, Esc lần sau thoát Settings.
- `app/settings_win.rs`: `shortcut_items_for`, `key_host()`.
- `vm/prefs.rs`: thêm `ccm.shortcuts: Option<String>` (sanitize qua `Bindings::load`), key cũ không đổi.
- i18n: `apps/win/i18n/g5/{en,vi}.json` (18 key `keys.*`), đăng ký trong `ui/i18n.rs`.
- Scene: `win-keys-page`, `win-keys-record` (`tests/scene_support/g5.rs`, `scenes.json`).

## Test số thật

- `--test keys_g5`: 11 pass (ctrl-alt-g thêm nhóm tới max + toast; ctrl-alt-n toggle notes; alt-shift-e mở quick open; nav trái / phải qua 3 file; nav không history + NO_OP toast; wsShowDiff khi chưa có file toast; hàng NO_OP có `missing`; ghi phím rebind áp dụng ngay, phím cũ mất, reset trả lại mặc định; phím trùng bị báo và không lưu; Esc huỷ ghi rồi Esc thoát Settings; reset all).
- `--test i18n_keys` 2 pass, `--test fix12c` 8 pass, `--lib keymap` 12 pass, `--lib trail` 4 pass, `--lib layout` 32 pass, `--lib prefs` 15 pass, `--lib root_keys` 2 pass.
- Ghi chú: `ctrl-d` / `ctrl-f12` thuộc chord terminal nên không bind khi terminal focus; test gọi `run_cmd` trực tiếp cho 2 id này.
- clippy `--all-targets -D warnings` và `native-arch-check.mjs`: xem tin nhắn cuối.

## Ảnh

`.jin/shots-g5/win-keys-page--orrery-dark--vi--1280.png` (nút Khôi phục tất cả, nút reset ở hàng đã đổi, tag "Chưa có" ở "Chia xuống"), `win-keys-record--orrery-dark--vi--1280.png` (ô ghi phím viền đỏ + "Đã dùng cho Ghi chú").

## Còn lại

- 7 id NO_OP đợi G10 / G13 / G6 và split dọc.
- Hàng dưới màn hình (uniform_list) cần scroll mới bấm được; chưa có scroll-to-row khi bắt đầu ghi.
- wsNotes trên pane không có cwd chỉ toast.

## Đề xuất `.code_index`

- `win-settings.md`: trang Shortcuts ghi phím (`keys_edit.rs`, `keys_view.rs`, `KeyHost`), prefs `ccm.shortcuts`.
- `win-shell.md`: `keymap::install/reinstall` (META 0x0EEE), `root_keys.rs`, NO_OP còn 7.
- `lookup-native-win.md`: `trail.rs` (nav back/forward), `grow.rs` (add_group).

## Commit message đề xuất

feat(win): real handlers for recent, notes, nav back/forward, jump source, show diff and group add; Shortcuts page records, validates and resets keys live

## File

`apps/win/src/app/{keymap,keymap_cmd,root_keys,mod,settings_win}.rs`, `window/main_win.rs`, `features/settings/{keys_edit,keys_view,mod,view,pages}.rs`, `features/workspace/{grow,trail,layout,view,tools,mod}.rs`, `app/tools.rs`, `vm/prefs.rs`, `ui/i18n.rs`, `i18n/g5/{en,vi}.json`, `tests/{keys_g5.rs,scene_support/g5.rs,scene_support/mod.rs}`, `apps/e2e-native/scenarios/shots/scenes.json`.
