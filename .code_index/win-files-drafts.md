# win-files-drafts: bản nháp khôi phục chữ chưa lưu

- Core `core-desk/src/preview/drafts.rs` (đăng ký từ `ipc_files`, typed `ui-api/src/files`): `ccm:draft-write|list|read|delete`, cần cap `history`. Mỗi nháp 1 file `<data>/drafts/<sha1(rootKey(real))>-<owner>.json` (0600, thư mục 0700, temp + rename). Max 2 MiB / file, max 50 nháp. `write` / `read` / `list {path}` kiểm path trong write roots (file đã mất thì kiểm thư mục cha); `list {}` trả mọi nháp (chỉ metadata).
- Tỉa: chỉ theo metadata file, khi list và write (không tỉa khi `exit: true`). Owner trong `live` không bao giờ bị xoá. Quá 14 ngày chỉ xoá khi marker `.seen` đã hơn 24 giờ; marker tạo khi `list` nhận `seen: [owner]`, bị xoá khi write mới. Vượt 50: bỏ nháp đã hiện trước, cũ trước.
- `owner` = 16 hex mỗi editor. `seq` đếm trong process (không theo đồng hồ); write / delete cũ hơn bản đang lưu trả `stale`. Delete phải kèm `seq`. `baseHash` core tự tính từ đĩa khi mtime còn bằng `baseMtime`, không thì giữ hash cũ (rỗng = coi như đã đổi). `list {path}`: nội dung trùng đĩa và owner không sống thì xoá.
- Win `features/files/drafts/`: `mod.rs` (`DraftState` trong `EditState`; ghi sau 2 s ngừng gõ, max 10 s; IME thì hoãn), `queue.rs` (FIFO 1 job, job có `then` chỉ chạy khi write ok, set owner sống / đã claim, lý do bị từ chối), `offer.rs`, `list.rs`. `app/drafts.rs`: banner lúc mở app, core chưa sẵn sàng thì thử lại 2 s.
- Khôi phục: kiểm `offerable` lúc bấm và trong `draft_apply`, claim nháp cũ, owner mới, ghi nháp mới xong mới xoá nháp cũ. File đĩa đã đổi: đặt `EditNote::Conflict`.
- Secret: một luật `core_store::secret::is_secret_path` (win qua `core_vm` re-export; core kiểm cả path hiển thị lẫn path thật). Secret / quá 2 MiB: banner `files-draft-off`; quá lớn thì giữ nháp cũ.
- Thoát: LUÔN ghi nháp mọi editor dirty, `approved` không có nghĩa là Bỏ. Chỉ xoá khi Lưu hoặc người dùng bấm Bỏ (`proceed`, banner, dialog). Nháp chưa có bản trên đĩa ghi trước, max 200 ms.
- Update / relaunch: core tắt trước app nên `lifecycle::flush_drafts` gửi `ccm:editor-draft-flush`, chờ reply max 1 s rồi mới `shutdown()`.
- `ccm:editor-dirty` lỗi thì gửi lại sau 1 s (`closing::report`).
- Test: `core-desk` `preview/drafts_tests.rs`, `host-core` `lifecycle/tests.rs`, win `tests/files_drafts*.rs`. Chuỗi `i18n/dr`.
