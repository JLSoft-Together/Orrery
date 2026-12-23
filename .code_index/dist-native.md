# Đóng gói native (WP-10.5 win, WP-10.7 mac)

## Đường vào
`npm run dist:native -- --win|--mac [--preview|--stable] [--preview-n=N] [--arch=arm64|x64] [--dry]` chạy `scripts/dist-native.mjs`. Mặc định kênh `stable` (hoặc env `ORRERY_CHANNEL`). `--dry` in từng bước + lệnh, không chạy gì. Import `scripts/phone-apk.mjs` (`daemonKit`, `stageApk`, `jobs`, `phoneBackend`); APK stage ở `resources/apk/` gốc repo.

## File chính
| File | Việc |
|---|---|
| `scripts/dist-native.mjs` | `parseArgs`, `channelInfo`, `installerName`, `dmgName`, `assetNameOk` / `legacyMatches`, `renderPackager`, `winPackagerVars`, `codesignPlan`, `isAdhoc`, `dmgLayoutScript`, `feedFragment`; `plan()` -> `winSteps` / `macSteps` (mỗi bước `{id,title,cmd,args,cwd,env}` hoặc `{js}`; mac gắn `spec` 1-8 = SPEC-06 9.2) |
| `scripts/dist-native.test.mjs` | test thuần (tên file, tham số, `jobs()`, Packager render, `signingPlan`, `localFeed`, ghim cargo-packager, kiểm tĩnh template + hooks, codesign, 8 bước mac) |
| `scripts/dist-native-nsis.test.mjs` | test chạy thật (chỉ Windows, cần `makensis`: `ORRERY_MAKENSIS`, `%LOCALAPPDATA%\.cargo-packager\NSIS` hoặc `%LOCALAPPDATA%\tauri\NSIS`): dịch `apps/win/nsis/test/{harness,fake-uninstall,sleeper}.nsi`, khoá giả `HKCU\Software\OrreryHooksTest-<pid>`, tên process giả `orreryg2t*.exe` (không đụng app thật) |
| `apps/win/Packager.toml` | config cargo-packager 0.11.8 (`deny_unknown_fields`: không có `installer-hooks`, không có `[updater]`), token `@X@`; script render ra `apps/win/target/packager/<kênh>/Packager.<kênh>.toml`; `[nsis] template` trỏ template đã render |
| `apps/win/nsis/installer.nsi` | template NSIS chép từ cargo-packager 0.11.8 (bỏ comment), thêm `!include "@HOOKS@"` + gọi `ORRERY_ONINIT`, `ORRERY_SKIP_REINSTALL_PAGE`, `NSIS_HOOK_{PRE,POST}INSTALL`, `NSIS_HOOK_{PRE,POST}UNINSTALL`; shortcut `$SMPROGRAMS\${PRODUCTNAME}.lnk` (như Tauri, không trang Start Menu); scheme chỉ ghi ở stable; sửa lỗi gốc `!if $R7` khi gỡ scheme; render ra `installer.<kênh>.nsi` (`renderInstaller`, đường dẫn hooks dạng `\`) |
| `apps/win/nsis/hooks.nsh` | biến + hàm: `OrreryProcs` (PowerShell CIM, chỉ process có `ExecutablePath` trong thư mục), `OrreryCloseRunning` (hỏi khi có giao diện), `OrreryRunWait` (CreateProcess + WaitForSingleObject, max `ORRERY_LEGACY_WAIT_MS` 60000, quá thì TerminateProcess), stable: `OrreryDetectLegacy` / `OrreryProbeLegacy` / `OrreryMajor` / `OrreryUnquote`, `OrreryRemoveLegacy` (`uninstall.exe /S /UPDATE _?=<dir>`), `OrreryRemoveElectron`; script ghép `nsisText(version)` lên đầu thành `hooks.<kênh>.nsh` |
| `apps/mac/App/Orrery.entitlements` | chỉ `app-sandbox=false`; `CODE_SIGN_ENTITLEMENTS` ở `project.yml` + codesign app |
| `apps/mac/App/Mo-lan-dau.txt` | vào dmg thành `Mở lần đầu.txt` |
| `.github/workflows/desktop.yml` job `native` | build native (không publish), tag `preview-v*` hoặc dispatch; chọn khoá updater theo kênh; tắt Preview sau G5 bằng repo variable `ORRERY_PREVIEW_OFF=true` (C13). Job `native-assets` chạy `check` + `merge` trên artifact |
| `scripts/release-assets-check.mjs` (+ `.test.mjs`, npm `release:check`) | `check` (port `pick_asset` của v4.0.0 / v4.1.0 = `pickLoose`, HEAD = `pickNative`; stable: 4.0 / 4.1 không chọn được asset nào (không còn asset cầu 4.2.N, máy 4.1.x lên native bằng bộ cài native cài đè), HEAD ra `Orrery_Setup_<v>.exe` / `Orrery_<v>_<arch>.dmg`; preview: không picker nào chọn được; asset nào khớp regex 4.x (gồm `Preview`) là lỗi), `merge`, `verify-feed` (url, sha256 so digest release + file tải về), `tag-version`, `sourceParity` (so với `pick.rs` ở tag / HEAD) |
| `.github/workflows/release.yml` | input `channel` preview / stable (kênh tauri bỏ 18/12); stable không còn input `bridge_tag`, chạy `check` trước `gh release create`; preview luôn `--prerelease --latest=false`; stable `make_latest` (cổng 45 ngày C15 do chủ nhân); sau publish kiểm `releases/latest` = `vX.Y.Z` |
| `.github/workflows/feed.yml` | `publish`: tải asset đã phát hành, kiểm sha256 (digest + mảnh), merge, ghi release `feed-<kênh>` (`--prerelease --latest=false`, giữ thêm `latest.<version>.json`); `yank`: đặt lại `latest.<version>.json` cũ thành `latest.json`, tuỳ chọn `draft_tag`; concurrency theo kênh |

## Bất biến
- Không ký Authenticode (C17). Ký gói update bằng `cargo packager signer sign` với `ORRERY_UPDATER_KEY` (+ `_PASSWORD`) của kênh, chỉ khi có cả `ORRERY_UPDATER_PUBKEY_<KÊNH>` (`signingPlan`); thiếu thì cảnh báo, không fail. Mảnh feed (`platformEntry`) luôn có `sha256`, chỉ có `signature` khi đã ký; `latest.json` local ghi cả khi chưa ký, chỉ bỏ khi thiếu sha256 hoặc `signature` rỗng (`localFeed`). `merge` / `verify-feed` cũng vậy. Preview và chính dùng 2 khoá khác nhau (secret `_PREVIEW` / `_STABLE` ở CI). Khoá công khai vào app lúc compile (`option_env!`) qua `buildKeyEnv`: chỉ khi sẽ ký (thiếu private key thì truyền rỗng = app không khoá, nhận bằng sha256), không qua Packager.
- cargo-packager ghim 0.11.8 (bước `packager-version`, `desktop.yml`): template NSIS chép từ bản này, đổi bản thì so lại template.
- Cài đè Tauri 4.x (stable): nhận bằng khoá uninstall `Orrery` / `dev.ccm.monitor` (major < 5, uninstaller = `<InstallLocation>\uninstall.exe`), đóng process trong thư mục, gỡ `/S /UPDATE` giữ shortcut + `Run`, không xoá dữ liệu; cùng thư mục, khoá uninstall, shortcut. Autostart đọc ở `.onInit` (trước trang gỡ), ghi lại dạng có ngoặc kép.
- Cùng khoá uninstall `Orrery` với Tauri nên trang "Already Installed" của template cũng thấy bản Tauri: `ORRERY_SKIP_REINSTALL_PAGE` bỏ trang khi đã nhận Tauri (tránh gỡ `/P` không `/UPDATE` làm mất `Run`).
- Mac ký ad-hoc (`codesign --force --sign -`, trong ra ngoài: orrery-core, orrery-bridge, app), không `--deep`, không hardened runtime, không notarize (C18); bước verify bắt buộc `Signature=adhoc`.
- Tên asset: `Orrery_Setup_<v>.exe`, `Orrery_Preview_Setup_<v>.exe`, `Orrery_<v>_<arm64|x64>.dmg`, `Orrery_Preview_<v>_<arm64|x64>.dmg`; không khớp regex lỏng 4.x (`legacyMatches`), Preview đúng kênh (`assetNameOk`). Label mac là `x64` (khớp `pick.rs::native_name`), không phải `x86_64`.
- Kênh chỉ đổi: productName, identifier, exe, AUMID, feed, khoá updater. Data dir, keyring, scheme, tên autostart `Orrery` dùng chung: chỉ bộ cài stable ghi scheme `agent-monitor` (Preview không cướp), hooks chỉ giữ / khôi phục giá trị Run `Orrery`.
- Gỡ Preview chỉ xoá `HKCU\Software\Classes\AppUserModelId\<AUMID của kênh mình>` (R1B-21).
- Không còn webview (16/12): không cài WebView2, không đóng `web/`; resource win = `apk/*`, `layout-daemon/ccm-project-model.gradle` (font nhúng trong binary); mac nhúng thêm vào `Contents/Resources` ở bước 4 trước khi ký.
- Mảnh feed `latest.<kênh>.<windows|arm64|x64>.json` ghi cạnh asset; `release-assets-check.mjs merge` ghép thành `latest.json` (`version`, `minOs` {windows 10.0.17763, macos 15.0}, `notes`, `pubDate`, `platforms`); `feed-entry.mjs` (WP-10.8) vẫn của mac updater.
- mac-core không có cờ `--arch`: chọn arch qua env `NATIVE_ARCH_ACTUAL`.

## Liên kết
`.planning/native-ui/SPEC-10-release-migration.md` (5.1, 5.3), SPEC-05 mục 8, SPEC-06 mục 9; `host-core-identity.md`; báo cáo `.planning/native-ui/wp/WP-10.5-10.7-report.md`.
