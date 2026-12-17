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
- 18/12: lần theo app cũ. Câu trả lời `confirm.answer` có `data.ok === false` bị cả 3 app bỏ qua (Flutter `store.dart:367`, Android `MachineStore.kt:92`, PWA `RemoteConfirmHost.vue:29`), nên lỗi `secrets` / `stale` sau khi xác nhận phải thành `confirm.ask` lượt 2. Lượt 2 đã chạy thật với `branch.delete`, app cũ hiện được: hướng trong brief dùng được, không sửa Dart / Kotlin.
- Test đỏ trước: 6 / 8 test giao thức đỏ vì secret bị push / commit thẳng; 2 test luồng sạch xanh từ đầu.
- Sửa: `remote/secret_gate.rs` + `secret_gate_text.rs`, setting qua `Host::secret_guard`, `git.commit` lên 60 s. Gateway giả lập: ref / message có chữ `leak` thì hỏi lượt 2.
- Xanh: host-core `remote::` 475 pass, 3 ignored; gateway 16 pass. Không chạy full suite.
