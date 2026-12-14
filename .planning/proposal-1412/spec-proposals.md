# Đề xuất 14/12/2026: Orrery desktop, app điện thoại, relay web

Nguồn: `research/R-desktop.md`, `R-mobile.md`, `R-relay.md`, `R-market.md`. Viết ngắn, chữ dễ hiểu. Chi tiết (flow, file:line, công sức) lấy từ file research theo mã gốc trong ngoặc.

## UX cần sửa

| Id | Tên | Vấn đề (1 câu) | Hướng sửa (1 câu) | Nguồn | Ảnh |
|---|---|---|---|---|---|
| U1 | Báo lỗi kết nối rõ ràng (điện thoại) | "Máy đang offline." không nói máy nào, vì sao, làm gì | Ghi tên máy + lý do (mạng điện thoại / relay / máy từ chối) + đếm ngược nối lại + nút Thử lại; thông báo ghi tên máy | A1, A5, A7 | ux_u1 |
| U2 | Thanh phím terminal không bị cắt | Mũi tên và Enter nằm ngoài màn hình, chữ co nhỏ theo cột desktop | Thanh phím 2 hàng cuộn được, chế độ đọc reflow theo bề ngang điện thoại có tìm / copy | A4, A14 | không |
| U3 | Chuyển máy nhanh | Trong Workspace không đổi máy được; theme cả app đổi theo máy đang mở; 2 máy trùng tên bị gom "Trùng lặp" | Chip máy trên đầu + vuốt ngang đổi máy, nhớ tab cuối từng máy, tên trùng thì thêm hậu tố | A2, A3, A9 | ux_u3 |
| U4 | Phím Tab và trình đọc màn hình (desktop) | 72 nút chỉ có `title`, 143 chỗ `outline-none` | Một utility focus chung + test chặn nút icon thiếu nhãn | D8, A4, A5 | không |
| U5 | Trang kiểm tra kết nối (web) | Relay chỉ có `/health`, PWA không biết lỗi nằm ở đâu | 1 màn chẩn đoán: điện thoại, relay, từng máy, token còn bao lâu | W3, W8 | ux_u5 |

## Chức năng mới: Desktop

| Id | Tên | Giá trị (1 câu) | Nguồn | Ảnh |
|---|---|---|---|---|
| F1 | Dòng sự kiện chung | Một timeline gộp mọi session: xong, hỏi, lỗi, sửa file; bấm là nhảy đúng pane | D1, A7 | gp_f1 |
| F2 | Ngân sách theo ngày / project | Thanh mức dùng trên rail, báo ở 80% và 100%, chỉ báo không tự dừng | D3, market D4 | gp_f2 |
| F3 | Tìm trong mọi session | Ctrl+K tìm trong câu trả lời và kết quả tool, đã che secret | D4 | không |
| F4 | Cho pane ngủ khi máy nặng | Chip "Nặng" ở footer, ngủ pane không dùng để trả RAM, mở lại giữ nguyên | D5 | gp_f4 |
| F5 | Mở lại sau crash / khởi động lại | Danh sách pane bị ngắt, chủ nhân bấm là resume đúng session | D6 | không |
| F6 | Gắn việc cho session | Gắn mục tiêu / issue, rail nhóm theo việc, đếm "Chờ bạn" theo việc | D7 | không |
| F7 | So 2 agent cùng một việc | Diff cạnh nhau, chạy test 2 worktree, giữ bên A hoặc B | D2 | gp_f7 |
| F8 | Tự cất session khi PR đã merge | Rail gọn, session xong việc tự vào Lưu trữ | market D1 | không |

## Chức năng mới: Điện thoại

| Id | Tên | Giá trị (1 câu) | Nguồn | Ảnh |
|---|---|---|---|---|
| F9 | Hộp thư chung mọi máy | Một danh sách việc chờ bạn của tất cả máy, có nhãn máy | A8, A6 | gp_f9 |
| F10 | Chia sẻ vào session | Từ app khác bấm Chia sẻ, chọn session, ảnh / link / chữ vào ô gõ | A10 | không |
| F11 | Duyệt diff, góp ý từng dòng | Xem thay đổi theo thẻ file, ghi chú từng dòng, gom thành 1 tin gửi agent (bạn bấm gửi) | A11, market P2 | gp_f11 |
| F12 | Chế độ đi ngủ + bản tin sáng | Theo lịch tắt push không gấp, sáng ra 1 bản tóm tắt đêm qua | A12 | gp_f12 |
| F13 | Nút Dừng trên thông báo | Agent đang chạy sai thì bấm Dừng (Esc) ngay trên thông báo | A13 | không |

## Chức năng mới: Relay web

| Id | Tên | Giá trị (1 câu) | Nguồn | Ảnh |
|---|---|---|---|---|
| F14 | Quyền theo thiết bị | Mỗi thiết bị một mức: Chỉ xem, Chat, Toàn quyền | W2 | gp_f14 |
| F15 | Phiên tạm trên máy lạ | Mở web ở máy khác, khoá chỉ nằm trong RAM, tự hết hạn | W4 | không |
| F16 | Nhật ký truy cập | Ai mở gì, lúc nào, lưu trên máy tính; relay vẫn không ghi gì | W5 | không |
| F17 | Mở link trên web | Link `/o/...` có nút "Mở trên web" cho iPhone / laptop không có APK | W7, W6 | không |
| F18 | Link xem chỉ-đọc cho người khác | Link hết hạn để người khác xem tiến độ, không gõ được | W1 | không |

F18 cần ngoại lệ mới trong `docs/core-principle.md` trước khi làm.

## Tự chốt

- Thứ tự làm đề xuất: U1, U3, U4, F13, F9, F1, F2, F4, F5, U5, F14, F11, F12, còn lại sau.
- Không mục nào gọi LLM, không tốn token thêm.
