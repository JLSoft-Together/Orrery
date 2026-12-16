# G3: QA tay còn treo (không chặn phase)

Chủ nhân chốt 16/12/2026: main tự nghiệm thu WP sang `done` khi test agent xanh và đã soát (comment, phạm vi file, ngoại lệ core principle). Phần cổng (QA tay, chạy trên Windows, E2E) ghi ở đây, không chặn `wp-next`. Hỏng mục nào thì mở WP sửa riêng.

| WP | Nền tảng | Việc tay / máy thật còn lại | Nguồn | Kết quả |
|---|---|---|---|---|
| WP-05.3 | Win | MessageBoxW thật, panic hook `abort` + `crash-<ts>.txt`, mutex plugin + `WM_COPYDATA`, exe lần 2, ma trận WP-10.1, E2E `shell-crash-recover`; thống nhất prefix `crash-` / `panic-` | `.planning/native-ui/wp/WP-05.3-report.md` | chưa |
| WP-05.5 | Win | Confirm, pick / save, clipboard text / PNG, open url / reveal; E2E smoke G3 | `.planning/native-ui/wp/WP-05.5-report.md` | chưa |
| WP-05.4 | Win | Ẩn / hiện qua tray, toast lần đầu, scale màn, caption Win11; checklist DPI 6 dòng | `.planning/native-ui/wp/WP-05.4-report.md` | chưa |
| WP-04.7 | Win + Mac | Tray / menu 2 locale | `.planning/native-ui/wp/WP-04.7-report.md` | chưa |
| WP-06.1 | Mac | Đóng = ẩn, Dock reopen, khôi phục vị trí, rút màn ngoài, compact, Settings nhớ cỡ, `--hidden`, menu không bị SwiftUI ghi đè trong app thật; E2E `window-restore` | `.planning/native-ui/wp/WP-06.1-report.md` | chưa |
| WP-02.16 | Mac | Instruments / os_signpost trên app thật, cửa sổ ẩn, 2 000 event/s | `docs/perf/native/s6-real.md` | chưa |
| WP-10.4 | Mac | Keychain 3 trường hợp (SPEC-10 mục 4.3), cài `Orrery` + `Orrery Preview` song song, `external-paths-check.mjs` sau khi đổi thư mục cài; icon Preview | `.planning/native-ui/wp/WP-10.4-report.md` | chưa |
| WP-03.9 | Mac | Phía Swift: header vào xcframework, `PaneFeed`, XCTest, bench Swift; đo `pause_read` nhiều pane | `.planning/native-ui/wp/WP-03.9-report.md` | chưa |
| FFI-SHELL | Mac | Nối Swift: thay `DefaultsBoundsPort` bằng `appearanceBounds` / `setAppearanceBounds` (cẩn thận core giữ `look` trong RAM có thể ghi đè, xem win `look.rs:50`), Settings "Khởi động cùng máy" gọi `launchAgent*` | `.planning/native-ui/wp/FFI-SHELL-report.md` | chưa |
| WP-06.2 | Mac | About panel, notice có action, Cmd+Q confirm khi có session, clipboard text/ảnh, mở link, Reveal in Finder, badge Dock + bounce; nối `revealPane`, `window_background`, Settings page | `.planning/native-ui/wp/WP-06.2-report.md` | chưa |
| WP-05.6 | Win | Tray thật: click trái / phải, từng mục, `TaskbarCreated`, icon PNG 16-32 các DPI, đổi theme taskbar, Start with Windows đổi HKCU Run, gate không chớp; E2E đọc model tray; quyết định giữ Win32 thuần thay `tray-icon` | `.planning/native-ui/wp/WP-05.6-report.md` | chưa |
| WP-06.7 | Mac | Menu đủ mục + phím (Cmd+T/D/W/Shift+T), đổi en/vi dựng lại, Cmd+W hết tab ẩn cửa sổ, Reopen xám, Focus check, chặn ws* khi palette mở, Cmd+C/V terminal; phím mới (prompts Cmd+Shift+P, jump không có Cmd+J) chủ nhân ok 16/12; id registry chưa có handler đang disabled | `.planning/native-ui/wp/WP-06.7-report.md` | chưa |
| WP-10.4 win | Win | `cargo test -p host-core autostart::win_io` trên Windows, build `apps/win` default features; bật Start with Windows: `reg query` ra `"exe" --hidden`, Task Manager Enabled; tắt ở Task Manager thì không tự bật lại; AUMID Preview / Stable / Debug khác nhau | `.planning/native-ui/wp/WP-10.4-win-report.md` | chưa |
| WP-06.3 | Mac | App thật: Monitor / rail cập nhật không nhảy về trống; S6 mục 1-3 trên core-vm thật ghi `docs/perf/native/s6-replay-mac.csv`, không resync khi chạy thường; ẩn / hiện chỉ 1 full frame; cần WP Rust thêm hàm async nhận `CancelToken` | `.planning/native-ui/wp/WP-06.3-report.md` | chưa |
| WP-06.5 | Mac | Mở lạnh `open "agent-monitor://open?agent=claude&cwd=/tmp"`, link focus / menu / snooze khi app chạy, link hỏng không làm gì, Preview + bản chính hỏi "Thoát và mở" (`scripts/instance-matrix.mjs`), Tauri 4.1 đang chạy ra `instance.legacyRunning`; R1A-32 `setDefaultApplication` chưa làm | `.planning/native-ui/wp/WP-06.5-report.md` | chưa |
