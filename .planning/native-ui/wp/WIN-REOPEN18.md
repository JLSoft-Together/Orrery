# WIN-REOPEN18: đóng cửa sổ rồi không mở lại được (chủ nhân báo 18/12)
Nguyên văn: "khi anh close thoát giao diện Orrery, thì ở tray icon không mở lại giao diện được nữa, search mở thì báo cổng đang được dùng. window nhá. thêm vào để fix cho anh".

## Đã biết (main đọc code)
- Chủ nhân đang dùng Tauri 4.1.0. Nguyên nhân ở đó: `show_main` dùng `get_webview_window("main")`, Tauri trả `None` khi cửa sổ có thêm webview con (pane web), nên tray bấm không làm gì; và `start_serve` chạy trước single instance nên mở lần hai báo cổng bận. Bản Tauri đóng băng, KHÔNG sửa, không build.
- Việc của gói: bảo đảm bản native KHÔNG có lỗi tương tự. Chỗ nghi trong `apps/win`:
  1. `app/os_hub.rs` `pump_os` (và `pump_wake`, `app/host_pump.rs`): một lần `update_in` lỗi là `break`, tray và lần mở thứ hai chết vĩnh viễn tới khi tắt process. GPUI trả lỗi cả khi cửa sổ đang được mượn (lồng nhau), không chỉ khi đã đóng. Chỉ được dừng khi entity / cửa sổ thật sự mất; lỗi tạm thì thử lại, không nuốt sự kiện.
  2. Cửa sổ chính bị đóng hẳn mà process còn sống (kể cả khi còn cửa sổ Settings / compact): ShowMain phải mở lại hoặc app phải thoát gọn. Kiểm mọi đường ra khỏi trạng thái đó.
  3. `boot/mod.rs` `preflight`: cổng bận là báo lỗi và thoát ngay. `single::release()` chạy khi quit có thể trước khi core nhả cổng (core dọn tới 5s), nên thoát rồi mở lại ngay sẽ báo "cổng đang bị chiếm". Nhả khoá instance SAU khi core dừng xong, và preflight chờ cổng có deadline khi vừa có bản khác thoát. App lạ giữ cổng thật thì vẫn báo rõ như cũ.
  4. Mở lần hai khi bản đầu đang khởi động (chưa publish) hoặc đang ẩn: phải hiện cửa sổ cũ, không báo lỗi.
  5. `visibility::reveal`: cửa sổ vừa ẩn vừa minimize, đang maximize, nằm ngoài màn hình (rút màn phụ) phải hiện đúng và lên trước; bên gọi lần hai cần nhường quyền foreground (`AllowSetForegroundWindow`) để không chỉ nháy taskbar.
  6. Explorer khởi động lại: icon tray thêm lại và bấm vẫn mở (`TaskbarCreated` không tới cửa sổ `HWND_MESSAGE`; kiểm, sai thì sửa).
- Vùng file: `apps/win/src/boot/**`, `window/{visibility,close,frame,core_boot,main_win}.rs`, `app/{os_hub,host_pump}.rs`, `os/win/tray.rs`, `apps/core/crates/core-instance/**`, test mới. KHÔNG sửa giao diện (gói OP3 làm sau gói này).
- Test đỏ trước cho 1, 3, 4. Rồi bấm thật trên bản debug trong môi trường cách ly (xem cách dựng ở `WIN-TRY13-report.md`): đóng X rồi tray trái, tray menu Mở, mở exe lần hai; lặp 5 lần; với pane terminal, Settings, compact đang mở; quit rồi mở lại ngay; giết Explorer thì KHÔNG làm trên máy chủ nhân, dùng cách gửi message vào cửa sổ của bản thử. Ghi PID, hwnd, hiện / ẩn từng bước.
- Không đụng app Orrery thật, cổng 4317 / 4320 / 4419 / 4437, `%LOCALAPPDATA%\ccm`, keyring thật. Dọn process thử theo PID + giờ bắt đầu.
- Model: opus. Report: `WIN-REOPEN18-report.md`.

## Nhật ký
- 18/12: đọc xong brief, luật, code; build bản gốc để tái hiện trước khi sửa.
- 18/12 03:40: core-instance: test đỏ 3/3 rồi xanh (chờ bản đầu publish, chờ bản cũ thoát, nhường foreground). Bấm thật bản gốc: mở lần hai lúc đang khởi động báo 'không trả lời' (2/2), cửa sổ ngoài màn hình không kéo về, cửa sổ tray không phải top-level.
- 18/12 04:05: apps/win: test đỏ rồi xanh cho pump tray bị bận; sửa pump, X, reveal, tray top-level, preflight chờ cổng, publish sớm. Đang build để bấm thật.
- 18/12 03:52: bấm thật bản sửa: vòng 5 lần, pane, compact, Settings, quit rồi mở ngay 9/9, kill, cổng bị app lạ giữ đều đạt; foreground chưa kiểm được vì hộp Windows Update đang giữ foreground.
- 18/12 04:15: chạy tiếp sau khi máy khởi động lại; foreground đạt ở lần mở exe lần hai 2/2; đã dọn thư mục, process, khoá registry thử; đang chạy nốt test + clippy.
- 18/12 04:22: test 72 + 88 + 17 + 32 + 10 xanh, clippy sạch, đã viết report. Xong.
