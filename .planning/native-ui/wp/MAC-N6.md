# MAC-N6: vá các mục còn thiếu sau vòng soát 2 (mac, 2026-12-23)

Luật chung bắt buộc: `.planning/native-ui/mac-kit/rules.md`. Căn cứ: `.planning/native-ui/GAP-mac-round2.md`. Không sửa `apps/win`, không sửa `apps/core` trừ `crates/ffi-swift`.

1. Compact cho pane agent (`apps/win/src/features/agent/prefill.rs:148`): danh sách file handoff, xem trước, 3 nút. Mọi nút CHỈ điền chữ vào ô nhập / pane, KHÔNG kèm Enter, giống `Step::Fill` của Windows. Đường vào: menu header pane, menu rail, palette.
2. Thanh Problems quét lỗi từ output terminal shell (`apps/win/src/term/problem_scan.rs`), dùng FFI `terminal_problems` đã có (`ffi-swift/src/term_problems.rs`). Có giới hạn dòng, giãn nhịp, không quét pane agent nếu Windows không quét, dừng khi pane đóng.
3. Hộp công cụ JWT / Base64 / URL / thời gian / đếm / UUID (`apps/win/src/features/devtools/view.rs`, `apps/win/src/vm/devtools.rs`). Viết logic thuần Swift trong 1 file có test theo đúng ca test của bản Rust. Không lưu, không log chữ nhập vào. Đường vào: palette và menu Công cụ.
4. Menu rail: gộp nhóm / tách / chuyển nhóm / bỏ chọn hàng loạt, Nguồn context (`apps/win/src/features/rail/menu.rs:52`).
5. Công tắc thông báo phản chiếu ngược khi core đổi (`apps/win/src/vm/notify_sync.rs` `mirror`), không tạo vòng lặp gửi qua lại.
6. Công tắc trong Settings không có tác dụng: keyHints, minimap, shellDone + số giây, agentShim, fileIcons, dust, foldMerged, devPreviewAutoOpen, contextWarn, costWarn, budget, công tắc cột "app", âm thanh. Với từng cái: có chỗ hiển nhiên để nối trên mac và nhỏ thì nối (có test); không thì ẩn khỏi Settings mac và khỏi kết quả tìm trong Settings, giữ nguyên giá trị đã lưu và backup. Không để công tắc nào hiện mà không có tác dụng. Ghi bảng quyết định vào GAP-mac-round2.md.
7. Thả file khi không có terminal đang focus: cho chọn pane nhận như Windows (`apps/win/src/app/root_drop.rs`).
8. Hai hàng kiểu nối hệ thống: nếu `ws_wake` từ điện thoại / MCP không tới được Swift thì ghi rõ cần core làm gì, không tự sửa core.
