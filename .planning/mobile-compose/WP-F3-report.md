# WP MC-F3 report (xong 2026-12-16)

Làm tuần tự trong main tree, chưa commit. Đường dẫn dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`.

Trạng thái: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh, 1693 test, 0 fail. Chưa thử máy thật / GitHub thật / cài APK thật.

## Hành vi (port `update/*.dart`)

- `feature/update/domain/UpdateRules`: semver, `isNewerVersion`, `isAllowedDownload` (https, không userinfo, `github.com` hoặc `*.githubusercontent.com`), `parseDigest`, `parseRelease` (bỏ draft / prerelease, tag lạ), `pickApk` (ưu tiên `Orrery-Remote-<ver>.apk`, size 1 B .. 1 GiB, host hợp lệ), `shortNotes` (max 8 dòng, 600 ký tự), `shouldCheck` (12 giờ), `InstallMark` + `settleMarks` (pending 1 ngày, `lastUpdateTime` của package), `releaseToJsonString` / `releaseFromJson` (cache `update.found.v1`, kiểm lại host khi đọc). Key `update.*.v1` giữ nguyên Flutter.
- `UpdateController` (engine): `checkOnLaunch` (yên lặng, stamp theo version, bỏ qua trong 12 giờ), `checkNow` (hiện Checking / Offline / Failed / UpToDate), found cũ hiện banner ngay trước khi có mạng, `dismiss` nhớ theo version, `markInstalling` chỉ khi có digest, version hiệu lực = max(build, bản đã cài đánh dấu).
- `HttpReleaseFeed` (OkHttp, 10 s, body max 2 MiB, 404 = chưa có release, lỗi mạng = offline).
- Cài qua `apkinstall` (E3, tái dùng `ApkInstallFlow` + `AndroidApkInstaller`): `ApkInstallEntry.ReleasePanel(ReleasePackage)` mới, `RedirectApkSource` (tối đa 5 redirect, kiểm host GitHub trước mỗi request), `ApkInstallPanel` (progress, trạng thái, Tải và cài / Thử lại / Mở cài đặt / Huỷ; sai SHA xoá file, không cài). Panel chỉ hiện khi release có APK và có digest, thiếu thì hiện `upd_no_apk` / `upd_no_digest`.
- UI: banner đầu Home (`homeEntries(banner = ...)`, đặt ngoài LazyColumn để không đổi layout khi không có update) -> `UpdateRoute` (trang chứa tile); tile trong Settings qua `SettingsExtras.update` (đã có chỗ sẵn); `AppGraph.startHost` gọi `checkOnLaunch`.

## File mới

- `feature/update/{api/UpdateApi,domain/UpdateRules,engine/UpdateController,data/HttpReleaseFeed,ui/UpdateTile,di/{UpdateModule,UpdateEntries}}.kt`
- `feature/apkinstall/{data/RedirectApkSource,ui/ApkInstallPanel}.kt`
- Test: `feature/update/{UpdateRulesTest 11, UpdateControllerTest 9 + HttpReleaseFeedTest 5, UpdateUiTest 4 + 5 shot}`, `feature/apkinstall/RedirectApkSourceTest` (5). Ảnh `update_{available_dark_en,downloading_light_en,failed_dark_en,uptodate_light_en,available_light_vi}`.

## File sửa

`feature/apkinstall/{api/ApkInstallEntry,di/ApkInstallModule}.kt`, `feature/home/{di/HomeEntries,ui/HomeScreen}.kt`, `core/di/AppGraph.kt`, `core/nav/AppNav.kt`.

## Còn treo

- Repo feed vẫn `JLSoft-Together/Orrery` như Flutter; sau cutover cần release asset `Orrery-Remote-<ver>.apk` có `digest` sha256 từ GitHub.
- Chưa thử trên máy: tải GitHub thật, PackageInstaller (Android 14+ có thể chặn mở màn xác nhận khi app ở nền), `lastUpdateTime` sau khi cài đè.
- Không có tile Quick Settings riêng cho update (Flutter "tile" là thẻ trong trang cập nhật / Settings, đã port).
