# WIN-DIFFSEL: chọn chữ mức ký tự trong DiffView (phần còn lại của WP-08.P7.4)

- Mục tiêu: trong diff inline ở Changes của app Windows, kéo chuột chọn được chữ theo ký tự qua nhiều dòng, Ctrl+C copy đúng đoạn chọn.
- Spec: SPEC-08a phần P7 (tìm các dòng nói về diff view, chọn chữ, copy). Report trước: `WIN-P7.4-report.md`. Index: `.code_index/win-git.md`, `win-kit.md`, `core-vm-git.md`.
- Có sẵn: kit `diff_model` + `diffview` (`apps/win/src/ui/kit/diff*`), `features/changes/*` (fold, gap, revert block, word marks, F7, menu copy, ghi chú diff). Tìm trong app win xem đã có chỗ nào chọn chữ theo ký tự (code view, terminal, markdown) để dùng chung phần hit-test / tô nền; không viết bản thứ 2.
- Hành vi: kéo = chọn; bấm đúp = chọn từ; bấm ba = chọn dòng; Shift+bấm = nới; Esc hoặc bấm chỗ trống = bỏ chọn; Ctrl+A chọn hết diff của file đang focus; Ctrl+C copy chữ thuần, KHÔNG kèm số dòng, dấu +/-, gutter. Kéo quá mép thì tự cuộn, chỉ chạy khi đang kéo. Hàng gap / header hunk không vào đoạn copy. Đoạn chọn qua cả dòng thêm và dòng xoá thì copy theo thứ tự đang hiện. Khi có đoạn chọn, mục Copy trong menu copy đoạn đó.
- Chữ: vị trí theo grapheme, đúng với tiếng Việt có dấu, CJK, emoji, tab; không cắt giữa ký tự.
- Không phá: bấm dòng để ghi chú, revert block, F7 / Shift+F7, gập / mở. Diff tải lại hoặc đổi file thì đoạn chọn bị bỏ (không trỏ vào dòng cũ).
- Hiệu năng: list ảo hoá giữ nguyên; di chuột khi đang kéo chỉ vẽ lại khi vị trí đổi; diff 20 000 dòng không duyệt toàn bộ mỗi frame; chuỗi copy chỉ dựng lúc copy.
- Logic đoạn chọn (điểm đầu / cuối, dải cột của từng dòng, dựng chuỗi copy, chọn từ) là module thuần có unit test; UI mỏng.
- Phạm vi: `apps/win/src/ui/kit/{diff*,code*}`, `apps/win/src/features/changes/*`, i18n nếu cần, test `apps/win/tests/`. Cấm: `features/{rail,workspace,launch,orbit,agent,inbox}`, `app/root*.rs`, `os/`, `host/`, `term/`, `apps/core` (cần thêm hàm thuần ở core-vm diff thì ghi đề xuất).
- Nhìn thấy được: có, nhưng đang cấm build: ghi CHƯA NHÌN + bước thử tay.

## Nhật ký
- 2026-12-17: dựng diff_select (logic thuần + test), diffview hit/tô chọn, text_sel (kéo / bấm đúp / ba / Shift / Ctrl+C / Ctrl+A / Esc / tự cuộn), nối render + test tests/diff_select.rs. CHƯA COMPILE.
