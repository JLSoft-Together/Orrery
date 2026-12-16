# Đóng gói native (WP-10.5 win, WP-10.7 mac)

## Đường vào
`npm run dist:native -- --win|--mac [--preview|--stable] [--preview-n=N] [--arch=arm64|x64] [--dry]` chạy `scripts/dist-native.mjs`. Mặc định kênh `stable` (hoặc env `ORRERY_CHANNEL`). `--dry` in từng bước + lệnh, không chạy gì. Thay `dist-tauri.mjs` cho bản native; `dist-tauri.mjs` còn lại cho Tauri 4.x (`daemonKit`, `stageApk`, `jobs` được import lại).

## File chính
| File | Việc |
|---|---|
| `scripts/dist-native.mjs` | `parseArgs`, `channelInfo`, `installerName`, `dmgName`, `assetNameOk` / `legacyMatches`, `renderPackager`, `winPackagerVars`, `codesignPlan`, `isAdhoc`, `dmgLayoutScript`, `feedFragment`; `plan()` -> `winSteps` / `macSteps` (mỗi bước `{id,title,cmd,args,cwd,env}` hoặc `{js}`; mac gắn `spec` 1-8 = SPEC-06 9.2) |
| `scripts/dist-native.test.mjs` | test thuần (tên file, tham số, `jobs()`, Packager render, hooks, codesign, 8 bước mac) |
| `apps/win/Packager.toml` | template cargo-packager, token `@X@`; script render ra `apps/win/target/packager/<kênh>/Packager.<kênh>.toml` |
| `apps/win/nsis/hooks.nsh` | `NSIS_HOOK_{PRE,POST}INSTALL`, `POSTUNINSTALL`; script ghép `nsisText(version)` (ORRERY_APP_ID, ORRERY_CHANNEL...) lên đầu thành `hooks.<kênh>.nsh` |
| `apps/mac/App/Orrery.entitlements` | chỉ `app-sandbox=false`; `CODE_SIGN_ENTITLEMENTS` ở `project.yml` + codesign app |
| `apps/mac/App/Mo-lan-dau.txt` | vào dmg thành `Mở lần đầu.txt` |
| `.github/workflows/desktop.yml` job `native` | build native (không publish), tag `preview-v*` hoặc dispatch; chọn khoá updater theo kênh |

## Bất biến
- Không ký Authenticode (C17). Ký gói update bằng `cargo packager signer sign` với `ORRERY_UPDATER_KEY` (+ `_PASSWORD`) của kênh; thiếu khoá thì cảnh báo, không fail. Preview và chính dùng 2 khoá khác nhau (secret `_PREVIEW` / `_STABLE` ở CI).
- Mac ký ad-hoc (`codesign --force --sign -`, trong ra ngoài: orrery-core, orrery-bridge, app), không `--deep`, không hardened runtime, không notarize (C18); bước verify bắt buộc `Signature=adhoc`.
- Tên asset: `Orrery_Setup_<v>.exe`, `Orrery_Preview_Setup_<v>.exe`, `Orrery_<v>_<arm64|x64>.dmg`, `Orrery_Preview_<v>_<arm64|x64>.dmg`; không khớp regex lỏng 4.x (`legacyMatches`), Preview đúng kênh (`assetNameOk`). Label mac là `x64` (khớp `pick.rs::native_name`), không phải `x86_64`.
- Kênh chỉ đổi: productName, identifier, exe, AUMID, feed, khoá updater. Data dir, keyring, scheme, tên autostart `Orrery` dùng chung: hooks không ghi scheme, chỉ giữ / khôi phục giá trị Run `Orrery`.
- Gỡ Preview chỉ xoá `HKCU\Software\Classes\AppUserModelId\<AUMID của kênh mình>` (R1B-21).
- Không còn webview (16/12): không cài WebView2, không đóng `web/`; resource win = `apk/*`, `layout-daemon/ccm-project-model.gradle` (font nhúng trong binary); mac nhúng thêm vào `Contents/Resources` ở bước 4 trước khi ký.
- Mảnh feed `latest.<kênh>.<windows|arm64|x64>.json` ghi cạnh asset; ghép thành `latest.json` thuộc WP-10.8 / 10.10 (`feed-entry.mjs`, `feed.yml`).
- mac-core không có cờ `--arch`: chọn arch qua env `NATIVE_ARCH_ACTUAL`.

## Liên kết
`.planning/native-ui/SPEC-10-release-migration.md` (5.1, 5.3), SPEC-05 mục 8, SPEC-06 mục 9; `host-core-identity.md`; báo cáo `.planning/native-ui/wp/WP-10.5-10.7-report.md`.
