# WP-09.7@win (đợt 2) Snapshot scene win khớp mac

- Mục tiêu: scene snapshot win đủ cặp với mac (`MAC-09.7-report.md`: 13 scene x 3 theme core, vi + en longText, 66 baseline, chủ nhân đã duyệt 17/12) để chủ nhân duyệt ảnh các gói win đêm nay đang "CHƯA NHÌN": rail (P4.7: ô lọc, menu project, vạch kéo), board (P4.5: thẻ, Done, menu thẻ), inbox (P4.9: thẻ chọn, ô trả lời), launch (P5.10: project switcher, layouts dialog, restore picker, close confirm, agent choice), DiffView inline (P7.4: fold, gap, word mark, block hiện tại), git diff, compact (P4.6 nếu đã có trong tree).
- Khởi điểm: `WIN-09.7-report.md` (đợt 1: `apps/e2e-native/scenarios/shots/scenes.json`, `apps/e2e-native/lib/shots.mjs`, scene win 5 cái). Dùng chung `scenes.json` với mac: thêm scene còn thiếu phía win với đúng tên mac; scene chỉ win thì tên `win-*`.
- Cách chụp: offscreen / test harness GPUI như đợt 1 (không mở cửa sổ đè app chủ nhân, không đụng app 4317). Fixture dữ liệu cố định (clock tiêm, không phụ thuộc giờ thật).
- Phạm vi: `apps/e2e-native/**` (phần win + scenes.json thêm scene), `apps/win/tests/shots*` / harness snapshot win, baseline ảnh vào nơi đợt 1 dùng. Được thêm hàm `fixture` nhỏ trong `apps/win/src/features/*` chỉ khi không có cách tiêm dữ liệu khác (ghi rõ, không đổi hành vi).
- Cấm: logic tính năng trong features/*, apps/mac, wp-status.json, PROGRESS.md. P4.6 vừa xong (chưa commit), đừng sửa file của nó.
- Lệnh: `node apps/e2e-native/lib/shots.mjs` (hoặc lệnh đợt 1), `cd apps/win; cargo test --locked -j 8 <snapshot test>`. Ổ F > 20 GB.
- Ảnh baseline mới: chờ chủ nhân duyệt; tạo thêm 1 trang sheet `docs/qa/native/win/1217-sheet.png` (dùng `node ~/.claude/jin/scripts/img-sheet.mjs <thư mục> --out ...`) gom ảnh để chủ nhân duyệt nhanh.
- Report: `.planning/native-ui/wp/WIN-09.7b-report.md` (danh sách scene, ảnh, scene chưa chụp được + lý do).

## Nhật ký
- 17/12 AUDIT: win chua co seed adapter; dung harness test tests/scene_shots.rs (GPUI qa-shot, cua so hidden offscreen) + tests/scene_support/*, scenes.json them platforms win + 13 scene win-*
- 17/12 BUILD: tests/scene_shots.rs + tests/scene_support/{mod,pages,launch}.rs (24 scene harness, cua so qa-shot dat x=-30000, show:false cho anh trang nen bo); 165 anh lan 1, sua scene trung (diff-inline/board-note/agent-choice) bang hook after
- 17/12 NODE: lib/shots-win.mjs (captureWin) + shots.mjs --harness; scenes.json platforms [mac,win] + 13 win-*; node --test 26/26 xanh
- 17/12 BLOCKED tam: host-core disk/clean (agent khac sua) vo compile, cho build lai
- 17/12 DONE: 165 anh baseline + sheet docs/qa/native/win/1217-sheet.png, report viet
