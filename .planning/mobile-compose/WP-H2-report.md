# MC-H2 report: hiệu năng Compose (Windows + Galaxy A33)

Ngày 2026-12-17. Máy SM-A336E `RFCTB05YJWJ`, Android 16. Gateway giả (scratchpad `gw.exe`, port 47811, adb reverse). Không commit.

Trạng thái: PARTIAL. Code + đo thật xong; soak 8 giờ để chủ nhân chạy; có 1 SỰ CỐ ghi đè app (mục đầu).

## SỰ CỐ cần chủ nhân biết

Lúc 02:55:05 con chạy `adb install -r` APK `nonMinifiedRelease` mà applicationIdSuffix `.benchmark` chưa nhận (build type do plugin tạo bị `initWith` ghi đè suffix), nên APK mang applicationId `dev.ccm.orrery.remote` và đã GHI ĐÈ app đang cài trên A33 (versionName 4.1.1, cài từ 2026-11-20, nghi là bản Flutter). Data app giữ nguyên, nhưng code giờ là bản Compose benchmark. Con KHÔNG cài lại Flutter (cần chủ nhân quyết; `apps/mobile/build/app/outputs/flutter-apk/app-release.apk` còn trên máy dev, chưa rõ khớp bản cũ). Đã sửa gốc: suffix chuyển sang `androidComponents.finalizeDsl`, và từ đó mọi lần cài đều kiểm `aapt2 dump badging` (package phải là `.benchmark`) trước; Gradle `connected*AndroidTest` cũng chỉ cài `.benchmark` (kiểm bằng log). Gói `.benchmark` đã gỡ sau khi đo; `.dev` (H1) không đụng.

## Đã đổi

- `apps/android/settings.gradle.kts`, `build.gradle.kts`, `gradle/libs.versions.toml` (hot file): include `:baselineprofile`; plugin `com.android.test` + `androidx.baselineprofile` 1.5.0; lib macrobenchmark 1.5.0, uiautomator 2.4.0, profileinstaller 1.4.1, metrics-performance (JankStats) 1.0.0.
- `apps/android/app/build.gradle.kts` (hot file): plugin baselineprofile, `baselineProfile { mergeIntoMain, saveInSrc }`, `JANK_LOG` BuildConfig (true ở debug + benchmark, false ở release), `finalizeDsl` cho `benchmarkRelease` / `nonMinifiedRelease`: suffix `.benchmark`, ký debug key, `JANK_LOG=true`; 2 dependency (profileinstaller, metrics-performance).
- `apps/android/baselineprofile/` (module mới): `OrreryDrive.kt` (tắt app lock, ghép QR, mở home / chat / terminal / diff bằng UiAutomator), `BaselineProfileGenerator`, `StartupBenchmarks` (None vs Partial BaselineProfile), `ScrollBenchmarks` (chat / terminal / diff).
- `apps/android/app/src/main/generated/baselineProfiles/baseline-prof.txt`: profile sinh từ A33 (36090 dòng, 3.9 MB; chat 1293, terminal 824, home 479, diff 115 dòng).
- `core/perf/JankBook.kt`, `core/perf/JankTracker.kt`, test `JankBookTest` (2 test): gom frame theo màn, log tag `JankStats`, flush mỗi 10 s + khi pause. `TrackJank("chat" | "terminal" | "diff")` trong `ChatScreen`, `TerminalPaneScreen`, `DiffScreen`, `DiffPagerScreen`; `MainActivity` attach / pause / resume. Chỉ bật khi `BuildConfig.JANK_LOG`; không gửi đi đâu.
- `apps/android/tool/soak.mjs` + `soak.test.mjs` (3 test): đo PSS định kỳ.

## Số đo (A33, benchmarkRelease = R8 minify + profile, ký debug key)

Cold start (`StartupMode.COLD`, 12 vòng, timeToInitialDisplay, ms):

| CompilationMode | min | p50 | p90 | max |
|---|---|---|---|---|
| None | 569.6 | 615.6 | 671.8 | 695.5 |
| Partial(BaselineProfile) | 501.7 | 573.2 | 660.8 | 731.6 |

Chênh p50 -42 ms (~7%), p90 -11 ms; nhiễu lớn (1 vòng BP 732 ms). Đã dưới 1 s ở cả hai (chỉ tiêu release < 1 s đạt trên máy này). Chưa đo timeToFullDisplay (app chưa gọi `reportFullyDrawn`).

Cuộn (FrameTimingMetric, 8 vòng, Partial BP, 2 lần vuốt qua lại):

| Màn | frameCount p50 | frameDurationCpu P50 / P90 / P99 (ms) | frameOverrun P50 / P90 / P99 (ms) |
|---|---|---|---|
| chat | 94.5 | 6.4 / 12.4 / 30.9 | -3.5 / 3.1 / 22.2 |
| terminal | 52.5 | 7.1 / 10.2 / 13.5 | -2.0 / 0.8 / 4.1 |
| diff | 152.5 | 6.5 / 9.9 / 25.6 | -2.0 / 1.5 / 18.3 |

Jank % (JankStats, logcat `JankStats`, gom nhiều lần chạy):

| Màn | nonMinified (lúc sinh profile) | benchmarkRelease |
|---|---|---|
| chat | 11 / 1631 frame = 0.67% | 1 / 101 = 0.99% (ít mẫu, process bị kill trước flush) |
| terminal | 1 / 416 = 0.24% (p99 flush ~107 ms, là lúc mở màn đổ 3000 dòng) | 1 / 47 = 2.1% (ít mẫu) |
| diff | 1 / 626 = 0.16% | 0 / 814 = 0.00% |

Mẫu benchmarkRelease của chat / terminal ít vì mỗi vòng kill process sớm; số tin cậy hơn là cột nonMinified + FrameTiming. Sàn: màn terminal mở có frame đầu 90 đến 130 ms (parse + vẽ 3000 dòng), đã biết từ H1.

PSS 15 phút (`dumpsys meminfo`, mỗi 60 s, benchmarkRelease, terminal mở, vuốt mỗi 60 s, 16 mẫu): 104.5 MB lúc t=0, 110.0 MB lúc t=61 s, max 110.1 MB, 109.3 MB lúc t=925 s; median 110.0 MB. Tăng ban đầu +5.5 MB (nạp màn terminal), sau đó phẳng (từ t=61 s đến hết: -0.7 MB); không thấy leak trong 15 phút. Slope tổng 322 KB/phút do mẫu đầu, KHÔNG phải xu hướng. Soak 8 giờ CHƯA KIỂM (lệnh bên dưới).

## Test

- `./gradlew :app:testDebugUnitTest`: 1709 test, 1 skipped, 0 lỗi (gồm JankBookTest).
- `./gradlew :app:generateBaselineProfile` (A33): xanh, 6m32s.
- `./gradlew :baselineprofile:connectedBenchmarkReleaseAndroidTest` (A33): xanh, 14m26s, 7 test chạy, 1 skipped (generator ở variant benchmark), R8 minify không vỡ app.
- `node --test apps/android/tool/soak.test.mjs`: 3 pass. `node --test apps/android/tool/*.test.mjs`: 9 / 10, lỗi sẵn có `arb2xml converts the real arb` (đường dẫn `F:\F:\...apps\mobile\lib\l10n\app_en.arb`), không do gói này.

## Lệnh chạy lại

Mỗi lần chạy Gradle gỡ app sau test nên data (ghép đôi) mất, mà QR của gateway giả dùng 1 lần: restart gateway lấy QR mới trước mỗi lần chạy. Cần `ANDROID_SERIAL=RFCTB05YJWJ` (có emulator cắm cùng lúc), env như CLAUDE.md máy này.

```
./gradlew -Porrery.abis=arm64-v8a -Dorg.gradle.workers.max=8 :app:generateBaselineProfile "-Pandroid.testInstrumentationRunnerArguments.orreryQr=<qr>"
./gradlew -Porrery.abis=arm64-v8a -Dorg.gradle.workers.max=8 :baselineprofile:connectedBenchmarkReleaseAndroidTest "-Pandroid.testInstrumentationRunnerArguments.orreryQr=<qr>"
```

Soak 8 giờ (cài `.benchmark` APK từ `app/build/outputs/apk/benchmarkRelease/`, ghép đôi, mở terminal, màn không tắt):

```
node apps/android/tool/soak.mjs --serial <serial> --package dev.ccm.orrery.remote.benchmark --minutes 480 --interval 60 --swipe --out soak8h.txt
```

## Hạn chế / treo

- Kịch bản UI dùng chuỗi tiếng Việt (máy vi-VN) và gateway giả có vá (`chat.*`, `role: full`, 3000 dòng PTY, `git.diff` 20 hunk, ở scratchpad, chưa đưa vào repo). Đề xuất đưa gateway vá vào `apps/android/tool/` (H1 đã đề xuất).
- Gateway giả không có desktop thật: số đo là phía phone, không gồm latency mạng / relay.
- Profile sinh từ build nonMinified; đã kiểm chạy được ở benchmarkRelease nhưng chưa so APK release ký key thật (không build).
- JankStats bật cả ở build `debug`; log chỉ ra logcat.
- `app lock` mặc định bật bắt kịch bản phải tắt qua UI (đã ghi ở H1).
