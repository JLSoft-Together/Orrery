# MC-H1 Parity QA trên máy thật (Windows, Galaxy A33)

- Mục tiêu: chạy checklist parity `PLAN-mobile-compose.md` mục 6 trên máy thật, Roborazzi 2 theme x en / vi so `apps/mobile/shots`. Lỗi tìm được: sửa luôn nếu nhỏ, gọn trong 1 feature (`apps/android/app/src/main/.../feature/<f>`), lỗi lớn ghi report thành mục cần WP riêng.
- Bước 0 (môi trường Windows, lần đầu): JDK `C:/Program Files/Android/Android Studio/jbr`, SDK `%LOCALAPPDATA%/Android/Sdk` (NDK 28.x có), rust target android có. `export GRADLE_USER_HOME="K:/dev/.gradle"`. Gradle `-Dorg.gradle.workers.max=8`. Chạy `cd apps/android; ./gradlew :app:testDebugUnitTest :app:verifyRoborazziDebug`. Golden Roborazzi ghi trên mac: lệch do font / OS Windows thì KHÔNG record lại, ghi vào report, CI mac là chuẩn. Thiếu `local.properties` thì tạo (`sdk.dir`), file đó không commit.
- Bước 1 máy thật: Galaxy A33 serial `RFCTB05YJWJ` (luôn `adb -s RFCTB05YJWJ`; các máy 127.0.0.1:* là emulator của việc khác, KHÔNG đụng). Chỉ cài / chạy bản debug `dev.ccm.orrery.remote.dev`; app thật `dev.ccm.orrery.remote` KHÔNG đụng. Cần desktop để ghép: dùng `orrery-core serve --dev` với `CCM_DATA_DIR` riêng (thư mục temp) hoặc `node scripts/demo-fixture.mjs` / `scripts/qa-remote.mjs` (xem `docs/env.md`, report `G8-QA-report.md` cách QA trước đã làm). KHÔNG chạy / đụng app Orrery desktop đang mở của chủ nhân (cổng 4317).
- Checklist: đi từng dòng mục 6, mỗi dòng ĐẠT / LỖI / CHƯA KIỂM (lý do). Kiểm bằng UI tree (`uiautomator dump`) + logcat trước, chỉ chụp ảnh khi phải nhìn; ảnh vào `docs/qa/compose/H1/`.
- Đổi setting máy (timeout màn hình, animation...) ghi giá trị cũ và trả lại. Xong: gỡ `adb reverse`, tắt màn hình, xoá ảnh tạm trên máy.
- Lệnh tự kiểm: `./gradlew :app:testDebugUnitTest` sau mỗi lần sửa code.
- Cấm: `apps/mobile` (Flutter), `apps/win`, `apps/mac`, `apps/core` (trừ khi build lib Rust cho android cần, không sửa source), `PROGRESS.md`, `PLAN-mobile-compose.md` (ghi đề xuất tick vào report).
- Report: `.planning/mobile-compose/WP-H1-report.md` (bảng checklist + lỗi + file đã sửa).

## Nhật ký
- B0: tạo apps/android/local.properties (gitignored); máy có SDK/NDK 28.2, rust target android; chuẩn bị chạy gradle build rust + test.
- B0: gradle lần 1 fail do thiếu ANDROID_HOME; chạy lại với ANDROID_HOME + NDK 28.2 (testDebugUnitTest + verifyRoborazziDebug, rust arm64 + host).
- B0: gateway giả (copy fake_gateway vào scratchpad/gw, vá chat + role + pane agent + 3000 dòng PTY, KHÔNG sửa apps/mobile) build xong; đợi gradle.
- B0: gateway vá build OK. Chờ gradle test (compile test xong, đang chạy).
- B1: A33 SM-A336E Android 16 1080x2400 d450 vi-VN. Gốc: screen_off_timeout=600000 font_scale=1.0 window_anim=1.0 accel_rotation=1 IME honeyboard. .dev chưa cài (chỉ có app thật dev.ccm.orrery.remote, không đụng).
- B0: gradle lần 2: 1707 test, 1 lỗi TerminalThreadPerfTest.coldJvmVersusWarmParseOfASnapshot (Windows CreateProcess 206 classpath quá dài). Sửa TerminalThreadPerfTest.kt dùng @argfile. Chạy lại test + verifyRoborazziDebug + assembleDebug.
- B0 KẾT QUẢ: testDebugUnitTest 1707 test; TerminalThreadPerfTest sửa (argfile) xanh; NeedsShotsEnTest.pushedLight lệch 1 lần khi máy tải 100% (hiện shimmer), chạy riêng xanh => flaky do tải. Golden Roborazzi 185 file còn lại khớp trên Windows. assembleDebug OK.
- B1: device QA xong (home, pair LAN, chat, terminal, cuộn 705 frame, landscape, font 1.3, offline stale, cold start 1.7s debug). Máy đã trả: timeout 600000, rotation 1, font 1.0, night no, reverse gỡ, gw dừng, màn tắt. .dev còn cài. Ảnh docs/qa/compose/H1/.
