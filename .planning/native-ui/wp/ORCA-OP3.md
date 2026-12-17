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
- 04:35 (3A) tách `root.rs` -> `root_view.rs`; thêm `app_rail.rs`, `shell_card.rs`; toast, banner, status bar theo số đo Orca; test `window_orca_frame.rs` viết xong, chưa chạy.
- 04:47 (3A) `window_orca_frame` 7/7; 33 bộ liên quan 224 đạt, 1 đỏ `perf_orbit` (máy bận, số đo bỏ). Main bảo ngừng cargo: đã dừng lượt của gói, viết tiếp 3B.
- 04:55 (3B) viết xong `titlebar.rs`, `window/chrome.rs`, test `window_titlebar.rs`, script bấm thật `.jin/op3/live.ps1`; CHƯA COMPILE. Report đã viết, chờ main cho build.
- 04:53 check sạch; sửa `rail/peek.rs:44` (đỏ trước 280/320); op3b 21 bộ 153 đạt 0 đỏ.
- 04:55 `--lib` 1102 đạt; clippy sạch; report cập nhật danh sách 3A / 3B. Chờ main báo máy rảnh để đo perf, chạy `live.ps1`, chụp ảnh.
