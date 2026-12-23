## MAC-A2: Trang Kết nối, sheet ghép điện thoại, Telegram 3 bước
- Mục tiêu: Settings mac có trang Kết nối như Windows bản K1.
- Đọc: `.planning/HANDOFF-2026-12-23-1400-mac.md` mục 3b, `.planning/PLAN-connect-simple.md` (K1 mục 1 đến 5), wireframe `.planning/wireframes/connect-simple.html`, chuỗi `apps/win/i18n/k1/`, code mẫu `apps/win/src/features/settings` và commit `ba743624` (`git show --stat ba743624`), contract trong `docs/remote-integration.md`.
- Phạm vi: `apps/mac/Sources/FeatureSettings/**`, phần Router dẫn tới sheet ghép / Telegram (palette, empty state), test tương ứng. Code hiện có: `SettingsPagesConnect.swift`, `Setup/PhonePairing.swift`, `SetupViews/RemoteViews.swift`.
- Cấm đụng: `apps/win`, `apps/core` (cần đổi thì dừng, báo main), `FeatureRail`, `FeatureInbox`, `FeatureWorkspace`, `FeatureGit`, `FeatureAgentTools`, `AppShell/Core`.
- Tiêu chí:
  1. Settings > Kết nối: 4 thẻ Điện thoại, Telegram, Thiết bị Android, GitHub; mỗi thẻ 1 dòng trạng thái (icon + chữ + màu) + 1 nút chính. Phần Remote cũ gập dưới "Quản lý", không mất chức năng nào đang có (relay, push, Firebase, share link, thu hồi máy, trang APK).
  2. Sheet ghép: bật Remote bằng 1 nút ngay trong sheet, chọn quyền (mặc định Toàn quyền, gửi `role` trong `ccm:remote-pair-start`), "Dùng ngoài mạng nhà", Copy link ghép, tab "Chưa có app" có QR tải APK. Core đã hỏi xác nhận thì app không hỏi lại.
  3. Telegram 3 bước, `ccm:telegram-check-token`: chỉ đọc clipboard khi cửa sổ lấy lại focus và sheet đang ở bước nhập token, chỉ nhận chuỗi đúng dạng token bot, luôn che token, không log. Token đúng thì tự ghép; ghép xong tự bật nhận lệnh + gửi 1 tin thử. Còn lại trong "Tuỳ chọn thêm"; nhóm theo project chọn từ danh sách.
  4. Kết quả check token / pair về muộn của lần trước bị bỏ; đóng sheet thì dừng pair đang chờ như Windows.
  5. Không còn "Relay", "LAN", "view / chat / full" trong chuỗi cho user (en + vi), gồm cả chuỗi cũ của mac.
  6. Lối vào phụ dẫn về cùng sheet. Tìm trong Settings vẫn ra các mục đã dời.
- Test: model thuần + snapshot trang, sheet ghép (đủ trạng thái), sheet Telegram từng bước.
- Nhìn thấy được: có (snapshot test thay cho chạy app).
- Báo cáo: `.planning/wp/MAC-A2-report.md`
