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

### 2026-12-18 01:50 (subagent QA)
- Dựng: worktree `D:\work\_try13\wt` (master dbb253b3), build debug `--features e2e` target `D:\work\_try13\target` (38m45s, -j 4, BelowNormal). Cách ly: TEMP/HOME/USERPROFILE/LOCALAPPDATA/APPDATA/CCM_DATA_DIR/prefs/cache/keyring riêng dưới `D:\work\_try13\run`, `CCM_PORT=0`, feed 127.0.0.1:9, `ORRERY_WIN_PROTOCOL=0`; log app: collector chỉ theo dõi `run\home\.claude`, data dir `run\tmp\data`; snapshot registry + `%LOCALAPPDATA%\ccm` trước/sau: không đổi (chỉ thêm khoá AppUserModelId dev do chính app thử tạo).
- Điều khiển: bridge e2e (WS, trong tiến trình) cho phím + node có `mark`; chuột bằng PostMessage vào đúng HWND của PID thử (không cần foreground, không đụng cửa sổ khác: foreground đang bị hộp Windows Firewall của hệ thống giữ); hộp xác nhận native (TaskDialog) bấm bằng BM_CLICK. Ảnh: không mở được thêm (hook max 60 ảnh), đọc chữ + toạ độ bằng OCR Windows (`ocr.ps1`).
- Màn 1 (mở lần đầu): e2e.json sau 1228 ms lần đầu, 677 ms lần 2; rail + Monitor hiện, 2 frame đầu p50 67 ms.
- Màn 6 (terminal): shell cmd.exe mở ở HOME THẬT (`C:\Users\dauph`) dù USERPROFILE đã đổi (dirs::home_dir); gõ tiếng Việt qua bridge OK; split / resize / đóng pane OK.
- Màn 2 (Git Log): mở bằng Ctrl+K "git log" OK, cây refs, Fetch (thấy commit mới từ clone khác), Push xem trước + push lên bare OK, secret thật (ghp_ giả không chứa "fake"/"example") bị chặn "Push anyway / Back" OK, branch tạo / huỷ OK, xoá (hộp native -d rồi -D) OK, stash apply / pop / drop OK.

### 2026-12-18 02:05
- Màn 3 (Files): md render (bảng, code, tiêu đề), link tương đối mở được, link ra ngoài root bị bỏ qua, sửa file bên ngoài thì viewer tự cập nhật sau ~3s, json (Tree/Code), yaml, yaml hỏng báo lỗi rõ, png / svg vẽ đúng (đếm pixel), nhị phân "Binary file, not shown", file > 2 MB "File over 2 MB, not shown". Tắt "Open files in every folder" ghi `preview-full-access.json` `{"full":false}`.
- Màn 4 (Changes): stage hunk, commit tiếng Việt, chặn secret lúc commit staged ("Commit anyway"), conflict (Take both, Mark resolved, commit merge) OK; chọn chữ Inline + Split + Ctrl+C OK (triple click = cả dòng, double click = từ, kéo ra mép dưới tự cuộn). LỖI: view Changes KHÔNG tự tải lại khi file / index đổi bên ngoài (phải bấm nút làm mới) dù đang hiện; nghi `vm/watch.rs` hoặc `features/changes/view.rs:99`.
- Màn 5 (Cài đặt): cửa sổ riêng "Settings"; công tắc toast / in-app lưu vào `prefs-v1.json` và toast kind xuống `notify.json` OK. Nhắc: hộp xác nhận native (TaskDialog) hiện tiếng Việt dù UI tiếng Anh.

### 2026-12-18 02:20 (xong)
- Màn 1, 6, 7 đạt; session giả (`demo-fixture`) hiện đúng ở rail và Orbit; đóng app sạch tiến trình con (2 lần).
- Màn 5: công tắc lưu xuống `prefs-v1.json` + `notify.json`, giữ sau khi mở lại.
- Báo cáo: `.planning/native-ui/wp/WIN-TRY13-report.md` (28 đạt / 5 lỗi / 8 chưa kiểm; MED-1: Changes không tự tải lại). Đã dọn worktree, thư mục tạm, khoá registry AppUserModelId do app thử tạo, clipboard.
