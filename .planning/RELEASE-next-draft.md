# RELEASE bản kế (nháp, hoãn 4.1.2 theo lệnh chủ nhân 2026-12-15)

Release 2026-12-15 (tag v4.1.2): đợt v120 (58 đề xuất) cùng nhánh native UI đã merge vào master. Bản này chưa có APK điện thoại mới, vì máy release (Mac) không có `apps/mobile/android/key.properties`. Pre-release `remote-apk-v4.1.2` dùng lại APK của `remote-apk-v4.1.1`. Build APK mới trên máy có keystore bằng `npm run remote:apk`, rồi thay file trong pre-release đó.

## Tiếng Việt

### Mới
- Bảng Release trong Run: commit từ tag trước, Check, Bump, Build, Gửi ở một chỗ.
- Build APK / AAB release bằng 1 click sau preflight xanh, gửi thẳng tới điện thoại đã ghép.
- QA lab: kịch bản test, theo dõi crash và chụp màn máy adb, điều khiển được từ điện thoại.
- Quyền từng điện thoại: Chỉ xem, Chat hoặc Toàn quyền.
- Link chỉ xem cho các pane đã chọn, 30 phút đến 24 giờ, thu hồi bất cứ lúc nào.
- Điện thoại báo khi 2 project sửa cùng 1 file hoặc máy test bị crash.
- Telegram: cài đặt từng bước, mẫu trả lời, lệnh /load.

### Thay đổi
- Settings gọn và chia nhóm lại.
- Bỏ hẳn giao diện classic, chỉ còn UI mới.

### Lưu ý khi nâng cấp
- Điện thoại đã ghép giữ quyền Toàn quyền. Muốn giới hạn thì đổi ở Settings, Điều khiển từ xa.
- App điện thoại cần bản mới để hiện nút bị khoá theo quyền. Bản cũ vẫn chạy, máy tính vẫn chặn lệnh không đủ quyền.

## English

### New
- Release board in Run: commits since the last tag, Check, Bump, Build, Send in one place.
- One-click release APK / AAB build after a green preflight, sent straight to a paired phone.
- QA lab: test scenarios, crash watch and screenshots on adb devices, also driven from the phone.
- Per-phone roles: View, Chat or Full.
- Read-only share link for chosen panes, 30 minutes to 24 hours, revoke any time.
- Phone alerts when two projects edit the same file or a test device crashes.
- Telegram: guided setup, reply templates, /load.

### Changes
- Settings regrouped and simpler.
- The classic UI is removed; only the new UI remains.

### Upgrade notes
- Paired phones keep the Full role. Limit them in Settings, Remote control.
- The phone app needs its next build to grey out locked actions. Older builds still work and the desktop still refuses actions the role does not allow.
