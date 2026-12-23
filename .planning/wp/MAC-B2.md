# MAC-B2: pane tạm nghỉ, nhóm focus, tab Files, link, dừng tìm

Model: opus (gõ chữ vào pane từ xa, concurrency). Cây: worktree `/Users/jin/work/web/Orrery-mac-b2`, nhánh `wp/mac-b2`. Báo cáo: `MAC-B2-report.md`.

## Việc, theo thứ tự ưu tiên
1. **Pane tạm nghỉ (parked) nhận chữ** từ điện thoại, MCP `send_to_session`, Telegram. Hiện `agent_pane`, `session_panes`, `live()` từ chối pane parked (`.code_index/ws-requests.md:11`, `mac-app-wire.md:33-40`). Cần: đánh thức pane rồi giao chữ khi agent đã sẵn sàng, dùng cơ chế prefill / `wake_waiting` có sẵn. Giữ nguyên quyền từng đường (vai trò điện thoại, chat đã ghép, MCP không tự gửi Enter), không gõ vào câu hỏi quyền, không gõ 2 lần, có max thời gian chờ và báo lỗi khi agent không lên. Nếu việc này buộc đổi luật trong `docs/core-principle.md` thì DỪNG mục này và ghi báo cáo.
2. **Pane mở từ điện thoại / Telegram / link vào nhóm đang focus**, không phải nhóm đầu. Yêu cầu có chỉ rõ tab / nhóm thì theo yêu cầu.
3. **File do agent mở** (`open_file`, nhiều file cùng thư mục): mỗi file đến đúng tab / được mở thêm, không thay file đang xem, không mất chữ chưa lưu (`FeatureFiles/Model/EditorDesk.swift`).
4. **Nhiều link bấm dồn** khi bản khác đang chạy: chuyển đủ, đúng thứ tự, max như hàng đợi hiện có (`AppShell/Links/LinkIntake.swift::launchArgs`, `host-core` instance). Giữ tương thích với bản đang chạy chưa cập nhật.
5. **Dừng tìm trong file** huỷ thật ở core, không chỉ bỏ kết quả. Lệnh thêm vào core phải nhỏ; nếu cần đổi contract kênh thì làm kiểu thêm field, Windows cũ không vỡ.
6. **Id pty của pane mở từ app** (core biết sau khoảng 400 ms): chỉ làm khi sửa nhỏ và có test chứng minh lợi ích, không thì ghi lý do bỏ.

## Phạm vi
Được: `apps/mac/Sources` (trừ `E2EBridge`, `AppShell/E2E`), `apps/mac/Tests`, `apps/core/crates/{host-core,ffi-swift,core-desk,core-remote-proto,layer-rules}`.
Cấm: `apps/win`, `apps/e2e-native`, `E2EBridge`, `ffi-swift/src/e2e*`, `e2e-host`, `e2e-proto` (gói B1). Core đổi hành vi thì `apps/win` phải vẫn biên dịch được theo đọc code; ghi mục báo Windows.

## Kiểm
- Mỗi mục có test, đỏ trước xanh sau khi logic test được. Mục 1 có test cho từng đường và các ca từ chối.
- `mac-core.mjs`, `swift build --build-tests -j 4`, test các target đã đổi, cargo test + clippy `-D warnings` crate đã đổi, `lint-ui-strings`, `lint-feedback`, `native-arch-check`. KHÔNG chạy app.

## Nhật ký
- Mục 1 xong: `workspace/service/waking.rs`, 12 test + 1 test wired Telegram; tắt `can_wake` thì 9 test đỏ.
- Mục 2 xong: `Acts::at_focus` + `savedWorkspace.active` là key pane.
- Mục 3 xong: `Router/AppModel+AgentFiles.swift`, 2 test Swift đỏ rồi xanh.
- Mục 4 xong: `instance.rs`, `links.rs`, `LinkIntake.late`; test core và Swift đỏ rồi xanh.
- Mục 5 xong: `core-desk/preview/searches.rs`, `FinderModel`; 2 test Swift đỏ rồi xanh.
- Mục 6 bỏ, lý do ở báo cáo.
