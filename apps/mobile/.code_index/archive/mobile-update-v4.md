# mobile: cập nhật trong app + Android (dời khỏi mobile.md)

- `lib/update/`: `update_rules.dart` (thuần: semver, `parseRelease`, `pickApk`, `shouldCheck` 12 giờ, key `update.lastCheck.v1.<version>`), `update_feed.dart` (GitHub `releases/latest`, repo public, không token), `update_source.dart` (theo redirect, host allow list).
- `update_controller.dart::updateProvider` (`checkOnLaunch` từ `main.dart`; nhớ bản tìm thấy ở `update.found.v1`, ẩn banner `update.dismissed.v1`), `update_panel.dart` dùng lại `ApkInstallFlow`, `update_tile.dart` trong Settings (chấm trên tab Settings qua `NavItem.dot`), `update_banner.dart` (banner đóng được ở Home + `UpdatePage`). Không digest thì không cài.
- Vòng lặp version: APK release có thể mang versionName cũ (4.1.1 dùng lại APK 4.0.11, chủ ý). Khi mở trình cài ghi `update.pending.v1`; lần mở sau nếu `PackageInfo.updateTime >= at` thì chuyển sang `update.installed.v1`, so version dùng `effectiveVersion` (max của versionName và bản đã cài). Pending quá 1 ngày bị bỏ.


## Android

- `network_security_config` (cleartext), minSdk 24, `MainActivity` (FlutterFragmentActivity), intent-filter `orrery-remote://m/`, https relay `/o/`, `SEND`; channel `attention`. iOS đã bỏ (iPhone dùng `apps/pwa`).
- Icon: `mipmap-*` ic_launcher / foreground / monochrome + `mipmap-anydpi-v26`, nền `@color/ic_launcher_background`; nguồn `apps/web/public/favicon.svg`.


## Test

- `test/support/` (fakes, ui_fakes, ui_samples), `connection_test`, `pairing_test`, `multi_machine*_test`, `push_*_test`, `integration_test` (tag `integration`, cần `cargo build --examples`).
- fake_async: không `await` `StreamSubscription.cancel()` của broadcast stream. F10: `share_*_test`. U2: `read_text_test`, `terminal_u2_test`. F11: `review_model_test`, `review_ui_test`. Update: `update_{rules,controller,panel}_test`.

