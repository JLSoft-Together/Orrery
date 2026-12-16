# WIN-P7.4: Widget DiffView inline (Win, GPUI)

Trạng thái: PARTIAL (code + test xanh; thiếu ảnh, clippy chưa cài, chọn text mức ký tự chưa có, RAM chưa đo thật).

## Làm được
- Model thuần dùng chung (core-vm, phần diff): `core-vm/src/diff/inline.rs` = `inline_model(file, highlight, collapse, context, expanded)` cho ra item `Gap / Fold / Ctx / Add / Del / Note`, block + `first_in_block`, word marks theo cặp dòng del/add (words / chars / split, utf-16 như mac). Logic giống `ffi-swift/git_diff.rs::inline_model` nhưng nằm ở core-vm để Win dùng; ffi-swift CHƯA đổi sang gọi bản này (ngoài phạm vi) nên hiện có 2 bản, xem "Hot file cần thêm".
- Win kit:
  - `ui/kit/diff_model.rs`: `build_text / build` (marks đổi utf-16 sang byte, cắt `\r`, `hunk_bars` thêm Gap đầu), `DiffModel` (`rows`, `block_rows`, `scroll_target`, `copy_block`, `copy_all`), `step_block` (vòng), `fold_key`.
  - `ui/kit/diffview.rs`: `diff_row` (cột action cho nút revert ở hàng đầu block, tô block hiện tại bằng overlay accent + thanh trái, mark từ cặp dòng bằng màu token `diff_add / diff_del` mạnh hơn nền hàng), `fold_row`, `gap_row`, `revert_button`.
  - `ui/kit/code.rs`: thêm `LineExt { lead, mark_color }` + `code_line_ext` (code_line cũ gọi lại, không đổi hành vi).
  - `ui/kit/mod.rs`: đăng ký 2 module + re-export (đã ghi vào "Hot file").
- Changes dùng widget:
  - `model.rs` + `model_inline.rs`: `DiffBuild` có `inline`, `text` (Arc), `hunk_row`; mỗi hàng code map về `src` = chỉ số hàng `DiffRow` cũ (comment / chọn hàng / tô cú pháp giữ nguyên, test round4/5 không đổi). `current` block, `expanded` fold (reset khi đổi file, giữ khi refresh), `expand`, `step_block`, `focus_block`, `can_revert_blocks` (chỉ side Unstaged + patch áp được + không binary).
  - `render_inline.rs`: `item_row` (fold bấm để mở, gap kèm nhãn hunk + nút stage / unstage / discard hunk, hàng code), click hàng = focus block + chọn hàng, chuột phải = menu copy dòng / phần chọn / block / tất cả, `request_revert` -> hộp xác nhận (Confirm::RevertBlock, preview) -> `git apply -R` chỉ sau bấm xác nhận.
  - `render.rs`: F7 / Shift+F7 bước block (vòng, cuộn tới), Esc đóng menu, bấm ngoài đóng menu, `confirm_layer` thêm RevertBlock.
  - Diff không có hunk (binary, rename, mode) quay về danh sách hàng meta cũ (`meta_row`).
- i18n (`apps/win/i18n/p11/{en,vi}.json`): `diff.fold`, `diff.revert`, `diff.confirm.revert`, `diff.copy.line`, `diff.copy.selection`, `diff.copy.block`, `diff.copy.all`.

## File
- Mới: `apps/core/crates/core-vm/src/diff/inline.rs`, `apps/win/src/ui/kit/{diff_model,diffview}.rs`, `apps/win/src/features/changes/{render_inline,model_inline}.rs`, `apps/win/tests/diff_inline.rs`
- Sửa: `core-vm/src/diff/mod.rs` (mod + re-export), `ui/kit/{code,mod}.rs`, `features/changes/{model,view,actions,render,render_diff,mod}.rs`, `i18n/p11/{en,vi}.json`

## Tiêu chí (brief + SPEC P7.4)
| Tiêu chí | Kết quả |
|---|---|
| Hàng ảo hoá 20 000 dòng (DIF-008) | Đạt: `uniform_list` / `list` qua `code_view`; test GPUI dựng + render diff 20 000 dòng, fold, mở fold |
| Fold + nút "N lines" (DIF-006) | Đạt (core `fold_rows`, MIN_FOLD 3, mở từng đoạn, reset khi đổi file) |
| Gap giữa hunk + thanh hunk | Đạt (nút hunk chuyển từ hàng `@@` sang Gap) |
| Block current + F7 / Shift+F7 (DIF-003, 010) | Đạt: tô, bước vòng, cuộn tới (test `blocks_step_focus...`) |
| Nút revert block (DIF-002) | Đạt: chỉ ở hàng đầu block, chỉ side Unstaged, có hộp xác nhận, không tự áp |
| Word marks theo cặp dòng (DIF-004, 005) | Đạt (core `word_diff`, giới hạn 250 000 có sẵn) |
| Số 2 cột, +/-, nền add / del (DIF-002) | Đạt (code_line chung) |
| Cú pháp (DIF-007) | Đạt: dùng `tokenize` + `line_states` hiện có qua `src` |
| Chọn + copy (DIF-011) | MỘT PHẦN: chọn theo hàng (click, Shift+click) + copy qua menu chuột phải (dòng / phần chọn / block / tất cả). Chưa chọn theo ký tự, chưa Ctrl+C (phím nằm ở ô nhập ghi chú) |
| Hàng comment | Giữ nguyên cơ chế cũ (chọn hàng -> composer, thanh ghi chú dưới diff); chưa chèn hàng comment ngay dưới dòng như mac `below` |
| Dùng lại nhiều nơi (DIF-012) | Một phần: widget + model ở kit, mới Changes dùng; Log / Run chưa nối (ngoài WP) |
| Diff rỗng / binary / CRLF | Đạt (test: rỗng -> empty state, binary -> hàng meta, CRLF cắt `\r` và vẫn map đúng) |
| RAM phần Diff <= 5 MB | CHƯA ĐO. Ước tính theo kích thước struct: diff 20 000 dòng đổi gần hết ~ 8 MB (rows + patch cũ ~4 MB + inline + text ~4 MB); diff thường (fold) nhỏ hơn nhiều. Cần đo RSS thật |
| Snapshot `git.diff.inline`, ảnh dark + light | CHƯA NHÌN, xem dưới |

Tính được 9 / 13 dòng tiêu chí đạt hẳn, 2 một phần, 2 chưa (RAM, ảnh).

## Test
- `cargo test --locked -j 8` (apps/win): 692 lib pass + toàn bộ tests/ pass, TRỪ 2 lỗi có sẵn không liên quan: `ui_round3::file_link_opens_files_viewer_at_line` (path `\` vs `/` trên Windows) và `window_bounds::startup_options_restore_saved_bounds_only_when_asked` (file không đụng tới). `arch` (không comment, <= 400 dòng) pass.
- Mới: `tests/diff_inline.rs` 6 test (map item -> hàng cũ, rỗng / binary, CRLF, block step + revert chờ xác nhận + áp `apply Discard` sau xác nhận, side Staged không revert, 20 000 dòng load / fold / mở fold / render); `diff_model` 6 test, `diffview` 2 test, core-vm `inline` 3 test (`cargo test -p core-vm --lib inline` -> 3 pass).
- Thời gian debug: dựng model 20 000 dòng + mount + render < 0.1 s trong test.
- `cargo clippy`: KHÔNG chạy được, `cargo-clippy` chưa cài cho toolchain 1.100.1 trên máy này (`rustup component add clippy` chưa làm vì đụng toolchain). Build / test không có cảnh báo mới ở code của gói (chỉ cảnh báo có sẵn ở core-desk, host-core).

## Nhìn
CHƯA NHÌN. Snapshot native cần build QA `--profile qa --features "e2e qa-shot"` và adapter win chưa có lệnh `seed` nên không có cảnh Changes có dữ liệu (xem WIN-09.7); không chạy app thật để tránh đụng cổng 4317. Cần chủ nhân / main chụp dark + light vào `docs/qa/native/win/P7.4/` và duyệt (C32).

## Lệch / treo
- Chọn text mức ký tự + Ctrl+C: GPUI `StyledText` không có selection; cần spike (Q7-2) hoặc tự vẽ con trỏ.
- `[` `]` bước block (kịch bản `git-diff`) chưa gắn vì phím gõ vào ô ghi chú; F7 / Shift+F7 đã có.
- `expand` dựng lại model trên luồng UI (parse lại text); 20 000 dòng ~ vài ms, chưa đo trên diff 5 MB.
- Số hàng > 20 000: `parse_diff` cũ vẫn cắt ở `MAX_DIFF_ROWS`, hàng ngoài mốc hiện trong inline nhưng không chọn / comment được (src = None). DIF-009 too-large chưa làm.
- `model.rs` 371 dòng, `render_inline.rs` ~170 dòng (đều <= 400).

## Hot file cần thêm (không tự sửa)
- `.code_index/win.md` + `win-kit.md`: thêm `diff_model`, `diffview`, `LineExt`, `render_inline`, `model_inline`; `.code_index/_meta.md` 1 dòng. Chạy `node scripts/index-check.mjs`.
- `apps/mac/.../ffi-swift/src/git_diff.rs` (apps/core/crates/ffi-swift): đổi `inline_model` sang gọi `core_vm::diff::inline_model` để khỏi 2 bản (cần dịch DTO sang `i64 -1` / `u32`); không sửa vì là phía mac.
- `wp-status.json`, `PROGRESS.md`: main cập nhật.
- Đã sửa nhẹ 2 hot file dùng chung: `ui/kit/mod.rs` (2 `mod` + `pub use`), `core-vm/src/diff/mod.rs` (1 `pub mod` + 1 `pub use`).

## Commit message đề xuất
feat(win): inline DiffView widget with fold, gap, block revert, word marks and F7 block stepping (WP-08.P7.4)

## Vòng 1 review

Đã sửa:
- HIGH: `set_diff` áp lại `state.expanded` lên build mới (fold giữ mở sau refresh / stage hunk / reload); `set_side` xoá `expanded`. Test `expanded_folds_survive_reload_and_reset_on_side_change` (select lại, refresh, expand lần 2 không đổi, đổi side gập lại).
- MED1: `inline.rs` `put` gom index Del / Add 1 lượt (`kind_indices`), hết O(m^2).
- MED2: ffi-swift `git_diff.rs` gọi `core_vm::diff::{inline_model, word_marks}` rồi map DTO, xoá bản copy (`put`, `trimmed`, `whole`, `line_index`, `block_of`, `expanded_set`, `item`). `git_diff_split.rs` vẫn dùng `word_marks` (nay là adapter mỏng).
- MED3: `DiffBuild` cache `file: Arc<DiffFile>` + `base: Arc<InlineBase>` (blocks, marks, owner); `expand` chỉ gọi `inline_items` (core: tách `inline_base` / `inline_items`).
- MED4: `Confirm::RevertBlock` thêm `side`; `apply_revert` bỏ nếu khác path / side, `can_revert_blocks()` false, hoặc patch sinh lại từ diff hiện tại khác patch đã xác nhận. Test `revert_confirm_is_dropped_when_context_changes`.
- MED5: `selection_text` chỉ lấy hàng đang hiển thị (item inline có `src` trong vùng chọn).
- LOW: `revert_patch` None -> `Note::Key("changes.err.failed")` + notify; `ctx` xoá khi load diff xong và khi `expand_fold`; `model_inline` dùng bản parse cache; `byte_marks` 1 lượt (`partition_point`); sửa lint `single_range_in_vec_init` ở test.

Kết quả thật:
- `cargo test --locked -j 8 --no-fail-fast` (apps/win): toàn bộ pass (lib 693, `diff_inline` 8), trừ 2 lỗi có sẵn `ui_round3::file_link...` và `window_bounds::startup_options...`.
- core-vm `--lib diff`: 3 pass. ffi-swift `--lib -- --skip frame_stream`: 94 pass, 1 fail không liên quan (`shell::tests::launch_agent_cycle_in_temp_dir`, "exe path" lỗi môi trường Windows); `git_diff::tests::{inline_blocks_and_marks, fold_and_expand, block_patch_header}` và `git_diff_split` pass.
- Clippy `--all-targets -D warnings`: lần chạy đủ gần nhất chỉ còn 2 lỗi, 1 của gói (đã sửa) và 1 ở `features/inbox/nav.rs:223` (của agent khác). Lần chạy lại sau khi sửa bị chặn bởi `features/inbox` + `app/root_ops.rs` đang sửa dở (`InboxEvent::Close`, `window.focus`), nên chưa có lần clippy sạch toàn crate sau sửa cuối.
