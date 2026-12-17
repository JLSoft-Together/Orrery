# ORCA-OP2: kit chung theo Orca
- Chặn bởi: OP1 đã commit. Đọc `ORCA-OP1-report.md` (mục "OP2 cần biết"), `SPEC-12-orca-parity.md` bảng lệch #13 #15 #16 #17 #18 #19 #28 #29 #30 #32 #34 và mục 2 dòng OP2, `SPEC-12b-orca-vung.md` phần nút, menu, dialog, tooltip, toast, switch, ô nhập, badge, trống / đang tải / lỗi.
- Vùng file: đúng dòng OP2 của SPEC-12. Cấm `features/**`, `app/**`, `ui/{theme,tokens,fonts}*` (thiếu hằng số thì ghi report, main thêm).
- Giữ API kit hiện có để màn cũ không vỡ; cỡ nút mới thêm dạng tuỳ chọn, mặc định đổi theo Orca.
- Giữ: trạng thái luôn icon + chữ, vòng focus nhìn thấy được, Tab đi hết dialog, hàng menu bấm được bằng phím, dialog cao hơn cửa sổ thì cuộn phần thân, chuyển động tôn trọng giảm chuyển động.
- Test: bounds thật trong `TestAppContext` so SPEC-12b, sai số 0.5px: nút 36 / 32 / 28 / 24, hàng menu 26, dialog 420 bo 10, toast 416, switch 36x20; mọi theme cũ vẫn đạt tương phản; `fix_1218`, `kit_*` xanh, không nới test.
- Model: opus. Report: `ORCA-OP2-report.md`.

## Nhật ký
- Nút: XONG. 4 cỡ 36 / 32 / 28 / 24 (`ButtonSize`), mặc định 32 (Orca dùng `sm` 957 lần, nhiều nhất), nút icon mặc định 24. Đỏ trước rồi xanh: 2 test số đo, 7 unit test.
- Menu: XONG. Hàng 26 (nội dung 2 dòng thì cao thêm), đệm 6, rộng min 176, menu dài cuộn trong cửa sổ; sửa `timeline.rs` theo đồng ý của main.
- Dialog: XONG. 420 / 480 / 520 / 680, đệm 20, bỏ vạch, X góc phải khi có `on_close`, thân cuộn, chân luôn trong cửa sổ, vào bằng mờ dần. CHƯA: phóng từ 95% (GPUI không scale được div).
- Tooltip: XONG. Nền `ink` chữ `canvas`, trễ 600 cho nút / chip / hàng menu của kit. CHƯA: mũi tên.
- Toast: XONG trong kit (416, nút 32, X tròn 24). `app/toasts.rs` tự vẽ riêng, để OP3.
- Switch / checkbox / radio: XONG. 36x20, gọn 24x14, 16, 16.
- Badge, phím tắt, segmented: XONG. 22, 20x24, 28 / 24.
- Trống / tải / lỗi: XONG. Vòng 48, spinner vòng cung 12 bước, `field_error`.
- Ô nhập, select, textarea: XONG. `TextInput::framed` 36 / 28, select mặc định 36 (`sized`), textarea min 64, vòng focus 3px, giữ Ctrl+A.
- Soát cuối: `--lib` 1078 đạt, 11 file test 83 đạt, clippy sạch, 24 ảnh CHƯA NHÌN. Report: `ORCA-OP2-report.md`.
