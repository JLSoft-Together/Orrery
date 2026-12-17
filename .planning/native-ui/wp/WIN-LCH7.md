# WIN-LCH7: Tiếp tục session + hàng mở nhanh ở form mở pane (LCH-007, LCH-008)

- Mục tiêu: form launch Windows có (a) mục "Tiếp tục session" của project đã chọn: session đã kết thúc, chọn để resume trong pane mới; (b) hàng mở nhanh: dev URL, Trình duyệt, Mở file, Thay đổi (khi có repo), Git Log, Duyệt thư mục, Home.
- Spec: SPEC-08a dòng 592, 593. Nguồn web: `apps/web/src/features/workspace/components/LaunchPicker.vue:158-160, 335-385`. Index: `.code_index/win-launch.md`, `win-tools.md`, `win-git.md`.
- Có sẵn: win `features/launch/{view,model,parts,extras,extras_parts,template_form}.rs`, `app/root_launch.rs`; trang Lịch sử win (`features/history/view.rs::HistoryEvent`) và mac (`apps/mac/Sources/Router/AppModel+HistoryResume.swift`: lệnh `claude --resume <id>` / `codex resume <id>`, kiểm id an toàn, đã mở thì focus pane cũ). Tái dùng đường resume của Lịch sử nếu win đã có; kênh resume list tìm trong `ui-api` / `core-desk` / `host-core` (nguồn mà LaunchPicker.vue gọi).
- Luật: session id + cwd phải qua kiểm an toàn trước khi thành lệnh; session đang chạy không hiện ở danh sách; danh sách max 8 hàng + "xem thêm"; tải nền, có trạng thái đang tải, rỗng, lỗi + thử lại; đổi project nhanh thì kết quả cũ bị bỏ (seq). Resume chỉ mở pane khi chủ nhân bấm, không gửi prompt. Mục nào win chưa có đích (vd Trình duyệt đang khoá) thì hiện disabled kèm lý do, không dựng đích mới. Duyệt thư mục dùng `HostUi` pick folder sẵn có, không chặn thread UI.
- Bàn phím: mũi tên đi qua các hàng mới, Enter chạy, Esc như cũ.
- Phạm vi: `apps/win/src/features/launch/*`, `apps/win/src/app/root_launch.rs`, test `apps/win/tests/`. `app/root.rs` / `app/root_ops.rs` do agent rail giữ: cần dây thì ghi report.
- Nhìn thấy được: có. Dùng harness scene sẵn có (`apps/win/tests`, tìm `scene_shots`) chụp form launch dark + light vào `docs/qa/native/win/LCH7/` nếu được; không thì CHƯA NHÌN.

## Nhật ký

- 2026-12-17: dựng xong logic resume + hàng mở nhanh (resume.rs, quick.rs, quick_view.rs), LaunchRequest.resume, test; CHƯA COMPILE; cần patch root_ops.rs (xem report).
