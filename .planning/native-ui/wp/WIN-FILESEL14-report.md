# WIN-FILESEL14: báo cáo

Trạng thái: DONE cho 4/4 mục (chưa nhìn ảnh, xem mục CHƯA NHÌN).

## Đã đổi

| File | Việc |
|---|---|
| `apps/win/src/ui/kit/code_select.rs` (mới) | `text_items`, `shown_end` (cắt dòng dài theo cụm ký tự), `clamp_range`, `plan_press`, `edge_hold`, `code_text_left` |
| `apps/win/src/ui/kit/diff_select.rs` | thêm `starts_cluster` (điểm bắt đầu cụm an toàn) |
| `apps/win/src/ui/kit/{code_view,markdown,mod}.rs` | `widest_line` chặn max theo `LINE_SHOW_MAX`; `mono_holder`; export |
| `apps/win/src/features/files/select.rs` (mới) | `FileSel`: bấm, kéo, double / triple click, Shift+bấm, Ctrl+A / Ctrl+C / Esc, tự cuộn mép, dùng chung cho code và markdown |
| `apps/win/src/features/files/md_inline.rs`, `md_select.rs` (mới), `md_view.rs`, `md_rows.rs` | chọn chữ markdown theo hàng, dò vị trí bằng `TextLayout`, tô chọn đè lên kiểu chữ, chép chữ thường, link không mở khi kéo |
| `apps/win/src/features/files/tree_sync.rs` (mới), `browse.rs`, `load.rs`, `view.rs`, `prepare.rs`, `render.rs`, `states.rs`, `mod.rs` | cây tự cập nhật; dòng dài; nối chọn vào khung code |
| `apps/win/tests/files_select14{,_md,_tree}.rs`, `files_select14_kit/mod.rs` | test mới |
| `apps/win/tests/files_view8_watch.rs` | cập nhật kỳ vọng: giờ có thêm 1 watch của cây thư mục |
| `apps/win/tests/scene_support/files_view.rs`, `apps/e2e-native/scenarios/shots/scenes.json` | thêm cảnh `win-files-select-code`, `win-files-select-md` |

## Tiêu chí

1. Chọn chữ khung code: xong. Kéo, double / triple click, Shift+bấm, Ctrl+A (chỉ nội dung file), Ctrl+C (không số dòng), tự cuộn khi kéo ra mép. Bật wrap thì chọn theo cả dòng (giống Changes).
2. Markdown preview: xong. Chọn trong một khối và qua nhiều khối; chép ra chữ thường, cùng khối nối `\n`, khác khối cách một dòng trống, ô bảng cách bằng tab; bỏ marker danh sách. Bấm link vẫn mở, kéo chọn qua link thì không mở.
3. Cây tự cập nhật: xong. Một watch ở gốc cây; mỗi sự kiện chỉ nạp lại thư mục chứa đường dẫn đổi và đang mở; thư mục đã nạp nhưng đóng thì bỏ cache; thư mục lạ bỏ qua; gom sự kiện bằng tập `dirty` (một lượt nạp đang chạy thì sự kiện sau chỉ thêm vào tập); giữ chọn, giữ cuộn; thư mục bị xoá thì gỡ cả hàng con.
4. Dòng dài: xong. Hiển thị tối đa 2000 byte rồi `…`, không cắt giữa cụm dấu / emoji; chép vẫn đủ 3 MB; chạm vào hoặc qua điểm cắt thì chọn tới hết dòng.
5. Đỏ khi bỏ dòng nối: đã thử bỏ `on_mouse_down` của dòng code, `has_text` ở `click_link`, `tree_changed`, đoạn cắt `shown_end`: 10 test đỏ (code + tree + dòng dài) và test link đỏ ở lượt riêng; khôi phục xong thì xanh lại.

## Test

Đỏ trước: `ctrl_a_takes_only_the_file_text_and_ctrl_c_puts_it_on_the_clipboard` (chưa nối phím) và 4 test cây trước khi thêm `toggle` đúng dấu phân cách đường dẫn (lỗi test, đã sửa).

- `files_select14`: 7. `files_select14_md`: 6. `files_select14_tree`: 5. Lib: `kit::code_select` 3, `md_inline` 2, `tree_sync` 2, `kit::code_view` +1 assert.
- File 20.000 dòng: `items_addr` không đổi sau kéo, chọn hết chép đúng số byte.
- Chạy cùng: `arch`, `files_view8`, `files_view8_core`, `files_view8_hostile`, `files_view8_watch`, `diff_splitsel`, `diff_select`, `diff_inline`, `kit_atoms`: xanh. `clippy --all-targets -D warnings` sạch.

## CHƯA NHÌN

Ảnh cảnh `win-files-select-code--galaxy--vi--1280.png` và `win-files-select-md--galaxy--vi--1280.png` ở `.jin/shots-filesel14/`. Hook chặn mở ảnh nên CHƯA NHÌN; cũng chưa chắc cảnh đã tô vùng chọn (lệnh chọn chạy sau `open_file`, có thể file chưa nạp xong).

## Rủi ro

- `md_hit` gọi `TextLayout::bounds()` / `index_for_position()` (panic nếu hàng chưa prepaint); chỉ gọi cho hàng vừa nhận sự kiện chuột nên đã paint.
- Chọn markdown theo hàng, không có caret giữa các ô bảng: ô nào gần nhất theo trục x thì lấy.
- Thư mục nằm trong `node_modules`, `.git`, `build`... không có sự kiện (core bỏ qua), nên cây không tự cập nhật ở đó.
- Sửa nội dung file cũng sinh sự kiện: cây nạp lại thư mục cha, nhưng so sánh danh sách, không đổi thì không vẽ lại.

## Ngoài phạm vi

- `features/changes/sel_state.rs` có bản `plan_press` / `edge_hold` trùng với `kit/code_select.rs`; nên cho Changes dùng bản kit (cấm đụng `features/changes` trong gói này).
- `docs` / `.code_index/win-files.md` dòng "Chưa có: chọn chép chữ, cây tự thêm file mới" cần sửa (main làm).
- Chưa có i18n mới (không thêm chữ UI).

## Commit message đề xuất

`feat(win): select and copy text in the Files tab and keep the folder tree in sync with the disk`
