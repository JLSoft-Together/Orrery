# mobile: khởi động an toàn + skeleton (archive)

## Khởi động an toàn + skeleton

- `lib/main.dart::launchApp`: `runBootSteps` (`lib/app/boot.dart`) chạy rust 10s, host 10s, lock 5s (bắt buộc), push 3s (tuỳ chọn, null = tắt push). Hỏng / quá hạn thì `BootFailedApp` (nút Thử lại gọi lại `launchApp`, chuỗi qua `bootFailedTitle/Body/Retry`, lấy locale máy vì chạy trước MaterialApp). `host.startAll` chạy nền sau `runApp` (`runCapped` 60s). `RustLib.init` lần 2 ném `StateError` thì bỏ qua.
- Hook lỗi: `installBootErrorHooks` (`FlutterError.onError`, `PlatformDispatcher.onError` trả true, `ErrorWidget` gọn khi release). Sink chỉ `developer.log` tên kiểu + stack, không message (tránh lộ secret). Test phải `restore()`.
- Module jin-library (ghi `.jin/lib.json`, sửa tay): `flutter/app-bootstrap@1.0.0` chỉ `lib/core/bootstrap/{boot_retry,boot_errors,boot_failed_app}.dart` (bỏ `AnalyticsErrorSink`, prefs, system_ui, bootstrap.dart); `flutter/motion-kit@0.2.0` chỉ `shimmer.dart` -> `lib/ui/kit/shimmer.dart` (dùng `reduceMotion(context)` + token `raised/line`).
- `lib/ui/kit/skeleton.dart`: `SkeletonLines` (queue chưa sync dùng `SkeletonRows`, run log + file viewer dùng `SkeletonLines`). Reduce motion thì tĩnh.
- Test: `test/boot_test.dart`.
