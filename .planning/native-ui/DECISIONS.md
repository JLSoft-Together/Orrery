# DECISIONS: đổi engine UI sang native

Nguồn: chủ nhân trả lời 2 vòng (09/12/2026). Vòng 2 qua trang `https://orrery.jinvu.vn/migrate-engine/`. Cột "Sửa sau review" ghi chỗ review R1 / R2 / R3 đề xuất sửa (R2A-24, R3-12); câu hỏi tương ứng đang ở trang `https://orrery.jinvu.vn/migrate-engine/r3/` (34 câu, PLAN mục 11), spec viết theo đề xuất mặc định tới khi chủ nhân trả lời.

| # | Câu hỏi | Chốt | Hệ quả cho plan | Sửa sau review |
|---|---|---|---|---|
| V1-1 | Engine Windows | **GPUI** + gpui-component, pin theo cặp phiên bản | Rust thuần, gọi crate core trực tiếp | X21: không pin được git rev repo Zed; đề xuất pin cặp **gpui-kit 0.13.0 + `gpui-pre =0.3.16`**, vá IME qua `[patch.crates-io]` (SPEC-05 WP-05.0, `GPUI_PIN.md`). **[chờ chủ nhân]** câu `gpui` |
| V1-2 | Chiến lược | **Strangler có webview fallback** | Phần chưa port mở trong webview; port xong gỡ | |
| V1-3 | Phần giữ webview lâu dài | **Browser pane, Layout / Flutter preview, Disk treemap** | Cần webview host bền vững trên cả 2 nền tảng | Câu `preview` **[chờ chủ nhân]**: đề xuất port native Layout / Drawable / Flutter preview, treemap vẫn webview |
| V1-4 | Thứ tự nền tảng | **Song song Windows + macOS mỗi phase** | Mỗi gói việc có 2 nửa Win / mac, nghiệm thu cùng lúc | Câu `gateSplit` **[chờ chủ nhân]**: đề xuất nền tảng xong trước được làm tiếp phase sau, lệch max 1 phase |
| C1 | Office 3D, Agent Map / Quỹ đạo | **Bỏ hẳn** | Không port; gỡ khỏi app ở P12; BoardCard vẫn sống trong Monitor | Câu `rename`: đổi tên / ghi chú session ở sheet chi tiết session |
| C2 | Giao diện | **Chỉ next (Mist)** | classic không có trên native | |
| C3 | Theme | **Giữ đủ theme đang có**: 7 palette next (mist, graphite, mono, galaxy, orrery, random, custom) + 15 theme cũ = 22 theme chọn được + 4 alias (nebula, aurora, dawn, console-next trỏ về theme gần nhất) | Xuất token mọi theme từ CSS sang JSON; theme cũ áp lên khung next | X26: bản chốt ban đầu ghi "23" (8 palette next + 15 cũ), đếm code ra 22 + 4 alias. **[chờ chủ nhân]** câu `themes` (đề xuất 22 + 4 alias) và câu `legacyShape` (đề xuất chỉ áp màu) |
| C4 | Hiệu ứng | **Bỏ lottie, giữ sao tĩnh** | Icon + animation native ngắn thay lottie; sao Galaxy vẽ tĩnh, dừng khi ẩn | |
| C5 | Font | **Giữ đủ ~20 họ OFL bundle** | Đóng font vào app, không tải mạng | Đếm thật 19 họ (SPEC-04 mục 2) |
| C6 | macOS tối thiểu | **macOS 15 Sequoia** | Dùng Observation, SwiftUI 6 API mới nhất | |
| C7 | Terminal macOS | **SwiftTerm** | 2 emulator khác nhau → logic phân tích terminal (menu, shell marks, problems, link) dời về Rust chạy trên stream PTY, không phụ thuộc renderer | |
| C8 | Code editor macOS | **Spike rồi chọn** (STTextView vs TextKit 2) | Cổng ở P0 | Câu `editor` **[chờ chủ nhân]**: đề xuất mua license thương mại STTextView nếu S7 đạt, không thì TextKit 2 |
| C9 | Titlebar | **Titlebar hệ thống** | Bỏ caption tự vẽ trên Windows, bỏ overlay mac | |
| C10 | Menu bar macOS | **Menu đầy đủ** | Mọi lệnh có phím tắt có trong menu | |
| C11 | Đọc màn hình | **Bàn phím đủ, đọc màn hình cơ bản** | VoiceOver đủ trên mac; Narrator mức GPUI cho phép | |
| C12 | Phát hành trong lúc port | **Kênh Preview riêng, tới P4 mới thay bản chính** | App "Orrery Preview" cài song song | PLAN giữ mốc G5 (Monitor + Workspace native); review R1A đề xuất cân nhắc G7. **[chờ chủ nhân]** câu `switch` (đề xuất G5) và `previewAfter` |
| C13 | App id + data dir | **Giữ nguyên** (`dev.ccm.*`, `ccm`, "Agent Monitor") | Không migrate thư mục; Preview phải chia sẻ data an toàn với bản Tauri đang chạy | Câu `bundle` **[chờ chủ nhân]**: đề xuất bundle id Preview mac riêng `dev.ccm.monitor.preview`, data dir và keyring dùng chung |
| C14 | Update Windows | **cargo-packager-updater** (NSIS) | mac Sparkle 2 | |
| C15 | Ngưỡng thay bản chính | **UI ≤ 250 MB, CPU khi ẩn < 1%** + gõ phím tới hiện chữ < 16 ms, mở app < 1,5 s | Đo 8 giờ, 6 pane terminal, cửa sổ ẩn | X7: một định nghĩa ở SPEC-09 mục 6.1, đo private bytes process app (host + UI); đề xuất A ≤ 350 MB, phần UI (A1) ≤ 250 MB, webview tính riêng, không tính `orrery-core` và CLI agent; Y9: soak 2 lượt QA / release. **[chờ chủ nhân]** câu `ram` |
| C16 | Test UI trên CI | **Chỉ chạy trên máy** | `npm run qa` mở rộng cho native; CI chỉ build | Câu `agentBuild` **[chờ chủ nhân]**: đề xuất agent được tự build debug / QA và chạy E2E nhóm của WP trên máy; câu `machines` |
| C17 | Thứ tự port P4 đến P11 | **Theo đề xuất** | Monitor + rail, Workspace + terminal, Files, Git, Agent tools + palette, Run + Devices, Settings + Telegram + Remote, Disk + Usage + History | Câu `buildCleanPhase` **[chờ chủ nhân]**: đề xuất dời BuildClean lên P9 cùng Run |

## Lịch sử sửa

- R3, 09/12/2026: áp R2A-24 + R3-12 (Z5): thêm cột "Sửa sau review"; V1-1 đổi "pin git rev repo Zed" thành pin cặp phiên bản, trỏ X21 + câu `gpui`; C3 đổi "23 (8 palette next + 15 theme cũ)" thành 7 palette next + 15 theme cũ = 22 + 4 alias, trỏ X26 + câu `themes`, `legacyShape`; C12 trỏ câu `switch`, `previewAfter`; C15 trỏ X7, Y9 + câu `ram`; thêm dấu câu chờ cho V1-3, V1-4, C1, C8, C13, C16, C17.
