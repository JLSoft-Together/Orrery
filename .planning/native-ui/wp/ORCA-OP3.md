# ORCA-OP3: khung cửa sổ, status bar, toast theo Orca
- Chặn bởi: OP2 đã commit. Đọc `ORCA-OP2-report.md` (mục "Cho OP3..OP9"), `ORCA-OP1-report.md`, `SPEC-12-orca-parity.md` mục 2 dòng OP3 + các dòng lệch của OP3, `SPEC-12b-orca-vung.md` mục 1, 2, 6, 11, `DECISIONS.md` mục 2026-12-18.
- Vùng file: đúng dòng OP3 của SPEC-12 mục 2. Cấm `features/**` của gói khác, `ui/kit/**`, `ui/{theme,tokens,fonts}*` (thiếu thì ghi report).
- Chia 2 phần, mỗi phần main commit riêng:
  1. `3A`: toast (`app/toasts.rs` sang `toast_frame` + `toast_close`, rộng 416), banner, status bar, app rail, nền khung. Làm trước, báo cáo xong 3A thì ghi nhật ký rồi làm tiếp.
  2. `3B`: titlebar tự vẽ h36. Danh sách file 3B phải tách khỏi 3A hoặc ghi rõ hunk, để gỡ được riêng.
- Titlebar giữ đủ: kéo cửa sổ, double-click phóng to, menu hệ thống chuột phải, snap layout Win 11 khi hover nút phóng to, đổi DPI giữa 2 màn, viền resize 4 cạnh, phóng to không bị cắt mép, nút min / max / close đúng cỡ Orca, màu khi cửa sổ mất focus. Thứ nào GPUI không cho kiểm bằng test thì ghi CHƯA THỬ kèm cách chủ nhân thử.
- Giữ: mọi nút / số liệu đang có trên titlebar, status bar vẫn tới được; toast có nút trả lời vẫn chạy; luật 120 ký tự và che secret.
- Test: bounds thật, sai số 0.5px; không nới test cũ; `arch`, `window_look`, `chrome`, `ui_toasts`, `kit_orca*`, `fix_1216`, `fix_1218`, `--lib` đủ, clippy.
- Model: opus. Report: `ORCA-OP3-report.md`.

## Nhật ký
