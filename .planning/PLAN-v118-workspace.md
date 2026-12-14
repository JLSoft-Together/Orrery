# PLAN v118: Workspace hướng B (danh sách agent bên trái, terminal to bên phải)

Chốt: `wireframes/v118-workspace-chot.md` (23:20 07/12). Chọn B; bỏ C, D (đừng đề xuất lại). Duyệt cả 8 sửa nhỏ. Chủ nhân nhắc: B phải giữ nút "+ Thêm project" (đầu danh sách) và + mở agent trong từng project. Nghiên cứu: `RESEARCH-v118-workspace-ui.md`, wireframe `wireframes/v118-workspace-options.html`.
Luật đợt: như "Luật chung" của `PLAN-v117-ux.md`. Không tự gửi prompt.

## Thứ tự (chủ nhân chọn làm bước 3 trước, 07/12)
1. v118-WP-B: wireframe chi tiết hướng B (đang làm) → chủ nhân duyệt.
2. v118-WP-0 (= v117 F9): tách WorkspaceView.vue / TermPane.vue, không đổi hành vi, đo 12 pane.
3. v118-WP-1, WP-2: 8 sửa nhỏ (chữ trạng thái, viền vàng + câu hỏi, bấm +N -M, menu chuột phải giống nhau + "..." khi focus; + mở agent, nút bố cục luôn hiện, 1 chỗ đếm agent chờ, giữ Alt hiện số).
4. v118-WP-3..n: code B theo wireframe chi tiết đã duyệt; lưới giữ làm chế độ phụ có công tắc.

## Chủ nhân duyệt wireframe chi tiết B (23:29 07/12)
`wireframes/v118-B-detail-chot.md`: duyệt cả 10 màn, không góp ý. Nguồn: `wireframes/v118-B-detail.html` (src `wireframes/v118-workspace/b-detail.src.html`).

## Gói code (sau v118-WP-0 tách file)
| Gói | Nội dung | Song song | Model |
|---|---|---|---|
| v118-WP-3 | Lõi B: chế độ "stage" (cờ grid / stage lưu), danh sách agent theo project + "Cần bạn" ghim đầu + "+ Thêm project" + "+" mỗi project, vùng chính 1-2 pane, công tắc về lưới (màn 1-4, 7) | với WP-1 | opus |
| v118-WP-1 | Sửa nhỏ ở header pane: chữ trạng thái luôn có, viền vàng + câu hỏi pane chờ, bấm "+N -M" mở thay đổi turn, menu chuột phải cùng thứ tự + nút "..." khi focus (màn 8) | với WP-3 | sonnet |
| v118-WP-4 | B phần thêm: agent hỏi trả lời ngay ở vùng chính (màn 5), shell / web / file / git trong danh sách (màn 6), phím tắt (màn 9), màn hẹp ngăn trượt (màn 10) | sau WP-3 | sonnet |
| v118-WP-2 | Sửa nhỏ ở thanh trên / footer: + mở agent luôn, nút bố cục luôn hiện + lý do khoá, 1 chỗ đếm agent chờ, giữ Alt hiện số (thử trùng phím trước) | sau WP-3, với WP-4 | sonnet |

## Review (chủ nhân nhắc 07/12)
Mỗi gói xong: reviewer độc lập `typescript-reviewer` (sonnet; WP-0, WP-3 dùng opus) đọc diff + brief + wireframe, soát: đúng wireframe, không đổi hành vi ngoài phạm vi, rò rỉ watcher / listener, xterm không bị unmount, i18n, token màu, a11y bàn phím. Lỗi thật → gói sửa trước khi commit. Cuối đợt: build web + shell, E2E shell, review tổng 1 lượt.
