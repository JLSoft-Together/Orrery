# WIN-SPLIT6: diff 2 cột + menu Options trong Changes (Win)

Trạng thái: PARTIAL. CHƯA COMPILE, CHƯA CHẠY TEST (cấm build, ổ cứng gần đầy). Đã chạy: `rustfmt --check` (parse sạch mọi file đụng tới; chỉ lệch định dạng cỡ dòng, file có sẵn cũng lệch) và `node scripts/native-arch-check.mjs` (không vi phạm mới; còn `generated.rs` 4122 dòng có sẵn).

## Đã đổi
- Mới `ui/kit/split_diff.rs` (+ `split_diff/tests.rs`): `SplitScroll` (2 `UniformListScrollHandle`, đồng bộ cuộn), `plan_sync` / `sync_target` thuần, `frag_at`, `revert_slot`, `revert_block_at`, `side_marks` (word marks cho từng hàng 2 bên), `connector_points` (lấy mẫu bezier giống `connector_path`), `gutter` (canvas vẽ connector bằng `PathBuilder`), `split_row` (hàng Line / Note / Fold / Gap / Pad, tô block hiện tại). Export trong `ui/kit/mod.rs`. `diff_model::byte_marks` thành `pub(super)`.
- Mới `features/changes/model_opts.rs` (+ tests): `OptAction`, `option_rows`, `apply_option`, `needs_refetch` / `needs_rebuild`, `move_focus`, `ChangesState::{locked, expand_split, neighbor_file, step_change}`, `StepResult`.
- Mới `features/changes/opts.rs`: đọc / lưu `DiffOpts` qua prefs, `set_opts` (đổi cờ git thì tải lại, đổi khác thì `rebuild` ở `background_spawn` từ text đã có), `set_layout`, `run_option`, `step_block` (F7, cảnh báo qua block cuối), `step_file`, `reveal_current`, `open_source_now`, phím F4 / Left / Right / menu Options (lên xuống, Enter, Space). `set_open_source(fn)` để main nối "Open source".
- Mới `render_split.rs` (2 `uniform_list` + gutter + tiêu đề HEAD / Working tree), `render_opts.rs` (segmented Inline / Split, nút Options, popup có backdrop bấm ngoài đóng, dòng báo hint / "N imports hidden" / khoá whitespace).
- `model.rs`: `DiffBuild` chuyển sang `model_inline.rs` (re-export, tránh vượt 300 dòng); thêm `opts`, `split`, `split_marks`, `hidden_imports`; `ChangesState` thêm `opts`, `expanded_split`, `edge`, `jump`; `Note::Hint`; `EdgeJump`; `can_apply_hunks` khoá khi whitespace khác none.
- `model_inline.rs`: `build_diff_opts`, `inline_opts(&DiffOpts)`, `Imports` qua `core_vm::git_view::hide_import_changes`, `build_split`.
- `view.rs`: field `split`, `shown`, `opt_ix`, `open_source`; `select` dùng `diff_side_ws`; `rebuild`, `await_build`; action `ToggleDiffOptions`; `Menu::Options`. `render.rs`, `render_diff.rs`, `render_inline.rs` (bỏ `step_block` cũ), `mod.rs`.
- `vm/git.rs`: `GitSource::diff_side_ws` (thân mặc định gọi `diff_side`), `whitespace_args`. `vm/git_process.rs`: `side_diff` nhận cờ, override `diff_side_ws`. `vm/prefs.rs`: `diff_opts: Option<String>` (sanitize qua `read_diff_opts`, giá trị lạ về mặc định, không làm hỏng cả prefs).
- `app/keymap.rs`: Ctrl+Shift+D trong context Changes (đè `WsSplitRight` của root trên Windows). i18n: root `keys.ToggleDiffOptions` (en + vi, test `shortcut_rows` cần), còn lại trong `i18n/p11/{en,vi}.json`.
- Test mới: `tests/diff_split.rs`; sửa `tests/diff_inline.rs` (F7 qua block cuối giờ báo rồi sang file kế, không còn vòng).

## Hai sửa theo yêu cầu thêm của main
1. `text_sel.rs`: nhấn chuột chỉ nhớ vị trí (`press`), `hold = 0`. Hàm thuần `edge_hold(y, top, height, moved)` với `EDGE_BAND = 3.0`: chỉ cuộn khi đã có di chuyển thật (`moved`) VÀ con trỏ ra ngoài vùng hoặc trong dải 3 px. Test `edge_hold_needs_real_movement_and_a_thin_band` (nhấn yên dòng đầu / cuối = 0, kéo ngang trong dòng đầu = 0, kéo ra ngoài = -1 / +1).
2. `view.rs` `await_build`: diff mới có cùng (file, side), cùng `text`, cùng `opts` với bản đang hiện thì giữ `tsel`, `ctx`, vị trí cuộn; khác thì `tsel.reset_swallowing()` (nếu đang kéo dở thì đặt cờ `handled` để bỏ qua click kế tiếp). Test: unit `reset_swallowing_only_arms_the_click_filter_mid_drag`; gpui `watcher_reload_keeps_the_text_selection_while_the_diff_is_identical` và `reload_with_a_different_diff_drops_the_text_selection`. Rủi ro: nếu sau reset giữa lúc kéo mà không có click tới (thả chuột ngoài hàng) thì 1 click sau đó bị nuốt.

## Tiêu chí (brief), 12 / 15
| Tiêu chí | Kết quả |
|---|---|
| Segmented Inline / Split, nhớ qua lần mở | Có (prefs `diff_opts`), CHƯA CHẠY |
| 2 danh sách ảo hoá + gutter canvas connector | Có, CHƯA NHÌN |
| Cuộn đồng bộ theo hàng giữa, chống vòng lặp | Có (`plan_sync` + cờ echo + ngưỡng 1 hàng); logic thuần có test; hành vi gpui CHƯA KIỂM |
| Align chèn filler | Có (`SplitOpts.align`) |
| Revert từng fragment qua `Confirm::RevertBlock` | Có nhưng nút nằm ở hàng đầu fragment trong pane (không trong gutter) |
| Options: Collapse + Context 3/5/10, Whitespace x5, Highlight x5, Align, Sync, lệnh prev/next change/file, Open source | Có; Open source chỉ chạy khi main gọi `set_open_source` |
| Ctrl+Shift+D, Esc, lên xuống, bấm ngoài đóng | Có, CHƯA CHẠY |
| "N imports hidden" | Có |
| Whitespace khác none khoá revert / stage hunk kèm lý do | Có |
| F7 / Shift+F7 + block hiện tại ở cả 2 kiểu | Có |
| Qua block cuối: lần 1 báo, lần 2 sang file kế | Có (cả lùi: file trước, block cuối) |
| Chọn chữ inline giữ nguyên | Có (kèm 2 sửa ở trên) |
| Chọn chữ trong Split bằng `diff_select` | KHÔNG LÀM: `diff_select` / `text_sel` gắn với `DiffItem` và `CodeScroll` của inline; cần model item riêng cho từng bên, hit-test theo pane, tự cuộn 2 bên. Để lại cho gói sau |
| Cờ whitespace vào `git diff` qua `GitSource` | Có (`diff_side_ws`, test repo tạm thật) |
| Hiệu năng: model split ở `background_spawn`, cuộn không dựng lại, chỉ vẽ hàng thấy | Có (build ở nền; `uniform_list`); số đo CHƯA ĐO |

## Chưa làm / lệch
- Split không wrap (bỏ qua pref wrap), hàng dài bị cắt, không cuộn ngang.
- Không có hàng ghi chú / click chọn hàng để comment trong Split (SPL-007 phần comment).
- Không đổi bên focus (SPL-005, Ctrl+Shift+Tab chỉ mac).
- Mode Imports: hàng inline không có `src` (không chọn hàng / ghi chú), vì chỉ số hunk lệch sau khi lọc.
- Highlight none tắt tint chỉ ở Split; inline giữ tint như cũ.
- Đồng bộ cuộn dùng `scroll_to_item(.., Center)` nên nhảy theo hàng, không theo pixel.
- Gutter cắt connector bằng `overflow_hidden` của khung chứa.

## Điểm nghi ngờ khi compile
- `ui/kit/split_diff.rs`: `canvas(...).absolute().size_full()`, `PathBuilder::fill().close()` (dạng như `chart.rs`), `UniformListScrollHandle.0.borrow().base_handle.{offset,bounds}` (dạng `code_editor.rs`), `scroll_to_item(ix, ScrollStrategy::Center | Top)`.
- `render_split.rs`: `uniform_list(..).track_scroll(&handle)` trong `cx.processor(|this, r: Range<usize>, _, cx| this.split_rows(..))` với `&mut self`; closure `head` nhận `&mut Context<Self>`; `kit::split_row((prefix, ix), ..)` id tuple.
- `render_opts.rs`: `div().absolute().inset_0().on_mouse_down(..)` trên `Div` không id; `el.opacity(0.45)` trên `Stateful<Div>`.
- `opts.rs:108` `open(&self.repo, &path, line, &mut **cx)` (`&mut Context` sang `&mut App`).
- `view.rs await_build`: closure `FnOnce` move `key` / `build`; `Arc<str> == Arc<str>`, `Option<DiffOpts> ==`.
- Giả định gpui: `ChangesView` re-render khi cuộn `uniform_list` (div scroll gọi `notify(current_view)`); nếu không, đồng bộ cuộn chỉ chạy lúc view render vì lý do khác. Thử tay đầu tiên: cuộn trái, xem phải đi theo.
- `ctrl-shift-d` trong context Changes phải thắng `WsSplitRight` của root: thử tay.
- Test gpui: `cx.new(..)` trên `VisualTestContext` (như `ui_round5`), `view.read_with(cx, |_, app| prefs_store::try_get(app)..)`.
- `model_opts/tests.rs`: `import_only` có coi `import os` -> `import sys` là chỉ import không (python), kỳ vọng ẩn 1 block.

Lệnh test sau khi được build: `cargo test --locked -j 6 --lib split_diff model_opts text_sel git::tests git_process prefs` rồi `cargo test --locked -j 6 --test diff_split --test diff_inline --test diff_select --test ui_round4 --test ui_round5 --test palette_win` (trong `apps/win`).

## Ngoài phạm vi (main làm)
- Nối "Open source" / F4: gọi `ChangesView::set_open_source(Rc<dyn Fn(&str /*repo*/, &str /*path*/, usize /*line*/, &mut App)>)` ở nơi dựng `ChangesView` (trong `app/`, cấm với gói này).
- `.code_index/win-git.md` + `win-kit.md`: `split_diff` (SplitScroll, plan_sync, side_marks, gutter, split_row), `model_opts`, `opts.rs`, `render_split`, `render_opts`, `GitSource::diff_side_ws`, `Prefs.diff_opts`; dòng `_meta.md`.
- core-vm: không đổi; nếu muốn chọn chữ Split cần hàm thuần tạo danh sách item mỗi bên (đề xuất).
- CHƯA NHÌN: không có ảnh dark + light của Split / Options.

## Commit đề xuất
feat(win): split diff view with synced scrolling, diff options menu, whitespace git flags and F7 file hop (WIN-SPLIT6)
