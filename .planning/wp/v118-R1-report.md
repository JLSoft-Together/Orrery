# v118-R1 báo cáo: nghiên cứu UI Workspace

- Trang chính: `.planning/wireframes/v118-workspace-options.html` (1 file, 397KB, 5 ảnh nhúng). Nguồn: `.planning/wireframes/v118-workspace/options.src.html`, build `python -X utf8 ~/.claude/skills/app-update-proposal/scripts/build_page.py options.src.html ../v118-workspace-options.html`.
- Nghiên cứu: `.planning/RESEARCH-v118-workspace-ui.md` (hiện trạng file:line, mức đau, số thao tác, rủi ro).
- Ảnh Codex: `.planning/wireframes/v118-workspace/img/ws_a..ws_d.webp` (+ `now.webp` app thật); PNG gốc + log ở `v118-workspace/gen/` (không commit). Ảnh ref ui-shots: `docs/qa/v118-ref/` (4 scene có sẵn, không thêm scene).

## 4 hướng (tổng thao tác 5 việc hằng ngày, nay = 11)
| Hướng | Ý | Thao tác | Công | Rủi ro |
|---|---|---|---|---|
| A Lưới gọn | giữ lưới, header 24px trạng thái + tên, pane chờ ghim câu hỏi, + trên tab mở agent ngay | 6 | M 4-6 ngày | thấp |
| B Danh sách + sân khấu | sidebar list agent, nhóm "Cần bạn" ghim đầu, 1-2 pane lớn | 5 | L 8-12 ngày | vừa |
| C Bảng trạng thái | 4 cột Cần bạn / Chạy / Xem lại / Rảnh, terminal drawer | 7 | L 10-14 ngày | cao (trùng Board) |
| D Bàn phím trước | gần như không chrome, PaneOverview Ctrl+Tab thành switcher + ô lệnh | 8 (phím) | M 5-7 ngày | vừa |

Điểm nhỏ P1-P8 (độc lập hướng, không trùng v117): chữ trạng thái luôn hiện, chip diff bấm được, + tab mở agent ngay, nút layout luôn thấy, pane chờ giữ viền + câu hỏi, gom đường tới pane chờ, giữ Alt hiện số pane, menu cùng thứ tự.

Gợi ý: A làm nền + nhóm "Cần bạn" của B ở đầu sidebar hiện có.

## Kiểm
Playwright Chrome máy, 1280 + 390, dark + light: không cuộn ngang, 0 chữ < 12px (wireframe 11px), 0 contrast < 4.5, 5/5 ảnh, 0 lỗi console; nút Chọn (loại trừ nhau) + Xuất .md thử chạy. Không sửa code app, không git. Tiến trình Codex của gen đã thoát (codex.exe còn lại là app Codex desktop mở từ sáng, không phải của gói này).

## Câu hỏi cho chủ nhân
1. Chọn 1 hướng hay ghép (vd A + nhóm "Cần bạn" của B)?
2. Ctrl+Alt+D (diff, hướng D) và Alt+số (P7) cần thử trùng phím terminal trước khi chốt.

## Sửa lần 2 (chủ nhân: "hơi khó hiểu, viết đơn giản hơn")
- Đầu trang 1 câu hướng dẫn + 1 dòng gợi ý. Tên hướng đời thường: A "Như bây giờ nhưng gọn hơn", B "Danh sách bên trái, terminal to bên phải", C "Bảng việc theo trạng thái", D "Dùng phím là chính".
- Mỗi hướng: ảnh to đầu, 3 dòng Khác bây giờ / Nhanh hơn / Đổi lại; bản vẽ khung gập vào "Xem bản vẽ khung". Bỏ bảng thao tác, ưu nhược, mã P1-P8, thuật ngữ khó.
- So sánh còn 3 cột: Dễ dùng (sao), Thời gian làm (ngày), Rủi ro. 8 chỗ sửa nhỏ: tên đời thường, 1 câu, hình nhỏ.
- Kiểm lại Playwright 1280 + 390, dark + light: không cuộn ngang, 0 chữ nhỏ, 0 contrast thấp, 4/4 ảnh, nút Chọn + Xuất chạy. Khoá localStorage đổi sang `v118-ws-options-2`.

## Wireframe chi tiết hướng B (chủ nhân chốt B 07/12)
- Trang: `.planning/wireframes/v118-B-detail.html` (nguồn `wireframes/v118-workspace/b-detail.src.html`, khoá storage `v118-B-detail`, xuất `v118-B-detail-chot.md`).
- 10 màn, mỗi màn máy tính + điện thoại, nút Duyệt / Cần sửa / Bỏ + góp ý; bảng "8 sửa nhỏ nằm ở đâu"; 2 ảnh Codex `img/b_list.webp`, `img/b_wait.webp` (ảnh b_wait có tên agent mẫu Sonnet / Haiku / Gemini, chỉ minh hoạ).
- Có "+ Thêm project" đầu danh sách (mở bảng chọn thư mục có "Lần trước" + gần đây) và + nhỏ cạnh tên mỗi project.
- Dựng trên WorkspaceSidebar / RailRow (đã có +N -M) / Inbox chip / LaunchPicker / PaneOverview.
- Kiểm Playwright 1280 + 390, dark + light: không cuộn ngang, 0 chữ nhỏ, 0 contrast thấp, 2/2 ảnh, xuất .md chạy. Codex gen xong, không còn tiến trình của gói.
