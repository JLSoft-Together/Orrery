# RELEASE 5.0.0

Ngày 2026-12-24.

Phần từ `## Tiếng Việt` trở xuống là nội dung đăng GitHub (chủ nhân từng yêu cầu chỉ đăng tiếng Việt, bản tiếng Anh giữ trong file).

Nguồn số liệu RAM: `docs/perf/native/baseline-4.1-idle-win.json` (30 + 267 MB) và `soak-native-win.json` (max 167 MB), mỗi bản đo 1 giờ khi ẩn cửa sổ trên cùng một máy Windows, số pane đang mở không giống hệt nhau.

## Tiếng Việt

Orrery 5.0 viết lại toàn bộ app máy tính: Windows và macOS giờ là app native, không còn chạy trên webview. App điện thoại cũng là bản mới hoàn toàn.

> **Đang dùng 4.x trên Windows:** bấm cập nhật ngay trong app là lên 5.0. **Trên macOS:** tải file dmg bên dưới và cài đè một lần, từ 5.0 trở đi app tự cập nhật. Đóng các agent đang chạy trong Orrery trước khi cập nhật.

### Mới
- App native cho Windows và macOS. Trên Windows, RAM khi chạy nền giảm từ khoảng 300 MB xuống dưới 170 MB, bộ cài nhỏ hơn.
- Giao diện mới gọn hơn: cây project và session bên trái, Git, Files ở thanh bên phải, Cài đặt nằm ngay trong cửa sổ chính.
- Chia pane trái, phải, trên, dưới bằng cách kéo tab hoặc session vào mép pane. Tối đa 12 pane, chỉnh được từ 4 đến 16.
- "Mở trong Orrery": đưa session Claude Code hoặc Codex đang mở ở terminal ngoài vào Orrery, để theo dõi và trả lời từ Telegram, điện thoại. Chỉ chạy khi chủ nhân bấm và session đang rảnh.
- Trả lời agent ngay trong thông báo của Windows và macOS.
- Quyền riêng cho từng điện thoại: Chỉ xem, Xem + trả lời, Toàn quyền.
- Link chỉ xem cho các pane đã chọn, từ 30 phút đến 24 giờ, thu hồi bất cứ lúc nào.
- Run: kiểm tra trước khi phát hành, build APK / AAB release và gửi thẳng sang điện thoại đã ghép.
- Telegram: mẫu trả lời soạn sẵn, bấm một lần là gửi vào pane đang chờ.

### Kết nối dễ hơn
- Ghép điện thoại trong một bảng: hiện mã, quét, xong. Không quét được thì dán link ghép.
- Ghép lại cùng một điện thoại không còn tạo thêm dòng trùng.
- Kết nối Telegram còn 3 bước, app tự nhận token vừa copy và tự nối tài khoản.
- Cài đặt chia theo tab, đỡ phải cuộn.

### App điện thoại Orrery Remote 5.0
- Viết lại bằng Jetpack Compose. File tải khoảng 13 MB, trước là 40 MB.
- Khoá app bằng khoá màn hình của điện thoại.
- Lệnh nhanh chạm một lần, hàng phím phụ tự chọn và sắp xếp.
- Màn "Cần bạn" gom câu hỏi đang chờ từ mọi máy tính đã ghép.

### Đã bỏ
- Giao diện cũ, Office 3D và DeepSeek.

### Lưu ý khi nâng cấp
- Session, ghi chú, bố cục, điện thoại đã ghép và Telegram được giữ nguyên. App sao lưu dữ liệu trước lần chạy đầu.
- Cần Windows 10 1809 trở lên, macOS 15 trở lên (bản 4.x chạy từ macOS 11), Android 8 trở lên (bản cũ từ Android 7).
- Cập nhật cả app điện thoại lên 5.0 để có đủ tính năng: Cài đặt > Điện thoại > Hiện mã QR > Chưa có app. Nếu app báo cần ghép lại thì quét mã một lần nữa.
- Windows có thể cảnh báo SmartScreen vì bộ cài chưa có chứng chỉ ký: bấm "More info" rồi "Run anyway".
- macOS chặn lần mở đầu vì app chưa đăng ký với Apple: xem file "Mở lần đầu.txt" trong dmg.

## English

Orrery 5.0 is a full rewrite of the desktop app: Windows and macOS are now native apps with no webview. The phone app is new as well.

> **On 4.x for Windows:** press Update in the app to get 5.0. **On macOS:** download the dmg below and install it over the old version once; from 5.0 on the app updates itself. Close agents running inside Orrery before updating.

### New
- Native apps for Windows and macOS. On Windows, background RAM drops from about 300 MB to under 170 MB, and the installer is smaller.
- A calmer layout: projects and sessions on the left, Git and Files in the right sidebar, Settings inside the main window.
- Split panes left, right, top or bottom by dragging a tab or session to the edge of a pane. Up to 12 panes, adjustable from 4 to 16.
- "Open in Orrery": bring a Claude Code or Codex session from an outside terminal into Orrery, then follow and answer it from Telegram or the phone. Only on your click, and only while the session is idle.
- Answer an agent right from the Windows or macOS notification.
- A role for each phone: View only, View and reply, Full access.
- View-only links for chosen panes, 30 minutes to 24 hours, revoke any time.
- Run: release preflight, release APK / AAB builds, sent straight to a paired phone.
- Telegram: reply templates, one tap sends them to the waiting pane.

### Easier to connect
- Phone pairing in one sheet: show the code, scan, done. If scanning fails, paste the pairing link.
- Pairing the same phone again no longer adds a duplicate entry.
- Telegram setup is down to 3 steps; the app picks up the token you copied and links your account.
- Settings are split into tabs, with less scrolling.

### Orrery Remote 5.0 phone app
- Rewritten in Jetpack Compose. The download is about 13 MB, down from 40 MB.
- App lock using the phone's screen lock.
- One-tap quick commands and an extra key row you can pick and reorder.
- "Needs you" screen with waiting questions from every paired computer.

### Removed
- The classic UI, the 3D Office and DeepSeek.

### Upgrade notes
- Sessions, notes, layouts, paired phones and Telegram are kept. The app backs up its data before the first run.
- Requires Windows 10 1809 or later, macOS 15 or later (4.x ran on macOS 11), Android 8 or later (was Android 7).
- Update the phone app to 5.0 as well: Settings > Phone > Show QR code > No app yet. If the app asks to pair again, scan the code once more.
- Windows SmartScreen may warn because the installer has no signing certificate: click "More info", then "Run anyway".
- macOS blocks the first launch because the app is not registered with Apple: see "Mở lần đầu.txt" in the dmg.
