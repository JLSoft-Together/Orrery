## v119 RESEARCH: UI/UX và chức năng app điện thoại Orrery Remote

- Mục tiêu: đề xuất cải tiến UI/UX + chức năng cho app điện thoại (Flutter, `apps/mobile/`), để chủ nhân chọn. KHÔNG sửa code app.
- Ngữ cảnh: app hiện bị chủ nhân chê "quá nhiều thông tin gây ngộp, có khi không dùng hết" (2026-11-20). Ưu tiên số 1: mượt, phản hồi nhanh. Ưu tiên bớt thông tin hơn thêm. Desktop 4.1.0 vừa ra Workspace mới (danh sách agent theo project, nhóm "Cần bạn" luôn đầu, 1-2 terminal lớn); app điện thoại nên khớp tinh thần đó.
- Việc chính người dùng làm trên điện thoại (cần kiểm lại bằng code + docs): xem agent nào đang chờ mình, trả lời menu / câu hỏi, gõ prompt, xem tiến độ, nhận push, ghép đôi máy.

## Đọc trước
- `docs/orrery-remote.md`, `docs/remote-integration.md` (lớn: đọc mục lục rồi đọc phần liên quan).
- `.planning/PLAN-v97-mobile-ui.md`, `PLAN-v107-phone-chat.md`, `PLAN-v113-phone-devices.md`, `SPEC-v113-phone-devices.md`.
- Code: `apps/mobile/lib/app/` (home, machine card, pair), `lib/ui/` (monitor, chat, queue, terminal, workspace, away, checklist...), `lib/push/`, l10n `lib/l10n/app_vi.arb`.
- Ảnh QA có sẵn của app điện thoại trong `docs/qa/` (rg --files docs/qa | rg -i "remote|mobile|phone").
- Có thể chạy `node scripts/qa-remote.mjs` nếu cần ảnh mới (không bắt buộc).

## Nghiên cứu ngoài
- Pattern của app điều khiển / theo dõi từ xa và app agent di động: GitHub Mobile, Claude app / ChatGPT app, Linear mobile, Vercel / Railway mobile, Termius, Slack (inbox, triage), widget + Live Activity / notification action.
- Pattern Android / iOS: bottom sheet, inbox triage vuốt, thông báo có nút trả lời, widget, quick settings tile.

## Đầu ra
1. `.planning/RESEARCH-v119-mobile-ux.md`: hiện trạng (màn nào, thông tin gì, chỗ ngộp, đo số phần tử / màn nếu được), 8-12 đề xuất xếp theo giá trị / công sức, mỗi đề xuất: vấn đề, đề xuất, file Flutter chạm, rủi ro, công sức S/M/L. Có mục "Bỏ / ẩn bớt".
2. Trang HTML tĩnh `docs/research/v119-mobile/index.html` (1 file, offline, dark + light, khung điện thoại ~390px): mỗi đề xuất = 1 tiêu đề + 1 dòng vấn đề + wireframe Trước / Sau. ÍT CHỮ. Có ô chọn để chủ nhân tích đề xuất muốn làm + nút xuất danh sách đã chọn ra text.
3. Ảnh demo: gọi Codex CLI gen 3-5 ảnh mockup "Sau" cho đề xuất lớn nhất (codex có trên máy; art cho UI được gọi Codex không cần hỏi). Style khớp app thật (theme tối Galaxy / Mist của Orrery). Lưu `docs/research/v119-mobile/img/`, nhúng vào trang. Codex fail thì để wireframe HTML và ghi lý do.

## Luật
- KHÔNG sửa code trong `apps/`. KHÔNG git commit / push / stash / checkout. KHÔNG deploy.
- Tìm kiếm bằng `rg` / tool Grep, không `grep -r`.
- Tiếng Việt có dấu; không dùng em dash (—), không dùng "·" làm dấu ngăn cách, không dùng chữ "trần" (dùng "max").
- Thuật ngữ kỹ thuật giữ tiếng Anh, phần giải thích tiếng Việt thường.
- Không bịa số liệu; số nào đo được thì ghi cách đo.
- Máy chủ nhân đang dùng song song: không chạy tool nặng song song.
- Báo cáo cuối ≤ 15 dòng: đường dẫn 2 file, top 5 đề xuất, ảnh Codex có / không.

## Nhật ký

- 2026-12-08: bắt đầu, đọc brief.
- Đọc code chat home, header, composer, home máy, shell 4 tab, ảnh QA v107/Q1 (A21s). Đo: 34.8k dòng Dart, 28 Page, 656 chuỗi vi.
- Xong .planning/RESEARCH-v119-mobile-ux.md (12 đề xuất + Bỏ / ẩn). Tiếp: gen ảnh Codex, rồi HTML.
- Bắt đầu gen 4 ảnh Codex (gen/prompts.txt, ảnh ref a03-inbox + a13-menu-card).
- Xong docs/research/v119-mobile/index.html (wireframe JS, ô chọn, xuất). Ảnh nhúng qua window.V119_IMG (chèn script trước script chính). Tiếp: embed font + check.py.
- check.py ĐẠT (ảnh kiểm ở gen/chk). Chờ Codex gen ảnh (task nền).
- Codex gen 4/4 ảnh (gen/out), chuyển webp vào img/, nhúng base64 (window.V119_IMG). check.py ĐẠT. Ảnh machine-sheet nền sau sai nội dung, đã ghi chú caption.
- Còn: viết report.
