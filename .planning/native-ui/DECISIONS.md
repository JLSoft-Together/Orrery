# DECISIONS: đổi engine UI sang native

Nguồn: chủ nhân trả lời 2 vòng (09/12/2026). Vòng 2 qua trang `https://orrery.jinvu.vn/migrate-engine/`.

| # | Câu hỏi | Chốt | Hệ quả cho plan |
|---|---|---|---|
| V1-1 | Engine Windows | **GPUI** + gpui-component, pin git rev repo Zed | Rust thuần, gọi crate core trực tiếp |
| V1-2 | Chiến lược | **Strangler có webview fallback** | Phần chưa port mở trong webview; port xong gỡ |
| V1-3 | Phần giữ webview lâu dài | **Browser pane, Layout / Flutter preview, Disk treemap** | Cần webview host bền vững trên cả 2 nền tảng |
| V1-4 | Thứ tự nền tảng | **Song song Windows + macOS mỗi phase** | Mỗi gói việc có 2 nửa Win / mac, nghiệm thu cùng lúc |
| C1 | Office 3D, Agent Map / Quỹ đạo | **Bỏ hẳn** | Không port; gỡ khỏi app ở P12; BoardCard vẫn sống trong Monitor |
| C2 | Giao diện | **Chỉ next (Mist)** | classic không có trên native |
| C3 | Theme | **Giữ đủ 23** (8 palette next + 15 theme cũ) | Xuất token mọi theme từ CSS sang JSON; theme cũ áp lên khung next |
| C4 | Hiệu ứng | **Bỏ lottie, giữ sao tĩnh** | Icon + animation native ngắn thay lottie; sao Galaxy vẽ tĩnh, dừng khi ẩn |
| C5 | Font | **Giữ đủ ~20 họ OFL bundle** | Đóng font vào app, không tải mạng |
| C6 | macOS tối thiểu | **macOS 15 Sequoia** | Dùng Observation, SwiftUI 6 API mới nhất |
| C7 | Terminal macOS | **SwiftTerm** | 2 emulator khác nhau → logic phân tích terminal (menu, shell marks, problems, link) dời về Rust chạy trên stream PTY, không phụ thuộc renderer |
| C8 | Code editor macOS | **Spike rồi chọn** (STTextView vs TextKit 2) | Cổng ở P0 |
| C9 | Titlebar | **Titlebar hệ thống** | Bỏ caption tự vẽ trên Windows, bỏ overlay mac |
| C10 | Menu bar macOS | **Menu đầy đủ** | Mọi lệnh có phím tắt có trong menu |
| C11 | Đọc màn hình | **Bàn phím đủ, đọc màn hình cơ bản** | VoiceOver đủ trên mac; Narrator mức GPUI cho phép |
| C12 | Phát hành trong lúc port | **Kênh Preview riêng, tới P4 mới thay bản chính** | App "Orrery Preview" cài song song |
| C13 | App id + data dir | **Giữ nguyên** (`dev.ccm.*`, `ccm`, "Agent Monitor") | Không migrate thư mục; Preview phải chia sẻ data an toàn với bản Tauri đang chạy |
| C14 | Update Windows | **cargo-packager-updater** (NSIS) | mac Sparkle 2 |
| C15 | Ngưỡng thay bản chính | **UI ≤ 250 MB, CPU khi ẩn < 1%** + gõ phím tới hiện chữ < 16 ms, mở app < 1,5 s | Đo 8 giờ, 6 pane terminal, cửa sổ ẩn |
| C16 | Test UI trên CI | **Chỉ chạy trên máy** | `npm run qa` mở rộng cho native; CI chỉ build |
| C17 | Thứ tự port P4 đến P11 | **Theo đề xuất** | Monitor + rail, Workspace + terminal, Files, Git, Agent tools + palette, Run + Devices, Settings + Telegram + Remote, Disk + Usage + History |
