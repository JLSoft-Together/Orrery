# PUSH-PHONE11: push từ điện thoại phải quét secret

- Lỗi: `branch.push` (điện thoại Flutter `branches_page.dart:146`, Android `BranchesViewModel.confirmPush`, máy tính ghép đôi nếu có) đi qua `host-core/src/remote/viewer_map.rs:125` -> `ccm:git-push`, không gửi `scan` nên core không quét. Tương tự cho `git.commit` (`viewer_map.rs:114`): kiểm và vá cùng cách.
- Hướng: vá ở host-core, không cần app điện thoại mới.
  - Host tự thêm `scan` theo setting `ccm.secretGuard` của máy tính (mặc định bật khi chưa đặt), bỏ qua giá trị `scan` do điện thoại gửi: điện thoại không được tự tắt quét.
  - Bị chặn vì secret thì trả `needsConfirm` (cơ chế có sẵn, `outcome` `viewer_map.rs:268`, app cũ đã biết hiển thị), chữ theo ngôn ngữ, nêu số chỗ và tối đa vài `đường dẫn:dòng` + loại. KHÔNG gửi đoạn chữ trùng, kể cả đã che (secrets never leave the machine).
  - Xác nhận xong thì push đúng hash đã bị chặn (`head`), `scan:false`; có commit mới thì `stale`, hỏi lại từ đầu. Mã xác nhận dùng 1 lần, gắn với máy + session + repo + ref + hash, có hạn.
  - `stale`, `partial`, quét lỗi: phải hiện thành lỗi / xác nhận, không thành "đã push". Kiểm `viewer_api.dart:92` và phía Android đọc `data.ok == false` thế nào; nếu có bản app coi là thành công thì host phải trả dạng lỗi app đó hiểu.
- Đọc trước: `viewer*.rs`, `role.rs`, `docs/remote-integration.md`, `docs/core-principle.md` mục 7, `apps/android/tool/gateway/src/viewer.rs` (bản giả lập, giữ khớp).
- Phạm vi: `apps/core/crates/host-core/src/remote/**`, gateway giả lập, doc. Chỉ sửa Dart / Kotlin khi chứng minh được app hiểu sai. Cấm `apps/win/**`, `core-desk/**`.
- Tiêu chí: test đỏ trước; role view / chat vẫn bị từ chối; không lộ secret trong phản hồi, log, push notification; luồng xác nhận push cũ giữ nguyên.
- Model: opus (bảo mật). Report: `PUSH-PHONE11-report.md`.

## Nhật ký
