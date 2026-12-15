# G8 QA (LG G8, Android 11, Compose debug `.dev`)

Ngày 2026-12-15. Máy: LG G8 `LMG820UM80eb23c5`, 1440x3120, 560dpi, locale vi. App `dev.ccm.orrery.remote` (Flutter của chủ nhân) không đụng. Chỉ cài `dev.ccm.orrery.remote.dev`.

## Cách chạy

- Build: `./gradlew -Porrery.skipRust=true :app:assembleDebug` (dùng sẵn `app/build/rust/jniLibs`, APK có `lib/arm64-v8a/libffi_remote.so`; không cần build Rust lại).
- Gateway: `fake_gateway` nguyên bản không có chat, không có data terminal lớn, role view. Dùng bản copy trong scratchpad (không sửa repo) thêm: hello `chat:1`, `role:full`, `caps`, pane `agent:claude`, `chat.watch` 12 item markdown, `ws.send` echo `chat.items`, pty.attach đổ thêm 10 000 dòng ANSI. Patch: `/private/tmp/claude-501/s/735000351143/scratchpad/g8-qa/keep/gateway-patch.diff` (nên đưa vào `apps/mobile/rust/tests/common` nếu chủ nhân muốn QA lại).
- `adb reverse tcp:47811`, `am start -e pairQr`, bấm Ghép đôi. QR có `127.0.0.1` nên phải đi đường USB extra.
- Quan sát bằng `uiautomator dump` + gfxinfo + pixel screenshot (uiautomator dump làm ẩn IME, đã tính).

## Kết quả

| # | Hạng mục | Kết quả |
|---|---|---|
| 1 | Cold start `am start -W` (debug, JIT) | 2203 / 2097 / 2096 ms chưa ghép; 2062 / 2040 / 2059 ms đã ghép. Logcat: 1.2s trống trước `NetworkSecurityConfig`, `Skipped 30 frames`, Davey 704ms |
| 1 | Cold start sau `cmd package compile -f -m speed` (giống release dexopt) | 403 / 380 / 371 ms, không Skipped / Davey |
| 1 | Warm start | 119 / 115 / 103 ms (HOT) |
| 2 | Home, workspace, chat home, terminal | Mở được, bố cục đúng |
| 2 | Gõ ASCII | Ô compose và gõ thẳng terminal đều nhận. IME bật: thanh nhập nằm trên bàn phím (pixel kiểm, `adjustResize` + imePadding đúng) |
| 2 | IME cài sẵn (`ime list -s`) | Chỉ `com.lge.ime` (Bàn phím LG, subtype Tiếng Việt + Tiếng Anh) và Google voice. Gboard có package nhưng chưa bật, không bật thay máy chủ nhân. Laban không có |
| 2 | Telex (LG Tiếng Việt) | Ô compose: `biệt` đúng. Gõ thẳng terminal: gateway nhận `việt` (v-i-e-e-j-t) đúng, composition không gửi byte lẻ. VNI chưa thử (LG không có chế độ VNI rõ), Gboard chưa thử |
| 2 | Scroll terminal 10 000 dòng | 50 vuốt (25 lên + 25 xuống) trong 2023 frame: janky 1 (0.05%), p50 5ms, p90 7ms, p99 9ms, missed vsync 0. Text view "Đọc output dạng văn bản" thấy đủ tới `line 09999` |
| 3 | Chat compose và gửi | Gõ `xin chao G8`, nút Gửi, bubble hiện, ô xoá. Markdown (heading, bold, code, list) render ổn. "Prompt đã lưu" báo lỗi tải vì gateway giả không có lệnh `prompts` |
| 3 | Dialog kit (đổi tên máy) | Card x 84..1356 trên màn 1440 = 24dp mỗi bên (363dp rộng): đúng. Chạm ngoài đóng được |
| 4 | Xoay ngang | Chat, Home, workspace không crash, state giữ. Lỗi top bar ở dưới (đã sửa) |
| 4 | Dark | Chat nền (13,13,16), workspace nền đen thuần (0,0,0) (token canvas dark), không crash. Contrast chữ chưa kiểm bằng mắt |
| 4 | Font scale 1.3 | Home, workspace, chat: bounds không chồng, không cắt |
| 5 | Gateway đứng hình (`kill -STOP`) | Banner Offline + "Nối lại sau 1 giây, lần thứ 2" sau khoảng 76s (liveness timeout); `kill -CONT` nối lại sau 3.8s |
| 5 | Gateway chết (`kill -9`) | Banner Offline sau khoảng 3.6s (grace 3s) |
| 5 | Mất tunnel rồi có lại (`adb kill-server`, reverse lại) | Offline rồi nối lại 1.8s sau khi tunnel có lại |
| 5 | Gateway khởi động lại process mới | "Bắt tay bảo mật thất bại" (gateway giả không giữ thiết bị, đúng kỳ vọng), phải ghép lại |

## Bug

Đã sửa (1):

- Landscape: `OrreryTopBar` chỉ có `statusBarsPadding`, không chừa nav bar bên phải (3 nút, 168px) và cutout trái 94px: icon "Session mới" nằm dưới nav bar, "Thêm" bị cắt. Sửa `MainActivity.kt`: bọc `AppNav` trong `Box` nền `Orrery.colors.canvas` + `windowInsetsPadding(safeDrawing.only(Horizontal))`. Kiểm lại trên máy: cả 2 icon hiện, list chừa cutout. `:app:testDebugUnitTest` 1093 test xanh.

Mở, chưa sửa (nhỏ, cần chủ nhân quyết):

1. Cold start debug 2.0s, `Skipped 30 frames`: do JIT + dex debug, AOT thì 380ms. Cần đo bản release + baseline profile (`ProfileInstaller` có chạy). Không phải lỗi code.
2. Lần chạm đầu vào ô soạn đôi khi không bật IME, chạm lần 2 mới bật (chưa tái hiện chắc chắn vì uiautomator làm ẩn IME khi kiểm). Nên chủ nhân thử tay.
3. Ô soạn có lúc có khoảng trắng đầu (`' abc'`), chưa rõ nguồn (có thể do `input text` + sentinel của DirectInput). Thử tay để xác nhận.
4. Liveness khi mạng treo là khoảng 76s mới hiện Offline (không phải 3s như khi socket đóng). Nếu muốn nhanh hơn thì giảm ping timeout.
5. Chưa kiểm bằng mắt: ảnh Roborazzi, dark mode terminal, VNI, Gboard, relay + tắt Wi-Fi (cổng P-A), danger dialog (gateway giả không có `dangerRules`), quyền camera quét QR thật.

## Dọn dẹp

Gateway dừng, `adb reverse` gỡ sạch, font 1.0, night no, auto-rotate bật lại, `screen_off_timeout` đặt 60000 (giá trị gốc không ghi lại, con đoán, chủ nhân chỉnh lại nếu khác), màn hình tắt, `.dev` còn cài (đang ghép với gateway đã chết). Ảnh giữ 4 tấm trong `/private/tmp/claude-501/s/735000351143/scratchpad/g8-qa/keep/`, ảnh tạm khác đã xoá.

## Lượt 2 (2026-12-15, G8 `.dev`, gateway giả vá lại từ `keep/gateway-patch.diff`)

Máy: cài đè `.dev` (không đụng app Flutter). Gốc đã ghi và đã trả: `screen_off_timeout=60000`, `accelerometer_rotation=1`, `font_scale=1.0`, `stay_on_while_plugged_in=0` (đổi tạm sang 3 khi đo, trả về 0), IME `com.lge.ime/.LgeImeImpl`.

| # | Việc | Kết quả |
|---|---|---|
| 1 | IME không bật khi chạm ô soạn | Không tái hiện được bằng `dumpsys input_method mInputShown`: chat 3 lần + 6 lần mở nhanh 0 đến 0.8s, chạm mép / viền / padding ô (7 điểm), terminal sau chu trình Gõ thẳng bật/tắt 4 vòng, field đã focus rồi Back rồi chạm lại: đều `true`. 1 lần duy nhất bật Gõ thẳng khi ô soạn đang focus mà IME đang ẩn thì `mInputShown=false` (lần chạy lại 3 lần đều true). Nguyên nhân khả dĩ trong code: (a) `DirectInput` gọi `focusManager.clearFocus()` ngay lần compose đầu với `active=false`, có thể xoá focus ô soạn vừa chạm; (b) `keyboard.show()` một lần ngay sau `requestFocus()` bị IME bỏ khi focus đang chuyển editor; (c) terminal: ô soạn `enabled=false` đến khi `attached`, chạm lúc đó không có tác dụng (thiết kế, không đổi). Đã sửa (a) và (b) và thêm `raiseImeOnTap` cho mọi `OrreryTextField` (pointer pass Initial, không consume, `show()` sau 60ms) |
| 2 | Ô soạn có khoảng trắng đầu | Code chat không có đường nào chèn khoảng trắng (`initial=""`, `insertPromptText` không thêm). Nguồn khả dĩ: IME LG (auto-space) hoặc sentinel 2 dấu cách của `DirectInput` bị IME mang sang ô soạn. Sửa chặn ở gốc: `FieldText.dropLeadingBlank` bỏ khoảng trắng / NBSP / ZWSP đầu khi ô đang rỗng (giữ selection + composition). Kiểm máy: `input text %sabc` ra `abc` |
| 3 | Offline khi gateway đứng hình | Trước 76s. Sau: ping mỗi 5s chỉ khi im lặng 4s, Dead khi im lặng hơn 10s (tick 5s nên max 15s). Đo `kill -STOP`: 8.9 / 10.6 / 16.1 / 9.3 / 16.0s (poll uiautomator 1.8s/lần nên cộng sai số 2s). `kill -CONT` nối lại. Backoff giữ nguyên |
| 4 | VNI / contrast | VNI: LG không có chế độ VNI, Gboard chưa bật, chưa thử. Contrast token (WCAG): dark ink 15-18, inkMuted 7.5-8.7, inkFaint 4.9-5.7, accentInk 7.9-9.2, error 6.5-7.6, idle 5.6-6.5, info 7.5-8.7; light inkFaint 5.2-6.1, accentInk 4.6-5.5: đều trên 4.5. Màu hard-code ngoài token chưa quét |

Test: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh (không record Roborazzi mới, không đổi hình). Test mới: `FieldInputTest` (tap focus + show, tap lại khi đã focus, disabled không show, bỏ khoảng trắng đầu), `DirectInputFocusTest`, `LinkRulesTest.beat*`, `MachineConnectionLifecycleTest.frozenPeerGoesOfflineWithinFifteenSeconds` / `busyLinkSendsNoKeepalivePings` (fake clock), cập nhật số ping 2 thành 6 trong 2 test keepalive.

Dọn: gateway dừng, `adb reverse` gỡ, setting khôi phục, màn hình tắt, `.dev` còn cài, ảnh tạm xoá hết.
