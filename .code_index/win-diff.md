# win-diff: chọn chữ, diff 2 cột, Review trong ChangesPane

Phần diff của `win-git.md`.

## Chọn chữ trong diff (WIN-DIFFSEL)

| File | Vai trò |
|---|---|
| `apps/win/src/ui/kit/diff_select.rs::DiffSel` | Đoạn chọn theo ký tự: `TextPos` (item + byte cột), chỉ trên hàng `DiffItem::Row` |
| `apps/win/src/ui/kit/diff_select.rs::boundaries` | Ranh giới grapheme tự viết (dấu tiếng Việt NFD, emoji ZWJ, cờ) |
| `apps/win/src/ui/kit/diff_select.rs::selection_text` | Chuỗi copy, bỏ gap, fold, ghi chú |
| `apps/win/src/ui/kit/diff_select.rs::step_head` | Di chuyển đầu chọn; `edge_rows` tính số hàng tự cuộn |
| `apps/win/src/ui/kit/diffview.rs::col_at_x` | Cột từ toạ độ x (shape một dòng) |
| `apps/win/src/features/changes/sel_state.rs::TextSel` | Trạng thái kéo, bấm đúp (từ), bấm ba (dòng), Shift+bấm |
| `apps/win/src/features/changes/sel_state.rs::plan_press` | Quyết định Grow, Line, Word hoặc Caret |

- Click thường (không kéo) vẫn chạy `click_item`: ghi chú, revert, F7 giữ nguyên.
- Ctrl+C và Ctrl+A chỉ khi diff có focus. Ctrl+C chỉ copy chữ, không copy số dòng hay +/-.
- Reload ra nội dung giống hệt thì giữ chọn; đổi file thì xoá.
- Chế độ wrap (inline và 2 cột): chọn theo cả hàng, chưa hit-test theo ký tự.
- Hàng `\ No newline at end of file` không vào chuỗi copy.

## Diff 2 cột wrap, ghi chú, Review (WIN-S2)

| File | Vai trò |
|---|---|
| `apps/win/src/ui/kit/split_pairs.rs::pair_rows` | Ghép hàng trái / phải theo fragment; `pair_of` đổi hàng 1 cột sang hàng ghép |
| `apps/win/src/features/changes/render_split_wrap.rs::SplitWrap` | Wrap: 1 `list` hàng ghép, cao = max 2 cột; cache theo `Arc` của split model |
| `apps/win/src/features/changes/model_inline.rs::split_sources` | Hàng split -> index `diff.rows` cho ghi chú |
| `apps/win/src/features/changes/model.rs::select_side_row` | `sel_side`: ghi chú chỉ lấy dòng của cột đã bấm; đổi layout thì bỏ |
| `apps/win/src/features/changes/review.rs::review_block` | Nút Review: chỉ tắt khi không có thay đổi; thiếu `codex` thì tooltip cảnh báo |

- Wrap bỏ đường nối gutter và cuộn đồng bộ (1 danh sách), gutter tô màu theo fragment; option `align`, `sync` bị khoá (`model_opts.rs::lock_wrapped`).
- `DiffComment.side`: trái dùng số dòng cũ và so stale với dòng cũ (prompt ghi rõ), phải so dòng mới, không có thì so toàn bộ.
- `CodeScroll::scroll_to` dùng `ListState::scroll_to`: `scroll_to_reveal_item` tính item chưa đo cao 0 nên không nhảy xa được.
- Tìm `codex` trong PATH chỉ trên Windows; mac dev chạy qua login shell nên coi là có.
- Review chỉ chạy khi chủ nhân bấm (ngoại lệ 9), cwd = `ChangesView::repo`.
