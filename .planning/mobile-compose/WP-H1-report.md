# MC-H1 report: Parity QA Compose trên Windows + Galaxy A33

Ngày 2026-12-17. Máy: SM-A336E `RFCTB05YJWJ`, Android 16, 1080x2400, d450, vi-VN. Chỉ cài `dev.ccm.orrery.remote.dev`. Không commit.

Trạng thái: PARTIAL. Test + golden + smoke máy thật xong; phần cần desktop thật / relay / push / viewers CHƯA KIỂM vì chỉ có gateway giả.

## Môi trường (Bước 0)

- Tạo `apps/android/local.properties` (gitignored). Gradle cần thêm `ANDROID_HOME=C:/Users/dauph/AppData/Local/Android/Sdk` (build-rust.mjs đòi), `ANDROID_NDK_HOME=.../ndk/28.2.13676358`.
- `./gradlew -Porrery.abis=arm64-v8a -Dorg.gradle.workers.max=8 :app:testDebugUnitTest :app:verifyRoborazziDebug` (lần đầu build Rust arm64 + host): chạy được trên Windows.
- Kết quả: 1707 test, 1 skipped. 2 lỗi, cả hai KHÔNG phải lỗi sản phẩm:
  1. `TerminalThreadPerfTest.coldJvmVersusWarmParseOfASnapshot`: Windows `CreateProcess error=206` (classpath quá dài khi spawn JVM con). Đã sửa test: ghi classpath vào `@argfile`. Chạy lại xanh.
  2. `NeedsShotsEnTest.pushedLight`: golden lệch 1 lần khi máy CPU 100% (ảnh New hiện shimmer thay vì thẻ). Chạy riêng xanh. Nghi flaky do tải / idle chưa kịp, ghi nhận, không record lại golden.
- Roborazzi: `testDebugUnitTest` đã so golden (185 file `app/src/test/screenshots`, 2 theme x en/vi). Ngoài 1 flake trên, mọi golden khớp trên Windows (không lệch font/OS). CHƯA KIỂM: so pixel với `apps/mobile/shots` (Flutter), 2 renderer khác nhau, golden Compose tự là chuẩn.
- `assembleDebug` OK (APK 40 MB, có `libffi_remote.so` arm64).

## Bước 1 máy thật

Gateway: copy `fake_gateway` ra scratchpad, vá thêm hello `chat:1` + `role:full`, pane `agent:claude`, `chat.watch/page` 12 item markdown, `ws.send` echo `chat.items`, `pty.attach` đổ 3000 dòng ANSI. Không sửa `apps/mobile`. `adb reverse tcp:47811`, `am start -e pairQr`.

Gốc đã ghi và đã trả: `screen_off_timeout=600000`, `font_scale=1.0`, `accelerometer_rotation=1`, night no. Đã gỡ `adb reverse`, dừng gateway, xoá `/sdcard/ui.xml`, tắt màn hình. `.dev` còn cài.

## Checklist mục 6

| Hàng Flutter -> WP | Kết quả | Chứng cứ |
|---|---|---|
| boot, lifecycle (A2, A4) | ĐẠT (debug) | Cold start `am start -W` 1685 / 1778 / 1762 ms. Chỉ tiêu < 1 s là bản release + baseline profile: CHƯA KIỂM (không build release) |
| crypto, FFI (00.2) | ĐẠT | Ghép + phiên Noise chạy qua `libffi_remote.so` trên A33; test vectors xanh |
| wire, connect, link, LAN (A3, A4) | ĐẠT một phần | Ghép QR + LAN (USB reverse) OK, chip LAN. Relay, mDNS CHƯA KIỂM (gateway giả không có relay) |
| store, reducer, cache (A5) | ĐẠT | Test xanh; kill app mở lại thấy thẻ máy ngay |
| pairing (A6) | ĐẠT | `pairQr` -> sheet "Ghép đôi với Fake Desktop?" -> thẻ máy. Camera QR thật CHƯA KIỂM |
| role gate, danger guard (B5) | CHƯA KIỂM | Chỉ role full; test đơn vị xanh |
| home, machine card, menu (A7) | ĐẠT | Danh sách máy, chip LAN, "1 rảnh", offline hiện "Dữ liệu cũ, lúc 02:41" khi gateway chết (giữ state, đánh dấu stale) |
| deep link (D3) | CHƯA KIỂM | Cần relay/App Links |
| workspace, pane (B1) | ĐẠT | Máy -> tab -> pane `claude` -> mở |
| inbox (D4, G5) | CHƯA KIỂM | Gateway giả |
| Trạng thái các máy (E2) | CHƯA KIỂM | Chỉ thấy hàng vào, chưa mở |
| settings (F1) | CHƯA KIỂM | |
| Quỹ đạo / monitor (B7) | CHƯA KIỂM | |
| terminal (00.3, B2, B3) | ĐẠT | Render 3000 dòng ANSI đúng màu, con trỏ, thanh phím Esc/Tab/mũi tên/Enter, ô nhập, "Đọc" văn bản. Cuộn 30 vuốt: 705 frame, p50 10 ms, p90 11, p99 16, missed vsync 0, janky 4.4% (debug JIT, chưa AOT). Soak 30 phút 4 terminal CHƯA KIỂM |
| chat list + chat screen (B4a, B4b) | ĐẠT | Markdown (heading, bold, code, list), gõ + Gửi, bubble hiện, ô xoá, không khoảng trắng đầu |
| queue (B6) | CHƯA KIỂM | |
| media, clip, checklist (B8) | CHƯA KIỂM | |
| prompts (B9, G4) | CHƯA KIỂM | Gateway giả không có lệnh `prompts` |
| viewers, diff, git, run (C1 đến C4) | CHƯA KIỂM | Chỉ có test đơn vị + golden |
| push (D1, D2) | CHƯA KIỂM | Cần Firebase + desktop thật |
| share (D5), away/sleep (D4) | CHƯA KIỂM | |
| testdev, pipeline (E1, E2) | CHƯA KIỂM | |
| cài APK (E3) | CHƯA KIỂM | |
| security (F2) | ĐẠT một phần | Khoá app mặc định BẬT; tắt được 2 bước. BiometricPrompt thật + FLAG_SECURE CHƯA KIỂM (máy chưa đặt khoá màn hình) |
| update (F3) | CHƯA KIỂM | |
| l10n (F4) | ĐẠT một phần | Giao diện vi hiển thị đủ dấu; golden en/vi xanh. 849 key parity do test |
| kit, theme (A1) | ĐẠT một phần | Light OK; font scale 1.3 không chồng/cắt (home); landscape home, top bar chừa nav bar OK; dark: bật `uimode night` OK không crash, chưa soát contrast bằng mắt |

Tổng: 10 ĐẠT hẳn (boot debug, FFI, store, pairing, home, workspace, terminal, chat, offline stale, golden) + 5 ĐẠT một phần, 0 LỖI sản phẩm, 2 lỗi test, 20 CHƯA KIỂM.

## Quan sát (không sửa, cần chủ nhân quyết)

1. App lock mặc định BẬT (`applock.enabled != "0"`). Máy chưa có khoá màn hình thì màn khoá chỉ có "Mở cài đặt bảo mật" / "Tắt khoá app", người dùng mới phải qua 2 bước xác nhận mới vào được app. Kiểm tra parity với Flutter; có thể nên mặc định tắt khi máy không có khoá.
2. Trang Home: nhóm "Đang kết nối, 1" vẫn hiện khi máy đã offline (thẻ báo "Dữ liệu cũ"). Chuỗi này đến từ ARB Flutter, nên chỉ ghi nhận.
3. Terminal landscape: thanh phím Esc/Tab/mũi tên không thấy trong UI tree (có thể IME/layout). CHƯA KIỂM kỹ.
4. Cold start debug 1.7 s, đúng như G8 (JIT); chỉ tiêu < 1 s cần đo bản release.

## File đã sửa

- `apps/android/app/src/test/kotlin/dev/ccm/orrery/remote/feature/terminal/engine/TerminalThreadPerfTest.kt` (argfile cho JVM con trên Windows).
- Mới (gitignored): `apps/android/local.properties`. Ảnh: `docs/qa/compose/H1/00-home.png`, `02-terminal.png`.

## Lỗi lớn cần WP riêng

- WP QA-desktop: QA parity thật với desktop shell (hoặc `orrery-core` host) cho 20 hàng CHƯA KIỂM: relay, push, viewers/git/run, testdev, pipeline, prompts, role view/chat, danger dialog, APK install. Gateway giả không đủ.
- Đề xuất đưa bản gateway vá (chat, role, 3000 dòng PTY) vào `apps/android` test tooling để QA lại không phải vá tay.
- Đề xuất tick PLAN: chưa tick MC-H1 xong (mục tiêu "100% xanh" chưa đạt).
