# DECISIONS

- 2026-11-04 · MCP `telegram_receive on` phải qua hộp xác nhận native trên máy (agent không tự bật nhận lệnh từ xa được); `off` / `status` và `telegram_notify` không cần · lý do: review WP-1 (prompt injection có thể tự bật nhận lệnh). Main quyết, báo chủ nhân.
- 2026-11-04 · Chủ nhân cho phép tự test Telegram bằng bản dev (`npm run build` web + desktop, electron stage với user-data-dir / CCM_DATA_DIR tạm, cổng 4319, CDP 9333) · lý do: chủ nhân nói 'con tự test đi nhé'.
- 2026-11-05 · Người lạ tag / trả lời bot: bot trả câu cố định "Xin lỗi bạn, tôi chỉ trả lời chủ nhân <tên>, gửi thêm tiền để thương lượng 🐮" (tối đa 5 câu/phút, không bao giờ chuyển vào session, không tốn token) — thay cho "bỏ qua im lặng" của 2026-11-04 · lý do: chủ nhân yêu cầu.
- 2026-11-05 · Kết nối Telegram theo session (menu chuột phải session ở rail → "Kết nối Telegram…", chỉ session này hoặc cả project) · tuyến session gắn theo Claude session id (giữ qua resume), trang đẩy bảng pane ↔ session ↔ terminal sang main (`ccm:telegram-panes`) · lý do: chủ nhân yêu cầu.
- 2026-11-05 · Thành viên Telegram (WP-D, main chốt theo đề xuất, chủ nhân đổi được): mức `read` chỉ status / last / tail / help + nút 💬 📜 📄; mức `full` mọi lệnh + nút trừ Cho phép / Từ chối quyền tool, nối topic, lệnh lúc app tắt, ghép bot (chỉ chủ nhân); prompt của thành viên mang tên đã lưu trong app, không lấy tên Telegram (chống mạo danh).

- 2026-11-09 · Office (Habblaud) mặc định TẮT, bật trong Settings · chủ nhân hầu như không dùng; tắt thì collector không chạy OfficeHub/timelapse (tiết kiệm CPU/disk), web không load Habblaud.
- 2026-11-09 · PLAN-v87 lõi Rust: đồng ý cài Rust + CI macOS; bỏ blur trên toolbar/sidebar (GPU); chuyển MCP orrery từ PTY host sang Electron main ở bước 2; giảm cả size cài đặt (bước 1b, mạnh nhất ở bước 6 Tauri).
- 2026-11-09 · Tauri không Node sidecar, port hết sang Rust rồi mới bỏ Electron · chủ nhân muốn size bộ cài nhỏ nhất (~20–35 MB) · .planning/PLAN-v87-tauri-options.md

## v97 — App Orrery mobile (2026-11-12)
- 2026-11-12 · App Orrery riêng, không dùng `claude remote-control` · chủ nhân muốn Workspace như desktop
- 2026-11-12 · Kết nối LAN trước, khác mạng qua relay Cloudflare Workers + Durable Objects
- 2026-11-12 · 1 Workspace chung desktop ↔ điện thoại; cỡ terminal: bên nào đang gõ thì cỡ bên đó
- 2026-11-12 · Client Flutter; chỗ nào Flutter không đủ thì được viết native (Jetpack Compose / SwiftUI), chỉ khi cần
- 2026-11-12 · Phạm vi làm cả: terminal, Workspace, Explorer, file, Changes, Git Log, Run, Monitor dạng list
- 2026-11-12 · Cho phép nội dung session ra điện thoại (mã hoá đầu-cuối); đổi trên máy thì điện thoại hiện theo, chậm chút được
- 2026-11-12 · Thông báo: a) Telegram / ntfy có sẵn trước, b) push native APNs / FCM ở bước cuối
- 2026-11-12 · Chỉ cài APK + TestFlight, chưa lên store
- 2026-11-12 · Branch `feat/v97-mobile`, commit từng phần khi gói nghiệm thu xong, không push khi chưa được bảo
- 2026-11-12 · Hỏi chủ nhân bằng AskUserQuestion; phân tích spec kỹ trước khi code
- 2026-11-12 · Thao tác cần xác nhận làm từ điện thoại → hỏi trên điện thoại; ghép thiết bị mới vẫn xác nhận trên máy tính
- 2026-11-12 · Switch "giữ máy thức khi bật điều khiển từ xa", mặc định bật
- 2026-11-12 · 1 app quản lý nhiều máy tính (Windows + Mac)
- 2026-11-12 · Android + iOS cùng lúc
- 2026-11-12 · Không khoá app bằng Face ID / vân tay (dựa vào khoá màn hình điện thoại)
- 2026-11-12 · Relay trên tài khoản Cloudflare của chủ nhân, `*.workers.dev`
- 2026-11-12 · App mobile theo theme + ngôn ngữ của desktop đang kết nối, sáng / tối theo điện thoại
- 2026-11-12 · Desktop: chip 📱 + log; notification chỉ khi thiết bị lạ / lần đầu trong ngày
- 2026-11-12 · Tablet / iPad / máy gập: chia pane như desktop khi màn ≥ 700 dp, máy nhỏ 1 pane + vuốt
- 2026-11-12 · Terminal trên điện thoại: mặc định khung nhập dòng + thanh phím phụ, có nút chuyển sang gõ thẳng
- 2026-11-12 · Máy offline: hiện trạng thái cuối (cache trên điện thoại) đánh dấu cũ + giờ, không gõ được, tự nối lại
- 2026-11-12 · Tên app "Orrery Remote", package `dev.ccm.orrery.remote`, code ở `apps/mobile`
- 2026-11-12 · Điện thoại và desktop focus riêng: lệnh từ điện thoại không đổi tab / pane đang xem trên desktop
- 2026-11-12 · Mã hoá đầu-cuối: 1 crate Rust (snow) dùng chung máy + điện thoại qua flutter_rust_bridge
- 2026-11-12 · Firebase project mới `orrery-remote` (chủ nhân tạo khi tới bước push)
- 2026-11-12 · Cloudflare: Free trước, vượt thì báo chủ nhân lên Paid 5 USD/tháng
- 2026-11-12 · Test: Android cắm USB vào máy Windows này trước; iOS (iPhone + Simulator) chạy trên MacBook khi chủ nhân báo
- 2026-11-12 · Vỏ chỉ còn Tauri (4.0.0 bỏ Electron) ⇒ gateway nằm trong `apps/shell`, không làm cho Electron
- 2026-11-12 · Chạy liên tục qua đêm: xong lượt → commit + handoff + tự làm lượt tiếp; push branch `feat/v97-mobile` cuối mỗi lượt
- 2026-11-12 · Cổng duyệt cảm quan (terminal sau WP-1, UI sau WP-11): con tự chọn theo số đo, ảnh gom `docs/qa/v97/` chủ nhân xem sau
- 2026-11-12 · Relay: code + test local (miniflare) rồi deploy; chủ nhân đã `wrangler login` (2026-11-12, wrangler 4.160.1)
- 2026-11-12 · Relay + push do người dùng tự dựng (mỗi người server riêng): Settings → Điều khiển từ xa có mục dựng relay (dán Cloudflare API token, Orrery tự deploy relay đóng gói sẵn qua Cloudflare API, không Node / wrangler) và mục thông báo đẩy (kéo thả `google-services.json` + service account JSON)
- 2026-11-12 · Push do desktop gửi thẳng FCM HTTP v1 (service account khoá bằng keychain trên máy); relay không giữ secret Firebase (đã xoá secret `FCM_SERVICE_ACCOUNT` khỏi relay jinvu); điện thoại nhận `FirebaseOptions` qua phiên Noise, init Firebase lúc chạy
- 2026-11-12 · Điện thoại chỉ init 1 Firebase (plugin chỉ hỗ trợ app mặc định): dùng project của máy đầu tiên gửi `push.config`; máy khác cùng projectId vẫn nhận push, khác projectId ⇒ hiện "Máy này dùng Firebase khác, không nhận thông báo" (con tự quyết, đa số người dùng 1 project)
- 2026-11-12 · Chưa dựng relay ⇒ chỉ LAN; relay `orrery-relay.jinvu.workers.dev` là relay riêng của chủ nhân, không phải mặc định chung
- 2026-11-12 · App điện thoại khoá bằng sinh trắc học / PIN máy (local_auth), bật mặc định, xác thực lần đầu rồi lại sau mỗi 1 giờ (chỉnh được trong cài đặt, đổi cài đặt phải xác thực); khoá = đóng mọi kết nối · chủ nhân hỏi 2FA, chọn giữa sinh trắc và TOTP → con chọn sinh trắc (không cần app thứ 2, TOTP trên cùng máy thêm ít bảo vệ)
- 2026-11-15 - Test app của v100/v101 chỉ chạy bản dev tách biệt (cổng riêng, userData/CCM_DATA_DIR/APPDATA tạm), không ảnh hưởng Orrery đang chạy - chủ nhân yêu cầu; công thức trong PROGRESS-2026-11-15-click-disk.md.

## v104 - 7 đề xuất UX + terminal điện thoại (2026-11-20)
- 2026-11-20 - Gói đầu tiên: terminal điện thoại mất dòng khi resize (ConPTY `PSEUDOCONSOLE_RESIZE_QUIRK` vẽ lại theo cỡ mới, điện thoại resize muộn). Làm cả 2 hướng: điện thoại xử lý output + event đúng thứ tự, flush rồi resize ngay (Android + PWA); desktop giữ terminal ảo Rust, gửi `pty.snapshot` (scrollback max 2000 dòng) sau mỗi resize và khi nối lại - chủ nhân chốt; `.planning/PLAN-v104-ux-proposals.md` WP-104a1/a2
- 2026-11-20 - Inbox gộp cho desktop + web app + Android, cùng nhóm cùng thứ tự; desktop gửi thêm nhóm menu chờ trả lời và đụng file qua remote; Inbox không trả lời menu (ngoại lệ 6 giữ nguyên) - chủ nhân chốt
- 2026-11-20 - UI classic: E2E sang next ngay; 4.0.8 đóng băng + changelog báo trước; xoá hẳn ở 4.1.0 - chủ nhân chốt (thay mốc "sau 1-2 bản")
- 2026-11-20 - Electron: v104 chỉ làm bảng so tính năng Tauri vs Electron + E2E mặc định Tauri; xoá `apps/desktop/src` sau khi `.planning/QA-mac-checklist.md` đạt, giữ tag `last-electron` - chủ nhân chốt
- 2026-11-20 - Cảnh báo đụng file: 1 switch chung `ccm.notify.clash` (Settings, Thông báo) cho chip rail + header pane + nhóm Inbox + toast, mặc định TẮT; bật thì mỗi cặp (file, 2 session) báo 1 lần / lượt, có "Bỏ qua file này" + "Xem diff", chỉ cảnh báo không chặn - chủ nhân chốt
- 2026-11-20 - Settings: sửa search + test mọi entry có dòng thật, `fileIcons` / `dust` chỉ ở trang Workspace, gộp `reminders` vào `notify` (map `ccm.settings.page` cũ) - chủ nhân chốt
- 2026-11-20 - Changes theo session: luôn hiện nhóm "Không rõ", giữ tập file lượt cuối tới khi đánh dấu đã xem, notify `done` có nút "Xem thay đổi" - chủ nhân chốt
- 2026-11-20 - DeepSeek không xoá, tách phần web thành module lazy `apps/web/src/features/deepseek/` - chủ nhân chốt
- 2026-11-20 - Triển khai v104 chế độ manager; mỗi gói nghiệm thu xong commit + push lên `feat/v98-pwa`, không trailer attribution - chủ nhân cho phép riêng đợt này

## 2026-12-08 (chủ nhân trước khi đi ngủ): release 4.1.0
- Git: làm trọn gói: commit, fast-forward master, tag v4.1.0, push master + tag, chạy workflow release (notes = phần Tiếng Việt).
- Test lỗi: release được nếu chỉ còn test flaky (chạy riêng từng file pass); lỗi thật thì dừng, ghi handoff, báo Telegram.
- P13 (webview tray): vào 4.1.0 chỉ khi đạt (số đo tốt, test pass, review sạch); không đạt thì để bản sau.
- Workspace: giao diện mới (stage, danh sách agent bên trái) là mặc định cho mọi người, lưới cũ là chế độ phụ.
- 2026-12-15 · Chủ nhân cho phép đổi app điện thoại Android (apps/mobile, Flutter) sang Kotlin + Jetpack Compose nếu cần, để mượt hơn và gọi API Android dễ hơn. Chưa chốt cách đổi (viết lại toàn bộ hay từng phần); lập plan riêng sau release 4.1.2, gộp O12 (hướng Orca) vào.
  Lý do (chủ nhân): app điện thoại chỉ làm Android (iPhone / iPad dùng PWA), nên Flutter không còn lợi thế đa nền tảng.
- 2026-12-15 · Chủ nhân hoãn release 4.1.2: chỉ release khi xong hết native UI (GPUI Windows, SwiftUI mac, không webview, hướng Orca) và app Android viết lại bằng Kotlin Compose. Commit + push master vẫn làm. Changelog nháp ở .planning/RELEASE-next-draft.md.
- 2026-12-15 · Chủ nhân chốt plan Compose (PLAN-mobile-compose.md): D2 chuyển máy đã ghép tự động (spike trước); D3 minSdk 26; D5 port Termux sang Compose (spike, không đạt thì alacritty_terminal UniFFI); D13 outbox chỉ text, hết hạn 30 phút, lượt đổi thì hỏi lại, không xếp hàng menu/quyền/git/file; D1/D15 module mới apps/android, Flutter chỉ hotfix tới cutover, cùng applicationId + cert.
- 2026-12-15 · Chủ nhân chốt sau Compose P-0: xoá kho flutter_secure_storage cũ ngay sau khi chuyển xong (MC-A8); bỏ dự phòng alacritty, sửa nạp lần đầu chậm bằng parse theo khúc ngoài main thread + baseline profile (MC-B2); giữ compileSdk/targetSdk 37 (suppressUnsupportedCompileSdk); app điện thoại chỉ theme sáng + tối.
- 2026-12-15 Chủ nhân: báo cáo theo phase qua Telegram (mcp telegram_send) mỗi khi 1 phase/lượt agent nghiệm thu xong.
- 2026-12-15 Chủ nhân: code clean, chia feature + module, có bộ component base làm design system (token + kit), feature chỉ ghép từ kit, pattern dùng chung viết 1 lần rồi reuse; áp cho mac, Windows, Compose.
- 2026-12-15 Chủ nhân: commit khi nghiệm thu xong, KHÔNG push (push chạy CI); push khi chủ nhân bảo.
- 2026-12-15 Chủ nhân: không tự mở file vừa sửa / handoff khi agent xong lượt (làm vỡ layout). Hook jin open-diff tắt mặc định (bật lại bằng JIN_OPEN_DIFF=1). Xem thay đổi chỉ qua nút: toast xong lượt 'Xem thay đổi' / 'Review' (đã có, v104), native làm giống, không bao giờ tự mở pane.
- 2026-12-15 Chủ nhân: tạm dừng Compose, dồn tài nguyên cho mac + Windows trước; Compose làm tiếp sau.
- 2026-12-15 Chủ nhân cắm máy thật LG G8 (LMG820UM80eb23c5, Android 11/API 30, không mật khẩu, wake là dùng); tự quyết. Trên máy có app thật dev.ccm.orrery.remote (Flutter) - KHÔNG đụng; Compose debug là dev.ccm.orrery.remote.dev.

- 2026-12-16 Chủ nhân: main tự nghiệm thu WP native sang `done` khi test agent xanh + đã soát; QA tay / chạy Windows / E2E ghi ở `docs/qa/native/gates/G3-manual-pending.md`, không chặn `wp-next`.
- 2026-12-16 Chủ nhân ok WP-06.7: menu mac theo registry, prompts Cmd+Shift+P, jump không còn Cmd+J.
- 2026-12-16 Chủ nhân chốt làm R1A-32: bản chính đặt Orrery làm app mặc định cho `agent-monitor://`, Preview chỉ khi chưa có handler; giao kèm WP-06.8.

- 2026-12-21 Chủ nhân: "tự quyết theo đề xuất của em, làm hết đi". Main chốt theo đề xuất:
  - NTF-003: gom thông báo trong cửa sổ 8 s (mặc định bật, có pref tắt); chip Inbox trên title bar giữ như đợt 10.
  - P9.8 menu giả lập: không có Browser pane (bỏ webview 16/12), URL mở bằng trình duyệt hệ thống.
  - `starsPanels` mặc định tắt; F2 đổi tên tab, tab 88-220 px giữ như đã làm.
  - Q4-4 / RAIL-018: có, mục "Mức thông báo" (all / waiting / off) trong menu project rail mac, lưu `notify.projects`; win giữ "không làm" tới khi build được win.
  - Core principle: "Gửi ảnh cho agent" (Devices) chèn đường dẫn PNG vào pane agent chủ nhân chọn, không Enter, chỉ khi chủ nhân bấm: ghi thành ngoại lệ 17.
  - Xoá dữ liệu app / ghi prefs / import appdata: chỉ 1 confirm, NSAlert của core có tên thiết bị + serial; bỏ ConfirmCard trong app.
  - Baseline snapshot mới vẫn cần chủ nhân xem bằng mắt; commit không chờ.
- 2026-12-21 Main chốt (chủ nhân giao làm liên tục, win dev trên mac):
  - `apps/win` build + test được trên macOS; test phím theo nền tảng, test titlebar / ctrl-f Windows-only để `ignore` ngoài Windows.
  - Mọi thao tác ghi / xoá chỉ 1 confirm, ưu tiên confirm native của core (backup restore gửi thêm `file`; devfs delete / mkdir / push nêu tên + serial + package).
  - Xoá worktree từ win: chỉ `wt-sweep remove` (1 confirm core), không chạy lệnh cleanup của `.orrery/worktree.json` (cleanup chạy trong thư mục worktree, sau xoá không còn; chạy trước thì phải thêm confirm).
  - Ô secret win: che ký tự, không copy, không đưa chữ cho IME, xoá khi rời trang; token chỉ lưu qua keychain của core.
- 2026-12-22 Chủ nhân: "Gỡ hẳn DeepSeek". Bỏ tính năng DeepSeek ở mọi nơi (core, win, mac, phone, docs); ngoại lệ 2 (`hand_back`) trong core-principle rút lại. Làm sau khi đợt win R1-R4 commit, để không đụng file settings đang sửa.
- 2026-12-23 Chủ nhân: app điện thoại là bản Jetpack Compose (apps/android), build release; Flutter (apps/mobile) chỉ hotfix. Luồng kết nối tối giản theo wireframe .planning/wireframes/connect-simple.html (trang Settings > Kết nối, ghép điện thoại 3 bước, Telegram 3 bước); điện thoại mới ghép mặc định Toàn quyền.
- 2026-12-23 Chủ nhân: bộ ảnh chụp e2e max 800 PNG mỗi nền tảng (trước là 400); theme cũ mẫu chụp đủ mọi scene.
