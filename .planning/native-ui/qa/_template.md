# QA <NHÓM> (G<n>)

Khuôn cho mọi nhóm feature. Nguồn: SPEC-09 mục 8.1. WP feature viết file `qa/<nhóm>.md` từ khuôn này, dựa trên dòng parity của SPEC-08a / SPEC-08b. Tối thiểu 15 dòng, chạy trong 30 phút.

## Id

- `QA-<NHÓM>-nn`: checklist do SPEC-09 viết (mẫu Monitor).
- `QA8A-<NHÓM>-nn`: checklist theo dòng parity của SPEC-08a.
- `QA8B-<NHÓM>-nn`: checklist theo dòng parity của SPEC-08b.
- nn: 2 chữ số, tăng dần; chèn thêm dòng sau dòng nn thì dùng hậu tố chữ thường (`11b`). Không đánh lại số, không dùng lại id đã xoá.
- Id nằm ở đầu hàng bảng, dạng `| QA-MON-01 |`. `parity-ids-check.mjs` chỉ đếm id ở đầu hàng và fail khi trùng.

## Chuẩn bị

- Bản build: <Preview / QA, nền tảng, bản>.
- Dữ liệu: `node scripts/demo-fixture.mjs --sessions=<n> --subagents=<m>` (hoặc dữ liệu thật của chủ nhân).
- Máy: <Windows / macOS, DPI, theme, locale>.

## Bảng kiểm

| ID | Việc kiểm | Kỳ vọng |
|---|---|---|
| QA-<NHÓM>-01 | <thao tác cụ thể, 1 việc> | <kết quả quan sát được, có số nếu đo được> |

Quy tắc viết dòng:
1. 1 dòng = 1 việc, thao tác làm được trong dưới 1 phút.
2. Kỳ vọng đo được (ms, %, chữ hiện ra), không viết "mượt", "đẹp".
3. Trạng thái phải kèm icon + chữ, không chỉ màu.
4. Luôn có dòng: bàn phím, screen reader, DPI hoặc màn khác, tắt rồi mở lại app.
5. Dòng chạm ngoại lệ của `docs/core-principle.md` nêu rõ số ngoại lệ và việc "app không tự trả lời".

## Cách ghi kết quả

Mỗi nền tảng 1 cột hoặc 1 bản sao bảng, ghi từng id:
- `OK`
- `FAIL <bug>`: `<bug>` là đường dẫn entry `bug_pool/<khu>/<yyyy-mm-dd>-<slug>.md` (xem `bug_pool/README.md`).
- `N/A <lý do>`

## Ký

Chạy xong, chủ nhân thêm vào file kết quả cổng `docs/qa/native/gates/G<n>-<os>-<yyyymmdd>.md` (mục "Ky duyet") dòng:

`OK <tên> <yyyy-mm-dd>`

`node scripts/gate.mjs G<n> --part manual` chỉ coi là xong khi có dòng này; khi chưa có thì PENDING (exit 2). Mọi `FAIL` phải có entry `bug_pool` và test tái hiện trước khi ký.
