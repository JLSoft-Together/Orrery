# RELEASE 4.1.1

Release 2026-12-14 (tag v4.1.1): bản sửa lỗi trên 4.1.0, cherry-pick `6a95fff6` từ `feat/new_engine_ui` sang nhánh `release/4.1.1` từ master. Orrery Remote giữ 4.0.11 (app điện thoại không đổi), pre-release `remote-apk-v4.1.1` dùng lại APK của `remote-apk-v4.1.0`.

## Tiếng Việt

### Sửa lỗi
- Telegram: nhắn bot không còn báo "Orrery chưa sẵn sàng (cửa sổ đang đóng?)" khi session đang mở; tin nhắn vào được session ngay cả khi chưa mở tab Workspace.
- Telegram: "Nhận lệnh" mặc định bật khi đã có token và tài khoản ghép, và giữ nguyên sau khi mở lại app.
- Điện thoại: quét mã QR là ghép xong, không còn hộp duyệt trên máy tính; mã sống 10 phút; ghép sai trong mạng nhà không bị chặn IP.
- Điện thoại: danh sách pane không còn trống sau khi ghép.
- Điện thoại: bấm "Thêm điện thoại" tự bật điều khiển từ xa.
- Cài app điện thoại: APK lấy từ GitHub Release đã ký, máy nào chạy project cũng cài cùng một bản.
- Terminal: quay lại session sau một lúc không còn bị đen hoặc xé hình.

### Lưu ý khi nâng cấp
- Nhận lệnh Telegram tự bật sau khi nâng cấp nếu bot đã ghép. Hai máy Orrery dùng chung một bot sẽ tranh nhau nhận lệnh: tắt "Nhận lệnh" ở máy không dùng.

## English

### Fixes
- Telegram: messaging the bot no longer answers "Orrery is not ready (window closed?)" while a session is open; messages reach the session even before the Workspace tab opens.
- Telegram: receiving commands is on by default once a token and paired account exist, and the choice survives a restart.
- Phone: scanning the QR pairs at once with no approve dialog on the desktop; the code lasts 10 minutes; failed tries on the home network never block the IP.
- Phone: the pane list is no longer empty after pairing.
- Phone: "Add phone" turns remote control on by itself.
- Phone app install: the APK comes from the signed GitHub Release, so every machine installs the same build.
- Terminals: coming back to a session after a while no longer shows a black or torn terminal.

### Upgrade notes
- Telegram receiving turns on after the upgrade when the bot is already paired. Two Orrery machines on the same bot compete for commands: turn "Receive commands" off on the one you do not use.
