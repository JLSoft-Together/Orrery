# v117-WF báo cáo

File:
- .planning/wireframes/v117-A-daily.html (11 mục: F1, F3, F4, F5, F7, F8, N9, N1, N2, N10, N12 + 5 điểm tự quyết)
- .planning/wireframes/v117-B-tools.html (12 mục: F2, F10, F11, F12, F13, N3, N4, N5, N6, N7, N8, N11 + 6 điểm tự quyết)
Mỗi mục: Trước / Sau, state (trống, lỗi, chạy), nút Duyệt / Góp ý / Bỏ + ô góp ý, cuối trang Chốt xuất .md (Xuất / Copy / Xem trước), lưu localStorage, nút Sáng / Tối.
Ảnh: docs/qa/v117/wf/ (v117-{A-daily,B-tools}-{1280,390}-{dark,light}.png full page, cắt thêm a1/a5/b2/b8 ở 390, v117-A-1280-dark-top.png).
Đo: 8 lượt (2 file x 2 rộng x 2 theme) scrollWidth = innerWidth, cuộn ngang = 0. Không lỗi JS; thử bấm Duyệt / Góp ý thì khối .md cập nhật đúng. Đã mở xem ảnh 1280 và 390: bố cục ổn.
Cấm: không em dash, "·", "trần", không comment (script kiểm 0). Không sửa code app, không git.
Cần chủ nhân chốt:
- N9, N10, N1: cờ CLI (--name, codex queue, fork) chưa xác minh, mock giả định chạy được.
- N8, N11: cần ghi exception vào docs/core-principle.md trước khi code.
- F10: trang mờ vẫn bấm được (mở lý do + nút), đồng ý không?
- F2: macOS hiện Cmd+Shift+K, Ctrl+Shift+K có đụng phím xterm khác không?
Nguồn build (ngoài repo): scratchpad/wf/build.mjs.
