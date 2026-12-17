# ORCA-OP4: cây sidebar theo Orca
- Chặn bởi: OP2 đã commit. Song song với OP3 (không chung file). Đọc `ORCA-OP2-report.md`, `SPEC-12-orca-parity.md` mục 2 dòng OP4 + các dòng lệch của OP4, `SPEC-12b-orca-vung.md` mục 3 và "Icon trạng thái agent", `DECISIONS.md` mục 2026-12-18.
- Vùng file: đúng dòng OP4 của SPEC-12 mục 2. Cấm `app/**` của OP3, `ui/kit/**`, `ui/{theme,tokens,fonts}*`.
- Giữ: thụt lề 10 (chủ nhân chốt), trạng thái luôn icon + chữ hoặc nhãn a11y, đổi tên, kéo thả, chọn nhiều, snooze, gập, "Cần bạn", bàn phím, ảo hoá danh sách.
- Icon đang chạy: nhiều hàng quay thì cửa sổ vẽ lại liên tục. Dùng 1 nhịp chung, dừng khi cửa sổ ẩn / mất focus lâu, khi không có hàng nào đang chạy, và khi giảm chuyển động; đo số lần render trong test.
- Icon "chờ người dùng" dạng bong bóng: được thêm 1 SVG tự vẽ vào `assets/icons` + `ui/icons.rs` (báo main trước nếu OP khác đang sửa file này).
- Test: bounds thật, sai số 0.5px; không nới test cũ; test rail / tree hiện có, `arch`, `fix_1216`, `fix_1218`, `--lib` đủ, clippy.
- Model: opus. Report: `ORCA-OP4-report.md`.

## Nhật ký
- 18/12: đọc brief, report OP2, SPEC-12/12b, mã nguồn rail và Orca; đang build bản trước khi sửa để đo tốc độ.
- 18/12: test số đo rail_orca4 chạy đỏ trên code cũ (7 đỏ, 2 đạt).
- 18/12: viết xong geom/list/mark/beat/head/render, rail_orca4 9/9 xanh; còn 2 test motion/tương phản đỏ, đang sửa.
- 18/12: đo xen kẽ 16 lượt, cây không chậm hơn (board 44.3 trước, 43.2 sau; riêng rail 1.73 trước, 1.69 sau).
- 18/12: menu rail dùng hàng Orca, tooltip mang tên đầy đủ; đang chạy các bộ test.
- 19/12 04:08: sau khi máy khởi động lại: đổi tên selector trùng tiền tố i18n, màu dấu đạt 3.0 trên hàng chọn.
- 19/12 04:26: xong, report đã ghi; 1155 test đạt ở bản cuối, clippy sạch, 10 ảnh CHƯA NHÌN.
