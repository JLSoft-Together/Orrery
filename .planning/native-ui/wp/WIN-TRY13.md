# WIN-TRY13: tự bấm thử app Windows thật (chủ nhân 18/12: "tự làm hết đi")

- Mục tiêu: chạy `orrery-win.exe` thật với core thật, cửa sổ thật, bấm chuột và phím, xem ảnh từng màn. Tìm lỗi mà test và ảnh mẫu không thấy. KHÔNG sửa code trong gói này, chỉ báo lỗi có bằng chứng.
- Cách ly BẮT BUỘC: thư mục tạm riêng cho `CCM_DATA_DIR`, `HOME`, `USERPROFILE`, `CLAUDE_CONFIG_DIR`, `LOCALAPPDATA`, `ORRERY_WIN_PREFS_DIR`, `ORRERY_WIN_CACHE_DIR`, `CCM_KEYRING_SERVICE` riêng, `CCM_PORT` trống (không 4317 / 4320 / 4419), feed cập nhật về `127.0.0.1:9`. Xác nhận bằng log / file rằng app không đọc ghi data dir thật trước khi bấm gì. Xem `src/boot/args.rs`, `boot/single.rs`, `docs/env.md`.
- Không đụng: app Orrery đang chạy, `~/.claude` và `~/.codex` thật, emulator, tài khoản GitHub, Telegram, điện thoại đã ghép. Không mở session Claude / Codex thật (tốn token); dùng `scripts/demo-fixture.mjs` cho session giả và pane shell thường.
- Repo thử: tạo repo tạm + remote bare trên đĩa: nhiều branch, tag, stash, merge, conflict, file ảnh / md / json / yaml / svg / nhị phân / lớn, tên tiếng Việt.
- Điều khiển: tìm cửa sổ theo PID của tiến trình mình chạy; gửi chuột / phím CHỈ khi cửa sổ đó đang ở trước (kiểm trước mỗi lần), không thì dừng. Nếu chủ nhân đang dùng máy (có thao tác chuột / phím gần đây qua `GetLastInputInfo`) thì chờ. Chụp đúng cửa sổ đó bằng `PrintWindow`, không chụp cả màn hình. Ảnh gộp sheet, hook giới hạn số ảnh mở: ưu tiên đọc log / trạng thái.
- Màn cần bấm:
  1. Mở app lần đầu: thời gian tới khi bấm được, rail, Monitor.
  2. Git Log: mở từ Ctrl+K, dữ liệu hiện thật, cây refs, Fetch, Push có xem trước lên bare, push khi có secret giả, branch mới / xoá / huỷ, stash apply / pop / drop.
  3. Files: từng loại file, link, sửa file bên ngoài thì tự cập nhật, tắt toàn quyền rồi mở ngoài quyền.
  4. Changes: stage, hunk, commit, conflict, chọn chữ Inline và Split + Ctrl+C, kéo ra mép.
  5. Cài đặt: công tắc thông báo lưu xuống `notify.json` của thư mục tạm, quyền file, đóng mở lại app vẫn giữ.
  6. Terminal shell: gõ tiếng Việt, resize, split, đóng pane.
  7. Đóng app: không còn tiến trình con (`orrery-core`, shell) của app thử.
- Kết quả: bảng từng bước ĐẠT / LỖI / CHƯA KIỂM, ảnh trong `.jin/try13/`, lỗi xếp HIGH / MED / LOW kèm cách tái hiện và log. Report: `WIN-TRY13-report.md`.
- Model: sonnet.

## Nhật ký
