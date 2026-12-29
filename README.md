# Orrery

App desktop cho Windows và macOS để theo dõi và chạy các session Claude Code, Codex trong một cửa sổ: terminal, Git, Files, Run, kèm app điện thoại để trả lời agent từ xa. Chạy trên máy của bạn, không gọi API.

![Workspace: project và session bên trái, pane terminal bên phải](docs/screenshots/workspace.png)

Bản hiện tại: **5.0.3**. App native, không webview: Windows viết bằng Rust GPUI (`apps/win`), macOS bằng SwiftUI (`apps/mac`), dùng chung core Rust (`apps/core`). App điện thoại viết bằng Jetpack Compose (`apps/android`).

## Tính năng chính

**Workspace**
- Pane Claude Code, Codex, shell. Kéo tab vào mép pane để chia trái, phải, trên, dưới; tối đa 12 pane, chỉnh được từ 4 đến 16.
- Mở lại app thì khôi phục pane và tên tab, hoàn tác khi lỡ đóng.
- `Ctrl+K` tìm session, file, lệnh. Trả lời menu chọn của Claude, Codex bằng chuột.
- **Mở trong Orrery**: đưa session đang rảnh ở terminal ngoài vào Orrery để theo dõi và trả lời từ xa.

**Giám sát**
- Biết ngay agent nào đang chạy, chờ bạn, hay đã xong; xem cây agent con, Usage và History.
- Inbox gom câu hỏi, xin quyền, lỗi. Trả lời được ngay trong thông báo của hệ điều hành.

![Các session theo trạng thái](docs/screenshots/monitor.png)

**Git, Files, Run**
- Changes: xem diff, stage từng đoạn, commit, push. Git Log dạng nhánh, worktree, PR và CI.
- Files: xem và sửa file, tự lưu, tìm trong file, lịch sử file.
- Run: chạy app Android / Flutter, bắt crash, build APK / AAB release và gửi sang điện thoại đã ghép.
- Thiết bị: quản lý máy Android qua USB hoặc Wi-Fi. Disk: tìm và dọn thư mục nặng.

![Xem diff trong Changes](docs/screenshots/changes.png)

**Điện thoại và Telegram**
- Ghép điện thoại bằng một mã QR. Xem chat, terminal, trả lời câu hỏi, xin quyền từ xa.
- Nối qua Wi-Fi, hoặc qua relay Cloudflare của chính bạn khi ra ngoài; mã hoá đầu cuối.
- Mỗi điện thoại một quyền: Chỉ xem, Xem + trả lời, Toàn quyền. Có link chỉ xem, hết hạn sau 30 phút đến 24 giờ.
- Telegram bot: kết nối 3 bước, nhận báo cáo, gửi lệnh, mẫu trả lời soạn sẵn.

![App điện thoại Orrery Remote](docs/screenshots/phone.png)

Giao diện sáng, tối và nhiều bảng màu; tiếng Việt và English.

## Cài đặt

Tải bản mới nhất ở [GitHub Releases](https://github.com/JLSoft-Together/Orrery/releases/latest).

| Hệ điều hành | Yêu cầu | File |
|---|---|---|
| Windows | 10 (1809) trở lên | `Orrery_Setup_<ver>.exe` |
| macOS Apple Silicon | 15 trở lên | `Orrery_<ver>_arm64.dmg` |
| macOS Intel | 15 trở lên | `Orrery_<ver>_x64.dmg` |
| Android | 8 trở lên | quét mã trong Orrery: Cài đặt > Điện thoại > Hiện mã QR > Chưa có app |

- **Đang dùng 4.x**: tải bộ cài 5.x ở trên (Windows `.exe`, macOS `.dmg`) và cài đè một lần. Dữ liệu được giữ; từ 5.0 cả hai tự cập nhật.
- **Windows**: exe chưa ký số. SmartScreen cảnh báo thì bấm **More info > Run anyway**.
- **macOS**: app chưa đăng ký với Apple. Kéo vào Applications, mở, bị chặn thì vào **System Settings > Privacy & Security > Open Anyway**, hoặc chạy `xattr -dr com.apple.quarantine "/Applications/Orrery.app"`.
- **iPhone / iPad**: dùng web app tại `<relay>/app/`, xem `docs/orrery-remote.md`.
- Cần có Claude Code CLI hoặc Codex CLI. Mở Orrery rồi chạy `claude` ở terminal bất kỳ, session tự hiện lên.

## Build từ source

Cần Rust stable (`rustup`) và Node.js `24`; macOS thêm Xcode và `xcodegen`; app Android cần JDK 17 trở lên và Android SDK.

```sh
npm install
cd apps/win && cargo run -j 4              # chạy app Windows (dev)
npm run qa                                 # kiểm nhanh theo git diff
npm run dist:native -- --win --preview     # đóng gói Windows; macOS dùng --mac
```

App macOS: `cd apps/mac && xcodegen generate` rồi mở Xcode. Bộ cài ra `apps/win/release/` và `apps/mac/release/`. Lệnh và cấu trúc repo đầy đủ: `CLAUDE.md`.

Tên cũ: Claude Code Monitor, Agent Monitor, GolAIm. Mã nội bộ giữ nguyên (`dev.ccm.monitor`, thư mục data `ccm`, biến `CCM_*`) nên dữ liệu bản cũ vẫn dùng được. Bản 4.x (Tauri + Vue) chỉ còn trong lịch sử git.

## Biến môi trường

| Biến | Mặc định | Ý nghĩa |
|---|---|---|
| `CLAUDE_CONFIG_DIR` | `~/.claude` | Thư mục data Claude Code |
| `CODEX_HOME` / `CCM_CODEX` | `~/.codex` / `1` | Data Codex; `CCM_CODEX=0` tắt theo dõi Codex |
| `CCM_DATA_DIR` | `%LOCALAPPDATA%/ccm` (macOS `~/Library/Application Support/ccm`) | Cache, tên session, log |
| `CCM_PORT` | `4317` | Port collector |
| `CCM_REMOTE_PORT` | `4320` | Port LAN cho điện thoại |
| `CCM_TOAST` | `1` | `0` = tắt toast / cảnh báo hệ thống |

Các biến còn lại: `docs/env.md`.

## Nguyên tắc

- **Chỉ local**: collector bind `127.0.0.1` và từ chối request không mang khoá của app; điện thoại chỉ nối sau khi ghép và được bạn cho phép.
- **Không tốn thêm token**: không gọi API, không chạy LLM khác. Chỉ gửi prompt khi bạn yêu cầu (Compact, tin từ điện thoại hoặc Telegram, nút trả lời menu); danh sách ngoại lệ ở `docs/core-principle.md`.
- **Secret không rời máy**: env, khoá app, token PTY không gửi ra ngoài; nội dung push, Telegram, chat điện thoại đều che secret. Token GitHub, relay cất trong Keychain / Credential Manager.
- Token chỉ hiện khi có số liệu thật; Remote, Telegram, push mặc định tắt.

## Thư viện bên thứ ba

- [GPUI](https://github.com/zed-industries/zed) (Apache-2.0): khung giao diện bản Windows.
- [SwiftTerm](https://github.com/migueldeicaza/SwiftTerm) (MIT): terminal bản macOS.
- [grammers](https://github.com/Lonami/grammers) (MIT / Apache-2.0): gửi file lớn qua Telegram MTProto.
- Danh sách đầy đủ: `THIRD_PARTY_NOTICES`. Font mở kèm app: SIL OFL / Ubuntu Font Licence, xem `assets/fonts/LICENSES.txt`.

## Giấy phép

[MIT](LICENSE). Thư viện bên thứ ba giữ giấy phép riêng như liệt kê ở trên.
