# WIN-VIEW8 report: PARTIAL (phần A và B xong, còn chọn / chép chữ CHƯA làm)

Bản này thay report vòng 2. Agent 3 sửa theo 11 mục của reviewer.

## Phần A
1. YAML (HIGH), XONG. `features/files/yaml.rs` viết lại trên `granit-parser` 1.3.0 (MIT OR Apache-2.0, đã có sẵn trong `Cargo.lock` qua gpui). Đọc theo sự kiện, dựng cây bằng stack riêng. Max 100 tầng, max 500.000 giá trị. Anchor, alias, tag, `<<`, nhiều document, khóa phức, khóa trùng: báo lỗi kèm số dòng. Khối `|` `>` và dòng nối giờ đọc đúng. 12 file độc 1 MiB (`[`, `- - -`, `{a: `, `? `...) đều ra lỗi.
2. `rewrite_relative_links` (HIGH), XONG: bỏ hẳn (xem mục 9).
3. Ảnh (HIGH), XONG. `vm/image_load.rs` tự giải mã, view giữ 1 ảnh, gọi `drop_image` khi đổi file / nạp lại / đóng view, không còn qua asset cache của gpui. Ảnh động: max 48 MP cộng dồn và 2.000 khung, quá thì chỉ hiện khung đầu kèm ghi chú. SVG: usvg mặc định CÓ đọc file cục bộ qua `<image href>` (`usvg/src/parser/image.rs`, `default_string_resolver`), giờ chặn; ảnh nhúng `data:` chung max 24 MP, svgz bị từ chối, kích thước khai báo bao nhiêu cũng chỉ vẽ max 2048 px, chạy trên thread có stack 32 MiB.
4. YAML sai giá trị (MED), XONG: cả 5 ca đúng hoặc báo lỗi.
5. Số nguyên lớn (MED), XONG: `core-vm` `preview_of` giữ đủ chữ số khi số nguyên ngoài +-(2^53 - 1). LỆCH VỚI WEB: web vẫn hiện `9007199254740992`. Mac dùng chung nên cũng đổi. Số quá 64 bit vẫn bị làm tròn, có dòng ghi chú.
6. Test kết quả về muộn (MED), XONG: `load_tests.rs` gọi `land` cho file mới trước, file cũ sau. Đã bỏ thử chốt `token`: test đỏ.
7. `ask_access` (MED), XONG: kiểm `token`; `open_external` cũng vậy.
8. Markdown dài (MED), XONG: ảo hóa bằng `gpui::list`, mỗi dòng code / mục list / hàng bảng là 1 hàng (`md_rows.rs`). Đoạn dài được chia, không mất chữ. Dòng code > 1.000 byte, ô > 1.000 byte, bảng > 40 cột bị rút ngắn và có thông báo, nút Nguồn nằm ngay trên.
9. Link (MED), XONG: `core_vm::markdown::layout_local` giữ href như trong file (ngoặc cân bằng, `<...>`, tiêu đề), giải lúc bấm ở `vm/doc_links.rs`. `layout` cho mac / web giữ nguyên kết quả. Thụt 4 space: parser chung chưa có khối code kiểu này, vẫn hiện như đoạn văn, nhưng chữ không bị sửa.
LOW, XONG: so root không phân biệt hoa thường và `/` `\`; "not ready" ra NotReady có Thử lại; JSON khóa trùng có ghi chú; test đo thời gian đổi sang đếm số lần đọc.

## Phần B
10. Cây thư mục, XONG: `vm/file_list.rs` + `features/files/browse.rs` gọi `ccm:list-dir`. Có hub thì không đọc đĩa. Denied có nút cho phép, not ready có Thử lại. Link ra ngoài root hiện như file, không mở nhánh. Ngoại lệ: nguồn mẫu (`SampleFileSource`, không đụng đĩa) được dùng khi kênh chưa có, chỉ ở chế độ fixture.
11. FPN-021, XONG: `ccm:preview-changed` vào `FORWARDED`. `watch.rs` giữ đúng 1 thư mục (thư mục chứa file), gỡ khi đổi thư mục / đóng view. Gom sự kiện, nội dung không đổi thì không nạp lại, giữ vị trí cuộn, nhánh đang mở và chế độ xem. Đổi root là tạo view mới nên đi theo đường đóng view.

## Đỏ trước khi sửa
- `a_hostile_yaml_file_falls_back_to_code`: tiến trình chết, STACK_OVERFLOW (0xc00000fd).
- `quoted_text_and_flow_values_are_right_or_refused`, `resolve_stays_inside_the_root` (hoa thường), `a_gate_that_is_not_ready_offers_a_retry`, `access_granted_for_an_older_file_does_not_touch_the_newer_one`.
- KHÔNG chạy đỏ trước: test số nguyên lớn, test SVG đọc file (dựa vào đọc nguồn usvg), test ảnh động (hàm đếm khung chưa có lúc đó), test phần B (API mới).

## Số đo (bản debug, text system giả của gpui test)
| Việc | Trước | Sau |
|---|---|---|
| Vẽ lại 1 frame, .md 2 MiB (65.945 khối) | 1,3 tới 2,0 s | 1,9 ms (31 hàng) |
| Mở .md 2 MiB tới frame đầu | 4,6 s | 0,51 s |
| Viết lại link, 1 dòng 720 KB | 11,8 s | đã bỏ |
| Parse 1 dòng 2 MiB toàn link | không đo | 0,67 s |

## Test
`files_view8` 11, `files_view8_hostile` 5, `files_view8_watch` 6, `files_view8_core` 2 (core thật có desk), `find_win6` 18, `arch` 5; `--lib` lọc theo gói 72; `core-vm` cả crate 461 (gồm golden). Không có test nào trượt. `files_view8_click` (cửa sổ thật, `--ignored`) thoát mã 0. Clippy `--all-targets -D warnings` của `apps/win` và `core-vm` sạch.

## Ảnh
`.jin/logs/shots-v8b/`: 10 ảnh, 5 cảnh (ảnh, svg, markdown, json, bị chặn quyền) x galaxy vi và orrery-light en. ĐÃ XEM 5: markdown tối, json sáng, ảnh tối, svg sáng, bị chặn tối. CHƯA NHÌN 5 ảnh còn lại (theme kia của cùng cảnh). Cảnh mới: `win-files-svg`, `win-files-denied`. Lần chụp svg đầu còn ở trạng thái đang tải (SVG có chữ phải nạp font hệ thống lần đầu, nguội thì chậm hơn 0,7 s; ấm đo 38 ms), chụp lại thì đúng.

## CHƯA
- FPN-032 / MDV-005 chọn và chép chữ; "Cho phép tất cả"; ACC-002 compact; role tree; AVIF (gpui không có decoder).
- Cây thư mục không tự cập nhật khi có file mới trên đĩa (chỉ file đang mở được nạp lại).
- Code view với 1 dòng dài hàng MB (JSON nén) vẫn dựng cả dòng: nằm ở `ui/kit/code.rs`, chưa sửa, chưa đo.

## Đã chạm ngoài danh sách file của brief
`vm/{channels,files,mod}.rs`, `host/bridge.rs`, `ui/kit/code_view.rs` (+`resync`), `core-vm/src/{markdown,json_tree}.rs`, `core-vm/src/chat/{inline,markdown,link_local,mod}.rs`, `core-vm/tests/p6_unit.rs`, `apps/win/Cargo.toml` (`granit-parser`, `resvg` 0.49 Apache-2.0 OR MIT, thêm feature cho `image`), `Cargo.lock` (chỉ 2 dòng phụ thuộc, không nâng bản nào).

## Dòng index đề xuất
`features/files`: `load` (nạp, nạp lại, ảnh), `browse` (cây qua `ccm:list-dir`), `watch` (giữ 1 thư mục), `md_rows` + `md_view` (markdown ảo hóa), `parsed` + `yaml` (cây dữ liệu có max); `vm/{file_list,file_view,doc_links,image_load}`.

## Commit message
feat(win): harden the Files view against hostile files, list folders through the gate and reload on disk changes
