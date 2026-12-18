# G2-INSTALLER báo cáo

Ngày 2026-12-18. Brief: `G2-INSTALLER.md`. Không chạy installer đã dựng trên máy này, không đóng / gỡ Orrery 4.1.0 đang chạy (PID 16000 / 17704 vẫn chạy sau mọi test), không đọc / ghi `%LOCALAPPDATA%\ccm`, keyring `Orrery`; registry `Uninstall\Orrery`, `Classes\agent-monitor`, `Run` chỉ ĐỌC để thiết kế. Chưa commit.

Trạng thái: DONE cho mục 1, 2 (phần dựng; phần ký dừng vì thiếu khoá), 3, 4. CHƯA KIỂM: cài đè lên Tauri 4.1.x thật (chỉ Sandbox / máy chủ nhân làm được, xem checklist G3).

## Phát hiện quan trọng trước khi sửa

1. WP-10.5 chưa từng đóng gói được: `apps/win/Packager.toml` có `installer-hooks`, `install-mode` (trong `[nsis]`) và bảng `[updater]`, cả ba không có trong config cargo-packager 0.11.8 (`#[serde(deny_unknown_fields)]`), `cargo packager` sẽ dừng ngay lúc đọc config. Khoá công khai updater vốn đã vào app lúc compile (`option_env!` ở host-core), bảng `[updater]` thừa.
2. cargo-packager không có hook `NSIS_HOOK_*` như Tauri: template của nó chỉ có `{{preinstall_section}}` (một Section trước Section Install), không có post-install / uninstall. `hooks.nsh` cũ không bao giờ được gọi.
3. cargo-packager và Tauri 4.x dùng CÙNG khoá uninstall (`Uninstall\${PRODUCTNAME}` = `Orrery`), cùng `Software\Orrery\Orrery` (thư mục cài), cùng thư mục mặc định `%LOCALAPPDATA%\Orrery`. Template gốc sẽ hiện trang "Already Installed, Uninstall before installing" và chạy `uninstall.exe /P` của Tauri KHÔNG có `/UPDATE`: Tauri xoá shortcut Start menu và giá trị `Run\Orrery` (autostart mất). Chế độ `/S` thì bỏ qua trang đó, chép đè, sót `web\` + `uninstall.exe` Tauri.
4. Template gốc tạo shortcut `Programs\Orrery\Orrery.lnk` (có thư mục), Tauri tạo `Programs\Orrery.lnk`: cài đè sẽ có 2 shortcut.
5. `hooks.nsh` cũ gọi `Orrery.exe --quit-running` trước khi cài: cả native lẫn Tauri 4.1 đều không có cờ này, lệnh đó sẽ MỞ app (hoặc chuyển tới bản đang chạy) chứ không đóng.
6. Lỗi gốc của template cargo-packager: gỡ scheme dùng `!if $R7 == ...` (so lúc dịch), không bao giờ xoá `agent-monitor`. Template cũng dùng `${BUNDLEID}` không định nghĩa.
7. Máy chủ nhân (đọc): `Uninstall\Orrery` DisplayVersion 4.1.0, `UninstallString` `"C:\Users\...\AppData\Local\Orrery\uninstall.exe"`, `InstallLocation` có ngoặc kép; `Run\Orrery` = `C:\...\Orrery\Orrery.exe --hidden` (không ngoặc kép); `Run\dev.ccm.monitor` và `Classes\agent-monitor` còn trỏ `C:\Program Files\Orrery\Orrery.exe` (đồ cũ bản Electron, file không còn); shortcut `Start Menu\Programs\Orrery.lnk`. Tauri uninstaller 4.1.0 dựng bằng tauri-cli 2.12.4: template (lấy từ `cargo-tauri.exe` 2.12.4 cùng bản) có `/UPDATE` giữ shortcut + `Run`, `/S` đóng app bằng Restart Manager, chỉ xoá dữ liệu khi người dùng tích ô (không có ở `/S`), và chỉ xoá `%LOCALAPPDATA%\dev.ccm.monitor`, không bao giờ đụng `ccm`.

## Đã đổi

| File | Nội dung |
|---|---|
| `apps/win/nsis/installer.nsi` (mới) | Template NSIS chép từ cargo-packager 0.11.8, bỏ comment. Thêm: `!include "@HOOKS@"`, `!define BUNDLEID`, `ORRERY_ONINIT` cuối `.onInit` (sau `RestorePreviousInstallLocation`), `ORRERY_SKIP_REINSTALL_PAGE` đầu `PageReinstall`, `NSIS_HOOK_PREINSTALL` trước `CheckIfAppIsRunning`, `NSIS_HOOK_POSTINSTALL` sau shortcut, `NSIS_HOOK_PREUNINSTALL` / `POSTUNINSTALL`. Bỏ trang Start Menu, shortcut `$SMPROGRAMS\${PRODUCTNAME}.lnk` như Tauri. Scheme chỉ ghi ở kênh stable; gỡ scheme dùng `${If}` (sửa lỗi 6). `/S --updated` không tạo lại shortcut Desktop đã xoá. `Var PassiveMode` dời sang hooks |
| `apps/win/nsis/hooks.nsh` (viết lại) | Xem mục "Cách phát hiện / gỡ Tauri". Không comment, chỉ ASCII. Giữ nguyên phần gỡ Electron (thành `OrreryRemoveElectron`), AUMID, giữ / khôi phục `Run\Orrery`, `--force-run`. Bỏ `--quit-running` |
| `apps/win/nsis/test/{harness,fake-uninstall,sleeper}.nsi` (mới) | Harness gọi từng hàm của hooks với khoá registry giả + tên process giả, uninstaller giả ghi lại tham số, process giả ngủ 60 giây |
| `apps/win/Packager.toml` | Bỏ `installer-hooks`, bỏ `[updater]`; `install-mode` thành `installer-mode` (khoá đúng của cargo-packager, bắt được khi đóng gói thử); thêm `[nsis] template = "@TEMPLATE@"` |
| `scripts/dist-native.mjs` | `winDirs.template`, `stageWin` render `installer.<kênh>.nsi` (`renderInstaller`, đường dẫn hooks dạng `\`: `!include` không tìm được đường dẫn `/`); `winPackagerVars` bỏ `UPDATER_PUBKEY`, `FEED_URL`; bước mới `packager-version` (ghim `PACKAGER_VERSION = 0.11.8`, sai bản thì dừng kèm lệnh cài); `signingPlan` (ký chỉ khi có cả `ORRERY_UPDATER_PUBKEY_<KÊNH>` và `ORRERY_UPDATER_KEY`, thiếu thì in tên biến thiếu); bước `feed` ghi thêm `latest.json` (qua `mergeFragments`) chỉ khi mảnh đã ký (`localFeed`), chưa ký thì xoá `latest.json` cũ và in lý do; bước `rename` xoá `.sig` cũ của lần dựng trước (không để chữ ký cũ lọt vào mảnh feed) |
| `scripts/dist-native.test.mjs` | Sửa test Packager / plan theo bước mới; thêm 7 test (ký, `latest.json`, ghim cargo-packager, template gọi đủ hook + thứ tự, cùng shortcut / khoá / thư mục với Tauri, hooks nhận Tauri + `/UPDATE` + deadline 60s, autostart) |
| `scripts/dist-native-nsis.test.mjs` (mới) | 6 test chạy thật bằng `makensis` (mục Test) |
| `scripts/version.mjs`, `scripts/version.test.mjs` | Bỏ kênh `tauri` (`CHANNELS` = preview, stable; `feed` luôn `feed-<kênh>`); env `ORRERY_CHANNEL=tauri` về preview như kênh lạ |
| `.github/workflows/release.yml` | Bỏ lựa chọn / nhánh `tauri` (input mặc định `preview`, bước check chạy cho mọi kênh) |
| `.github/workflows/desktop.yml` | `cargo install cargo-packager --version 0.11.8 --locked` |
| `.gitignore` | `apps/win/release/`, `apps/mac/release/` (dist-native ghi installer 40+ MB ở đó, trước chưa bị ignore) |
| `docs/qa/native/win-install-checklist.md` (mới) | Checklist G3 |
| `docs/qa/native/sandbox/{prepare.ps1,in-sandbox.ps1,orrery-install.wsb,orrery-install-gui.wsb}` (mới) | Thử cài đè trong Windows Sandbox (chủ nhân tự chạy) |
| `.code_index/dist-native.md`, `.code_index/_meta.md` | File mới, bất biến cài đè Tauri, ghim cargo-packager, ký |

Không sửa `apps/win/src/**`, `apps/core/**`.

## Cách phát hiện / gỡ Tauri (kênh stable)

1. `.onInit` (sau khi chọn `$INSTDIR` từ `Software\Orrery\Orrery`): đọc `Run\Orrery` vào `$OrreryRunBefore` (trước mọi bước gỡ), đọc cờ `--updated`, gọi `OrreryDetectLegacy`.
2. `OrreryDetectLegacy`: thử khoá `HKCU\...\Uninstall\Orrery` rồi `...\Uninstall\dev.ccm.monitor`. Nhận là Tauri khi: có đủ `DisplayVersion`, `UninstallString`, `InstallLocation`; phần trước dấu chấm đầu của version là số thuần và < 5 (`OrreryMajor`: `4.1.0` ra 4, `04.1` / `4a.1` / `abc` ra rỗng); `UninstallString` bỏ ngoặc kép (`OrreryUnquote`) bằng đúng `<InstallLocation>\uninstall.exe` (không phân biệt hoa thường); file đó có thật. Bản native 5.x ghi cùng khoá nhưng version 5 nên không bị nhận nhầm.
3. Nhận được thì `PageReinstall` bị bỏ qua (không chạy `/P` của template).
4. Section Install, `NSIS_HOOK_PREINSTALL` theo thứ tự:
   1. `OrreryCloseRunning` cho `$INSTDIR`: PowerShell CIM liệt kê `orrery.exe`, `orrery-core.exe`, `orrery-bridge.exe` có `ExecutablePath` bắt đầu bằng `<thư mục>\` (có `\` cuối nên `Orrery Preview`, `Orrery2` không dính; thư mục rỗng hoặc dưới 4 ký tự thì không chạy, PowerShell thêm 1 lớp chặn `exit 250`). Có process: cài có giao diện (không `/S`, không `/P`, không `--updated`) thì hỏi OK / Cancel, Cancel là `Abort`, chưa đổi gì; rồi `Stop-Process -Force`, chờ max 20 giây; còn sót thì `Abort`.
   2. Thư mục Tauri khác `$INSTDIR` thì đóng cả process ở đó.
   3. `OrreryRemoveLegacy`: `"<dir>\uninstall.exe" /S /UPDATE _?=<dir>` qua `CreateProcessW` + `WaitForSingleObject` max 60000 ms (`ORRERY_LEGACY_WAIT_MS`); quá hạn thì `TerminateProcess`, ghi `failed timeout`, cài đè tiếp. Mã 0 thì xoá `uninstall.exe` Tauri còn lại (chạy `_?=` không tự xoá được). Mã khác: ghi `failed <mã>`, cài đè tiếp. Dòng kết quả hiện ở trang tiến độ.
   4. Gỡ Electron như cũ. 5. `SetOutPath $INSTDIR` lại (phòng uninstaller đã xoá thư mục rỗng).
5. Rồi template: `CheckIfAppIsRunning`, chép file, scheme `agent-monitor` -> `"<dir>\Orrery.exe" "%1"`, khoá uninstall `Orrery` (DisplayVersion bản native), shortcut `Programs\Orrery.lnk` (AUMID `dev.ccm.monitor`).
6. `NSIS_HOOK_POSTINSTALL`: AUMID; `Run\Orrery` rỗng thì khôi phục `$OrreryRunBefore`; có Tauri thì ghi lại dạng `"<dir>\Orrery.exe" --hidden`.
7. Gỡ native: `un.OrreryProcs` đóng process trong thư mục (template chỉ đóng `Orrery.exe`, `orrery-core.exe` sẽ giữ file); không có ô xoá dữ liệu (`appdata-paths = []`); `POSTUNINSTALL` xoá AUMID, xoá `Run\Orrery` chỉ khi trỏ đúng exe (có hoặc không ngoặc kép).

Không đụng: `%LOCALAPPDATA%\ccm`, keyring, `HKCU\Software\Orrery` (giá trị thư mục cài, ghi lại cùng giá trị), `%LOCALAPPDATA%\dev.ccm.monitor`. Không `RMDir /r` nào trong hooks.

## Test (số thật, Windows, 18/12/2026)

| Lệnh | Kết quả |
|---|---|
| `node --test scripts/dist-native.test.mjs scripts/version.test.mjs scripts/dist-native-nsis.test.mjs` | 40 / 40 pass (dist-native 23, version 11, nsis 6) |
| `node --test scripts/*.test.mjs` | 201 test, 192 pass, 9 fail; 9 fail giống hệt danh sách có sẵn trong `DROP-TAURI-WEB-report.md` (external-paths, gate G0, lint-test-ids, native-arch-check, syntax-golden, OrreryFFI, instance-matrix, parseArgs `noLag`), không liên quan gói này. Trước gói: 187 test |
| `dist-native-nsis.test.mjs` chi tiết | `OrreryMajor` 8 ca + `OrreryUnquote` 5 ca đúng; nhận Tauri: không khoá, 4.1.0 (nhận), 5.0.0, version rác, uninstaller ngoài thư mục, uninstaller mất file (đều không nhận), khoá `dev.ccm.monitor` 4.0.9 (nhận); gỡ: tham số đúng `/S /UPDATE _?=<dir có dấu cách>`, chờ xong, xoá `uninstall.exe` còn sót; uninstaller trả 2: `failed 2`, không xoá gì; uninstaller treo 8 giây với deadline 3 giây: dừng ở khoảng 3,2 giây, `failed timeout`, file chưa bị xoá; đóng process: 2 process trong thư mục bị đóng, 3 process ngoài (thư mục `Orrery Preview`, thư mục `Orrery2` cùng tiền tố, exe khác tên trong cùng thư mục) còn sống; thư mục rỗng / `C:` bị chặn (`error`). Chạy 15,5 giây. Sau test: không còn khoá `OrreryHooksTest-*`, không còn process giả, Orrery 4.1.0 thật (PID 16000, 17704) vẫn chạy |
| Template thật qua cargo-packager 0.11.8 với binary giả (`.jin/g2/fake-pack.mjs`) | stable: `cargo packager` ra installer, `makensis -V2` trên `installer.nsi` đã render: 0 warning; preview: ra installer, 7 warning "not referenced" (biến / hàm chỉ dùng ở stable), 0 lỗi. Lần đầu bắt được lỗi thứ 2 của `Packager.toml`: `install-mode` không phải khoá hợp lệ (`installer-mode`), đã sửa + thêm test |
| Kiểm tĩnh (`dist-native.test.mjs`) | template không comment, gọi mỗi hook đúng 1 lần, thứ tự `PREINSTALL` < `CheckIfAppIsRunning` < chép file, `ORRERY_ONINIT` sau `RestorePreviousInstallLocation`; hooks chỉ ASCII, không comment, không `RMDir /r`, không đụng `ccm`, không `--quit-running` |

## Artifact đã dựng (stable thử, KHÔNG chạy trên máy này)

Dựng trong thư mục riêng `D:\work\_g2build` (xuất HEAD `54ae99c8` bằng `git archive` + file của gói này chép vào) để không đổi `apps/core/version.json` của repo và không tranh `target/` với agent FIX13C. `-j 4`, qua `run-capped.ps1` (6 / 8 core, max RAM 80%). Ổ D còn 324 GB trước khi dựng.

| File | Cỡ / giá trị |
|---|---|
| `D:\work\web\claude-code-monitor\apps\win\release\Orrery_Setup_5.0.0.exe` (bản chép; gốc ở `D:\work\_g2build\apps\win\release\`) | 35,7 MB (dưới mốc 70 MB), ProductName `Orrery`, ProductVersion / FileVersion `5.0.0`, không ký Authenticode (`NotSigned`, đúng C17), SHA-256 `bf6a9d229d4f98d31fcf08a2884de9ec4d49492dfc58f5211a33063bb1dfefcf` |
| `D:\work\web\claude-code-monitor\apps\win\release\latest.stable.windows.json` | mảnh feed: version 5.0.0, url `.../releases/download/v5.0.0/Orrery_Setup_5.0.0.exe`, sha256 như trên, `signature` rỗng |
| `latest.json` | KHÔNG ghi: mảnh chưa ký (`dist-native: latest.json not written, windows-x86_64 has no signature`) |
| `D:\work\_g2build\apps\win\target\packager\stable\{Orrery.exe 83,6 MB, orrery-core.exe 14,5 MB, orrery-bridge.exe 0,3 MB, hooks.stable.nsh, installer.stable.nsi, Packager.stable.toml}` | đầu vào đóng gói; `makensis -V2` trên `installer.nsi` đã render: 0 warning |

Thời gian: core release 10 phút 38 giây; `apps/win` release (LTO, 1 codegen unit) 20 phút 20 giây lần đầu, dựng lại 10 phút 24 giây (lượt 2 do `ORRERY_UPDATER_PUBKEY_STABLE` rỗng được đặt thành biến có giá trị rỗng, khác lượt 1 bỏ trống, `option_env!` coi là đổi); `cargo packager` 63 giây.

Lệch so với `node scripts/dist-native.mjs` nguyên bản:
- Bước `stage-resources` bị bỏ: sandbox của phiên này bị từ chối đọc `%LOCALAPPDATA%\Android\Sdk` (Permission denied) nên không tìm được `apksigner`. Dùng APK đã stage sẵn ở `resources/apk` của repo (`orrery-remote.apk` 39,5 MB, `version.txt` = `4.0.11`), không kiểm cert lần này. Các bước còn lại chạy đúng hàm `plan()` của `dist-native.mjs` qua `.jin/g2/run-steps.mjs`. Trên máy chủ nhân (không sandbox) chạy thẳng: `ORRERY_APK=<apk> JIN_MAX_THREADS=4 node scripts/dist-native.mjs --win --stable`.
- `version.txt` APK là 4.0.11 (Orrery Remote chưa có bản 5.0.0); `stageApk` của dist-native sẽ báo lệch nếu không có `ORRERY_APK`.
- Bộ NSIS của cargo-packager: trên máy này bước tự tải bị lỗi `os error 17` lúc đổi tên `%LOCALAPPDATA%\.cargo-packager\nsis-3.09` thành `NSIS` (thư mục mới tạo bị chuyển sang `D:\Users\dauph\AppData\Local\.cargo-packager\` bởi công cụ dời AppData của máy, đổi tên khác ổ). Đã dựng tay `%LOCALAPPDATA%\.cargo-packager\NSIS` = bản 3.09 đã tải + `ApplicationID.dll` (NSIS-ApplicationID.zip, cùng URL tool dùng) + `nsis_tauri_utils.dll` v0.2.1 (SHA-1 khớp `53a7cfae...` tool ghim). Còn sót `D:\Users\dauph\AppData\Local\.cargo-packager\nsis-3.09` (không cần nữa, xoá tay được).

## Cần chủ nhân cung cấp

1. Khoá updater stable (không tự tạo thay):
   - Cặp khoá ký gói update cargo-packager (minisign). Tạo trên máy chủ nhân: `cargo packager signer generate --path <đường dẫn>\orrery-stable.key` (hỏi mật khẩu; ra thêm file `.pub`). Giữ file khoá bí mật ngoài repo.
   - Lúc dựng: `ORRERY_UPDATER_PUBKEY_STABLE` = nội dung `.pub` (vào app lúc compile), `ORRERY_UPDATER_KEY` = nội dung khoá bí mật, `ORRERY_UPDATER_KEY_PASSWORD`. Trên CI: secret `ORRERY_UPDATER_KEY_STABLE`, `ORRERY_UPDATER_KEY_PASSWORD_STABLE`, repo variable `ORRERY_UPDATER_PUBKEY_STABLE` (tên đã có trong `desktop.yml`).
   - Bản dựng thử lần này KHÔNG có khoá công khai: app 5.0.0 này không kiểm / nhận được update, phải cài bản sau bằng tay. Muốn bản đầu tiên tự update được thì dựng lại sau khi có khoá.
2. Bộ cài Tauri 4.1.x cho Windows Sandbox: không có trên đĩa máy này; `prepare.ps1 -Download` tải `Orrery-Setup-4.1.1.exe` bằng `gh` (chủ nhân chạy), hoặc đưa đường dẫn `-Tauri`.
3. Bật Windows Sandbox (Windows Features) nếu muốn thử trước: máy này chưa có `WindowsSandbox.exe`.
4. Quyết định release stable: `release.yml` + `release-assets-check.mjs check` kênh stable vẫn BẮT có asset cầu 4.2.N (`bridge_tag`), mà Tauri đã bỏ nên sẽ không có 4.2.N. Cần chọn: bỏ yêu cầu cầu (máy 4.1.x cài tay bản 5 bằng bộ cài này) hoặc giữ. `release-assets-check.mjs` ngoài vùng gói này, chưa sửa.

## Checklist G3

`docs/qa/native/win-install-checklist.md`: chuẩn bị (thoát 4.1.x, robocopy backup `ccm`, ghi trạng thái registry), cài đè có giao diện (hộp đóng app, dòng "Tauri: removed", registry / thư mục / shortcut / scheme / Run sau cài), lần mở đầu (backup, nhập prefs, token), tray, deep link, dữ liệu cũ + hook + Telex + toast, tự khởi động, gỡ / cài lại (dữ liệu còn), update (khi có khoá), Windows Sandbox, quay về 4.1.

## Còn lại / rủi ro

- CHƯA KIỂM thật: cài đè lên Tauri 4.1.x thật (chỉ kiểm bằng harness + uninstaller giả, và kiểm tĩnh template). Hành vi `/UPDATE` của uninstaller Tauri đọc từ template tauri-cli 2.12.4, chưa chạy.
- `Run\dev.ccm.monitor` và `Classes\agent-monitor` cũ của Electron trên máy chủ nhân: scheme sẽ được ghi đè; `Run\dev.ccm.monitor` (trỏ file không còn) không bị xoá vì chỉ xoá khi gặp khoá uninstall Electron. Muốn dọn: xoá tay giá trị đó.
- host-core vẫn có `Channel::Tauri` (Rust, `apps/core` ngoài vùng).
- Bản dựng thử chạy `version.mjs --write --channel=stable` trong thư mục dựng riêng (`D:\work\_g2build`, xuất từ HEAD `54ae99c8` bằng `git archive`), repo chính không bị đổi `apps/core/version.json`. Chạy `dist-native` thẳng trong repo sẽ ghi `version.json` + `Version.xcconfig` (tracked) sang stable.
- `jobs()` mặc định `-j 6`; muốn `-j 4` đặt `JIN_MAX_THREADS=4`.

## Commit message đề xuất

```
feat(win): native installer replaces Tauri 4.x in place and keeps the data

- custom NSIS template from cargo-packager 0.11.8 with Orrery hooks:
  detect Tauri 4.x by the Orrery uninstall key, close the app running
  from the install dir (ask first in the UI), run its uninstaller with
  /S /UPDATE and a 60 s deadline, same folder, uninstall key and
  Start menu shortcut, keep autostart, agent-monitor:// on stable only
- Packager.toml drops keys cargo-packager rejects (installer-hooks,
  install-mode, [updater]); dist-native pins cargo-packager 0.11.8, signs
  only with both channel keys, writes latest.json only from signed
  fragments and never reuses an old .sig
- ignore apps/win/release and apps/mac/release
- drop the tauri release channel from version.mjs and release.yml
- harness tests run the hooks with makensis against a fake registry key,
  fake uninstaller and fake processes
- G3 checklist and a Windows Sandbox script for the owner
```

## Danh sách file

Sửa:
- `apps/win/nsis/hooks.nsh`
- `apps/win/Packager.toml`
- `scripts/dist-native.mjs`
- `scripts/dist-native.test.mjs`
- `scripts/version.mjs`
- `scripts/version.test.mjs`
- `.github/workflows/release.yml`
- `.github/workflows/desktop.yml`
- `.gitignore`
- `.code_index/dist-native.md`
- `.code_index/_meta.md`

Mới:
- `apps/win/nsis/installer.nsi`
- `apps/win/nsis/test/harness.nsi`
- `apps/win/nsis/test/fake-uninstall.nsi`
- `apps/win/nsis/test/sleeper.nsi`
- `scripts/dist-native-nsis.test.mjs`
- `docs/qa/native/win-install-checklist.md`
- `docs/qa/native/sandbox/prepare.ps1`
- `docs/qa/native/sandbox/in-sandbox.ps1`
- `docs/qa/native/sandbox/orrery-install.wsb`
- `docs/qa/native/sandbox/orrery-install-gui.wsb`
- `.planning/native-ui/wp/G2-INSTALLER-report.md`

Không commit: `.jin/g2/` (log build, script dựng, bản dựng giả để kiểm template).
