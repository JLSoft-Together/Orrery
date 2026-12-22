# mac-run: Run pane M5 (config, build, release, cài APK)

Module `apps/mac/Sources/FeatureRun`. Log / device / Devices cũ: `mac-tools.md`.

| Việc | File |
|---|---|
| Sheet đang mở (`RunSheet`), mở / đóng, bỏ khi đổi `cwd` | `RunModel+Sheets.swift`, `RunToolbar.swift::RunSheetHost` |
| Sửa / thêm / xoá config, nhập từ project | `RunConfigDraft.swift` (`SecretMask`), `RunConfigEditor.swift`, `RunConfigDialog.swift` |
| Problem bar, mở file:dòng | `RunProblems.swift`, `ProblemBar.swift`, `Router/AppModel+Problems.swift`, `FeatureFiles/Model/FilesModel+Reveal.swift` |
| Kiểm bản build, lịch sử, so build, so APK | `BuildModel.swift`, `BuildFormat.swift`, `BuildDialog.swift` |
| Release check, build release, giả lập | `ReleaseModel.swift`, `ReleaseDialog.swift` |
| Cài APK (Devices) | `DeviceInstall.swift`, `DeviceInstallView.swift` |
| Test | `FeatureRunTests/RunM5Tests.swift`, `SceneSnapshotTests/RunM5SceneTests.swift` |

## Invariant

- Lưu config: đọc lại `ccm:run-configs` trước, khác bản đã nạp (hoặc đã xoá) thì không ghi, báo conflict.
- Giá trị env: mask mặc định; `RunConfigDraft` che cả `description` / mirror. Lệnh / args trong màn nhập đi qua `SecretMask.command`.
- Build release chỉ sau confirm và `green`; `ReleaseBuildModel` nhớ session event đến trước reply của start.
- Cài APK: không tự gỡ app; lỗi chữ ký / hạ version thì mời Gỡ rồi cài lại (M12a).
- Chuỗi: `buildCheck.*`, `buildCompare.*`, `apkSize.*`, `releaseCheck.*` lấy từ catalog `ui-base` qua `HostL10n`; chuỗi riêng mac tiền tố `m5.`.

## Cài lại, file trong log, banner Files (M12a)

- `DeviceReinstall.swift`: nút chỉ hiện khi cài lỗi chữ ký / hạ version (APK); `ccm:dev-reinstall`, core hỏi confirm, app không hỏi. Mã lỗi cài sau khi gỡ báo "đã bị gỡ"; timeout / offline báo "không rõ".
- `RunLogRefs.swift`: `ProjectPath.inside` (chặn `..`, symlink ra ngoài) và `LogRef` cho run không phải flutter / android, dùng `term_find_links`; không gắn mức lỗi.
- `Router/FilesPane.swift`: `ProblemBar` trên pane Files; `AppModel+Problems.swift` chỉ mở file trong project.
- Test: `FeatureRunTests/RunM12Tests.swift`.

## Problem bar cho config custom (M13a)

FFI `terminalProblems` (`ffi-swift/src/term_problems.rs`) qua `OrreryBridge/TerminalProblems.swift`. `RunProblems` gom log của config không phải flutter / android (max 5000 dòng, 2000 ký tự), `RunModel+Scan.swift` quét sau 500ms ngoài main, bỏ kết quả cũ theo `generation`, chỉ nhận file trong thư mục chạy, message đã che secret.

## Chưa có

- Verify chữ ký release, gửi release qua Telegram / USB từ hộp Build release. `ccm:build-event` không có nơi dùng (Windows cũng không).

## Công cụ dự án (N1, 2026-12-23)

| Việc | File |
|---|---|
| Toolchain / SDK, scripts, env, i18n, thư viện | `{Toolchain,Scripts,Env,I18n,Libs}Model.swift`, `ToolDialogs.swift`, `RunText.swift` |
| FFI lib_versions + http_file | `ffi-swift/src/{run_tools_ffi,http_ffi}.rs`, `OrreryBridge/RunToolsCore.swift` |
| Check dự án (Run và pane Files) | `CheckStore.swift`, `CheckStrip.swift`, `RunModel+Problems.swift` |
| Ghim / xoá lịch sử, gửi APK sang điện thoại | `RunModel+History.swift`, `ReleaseModel+Send.swift` |
| Panel HTTP (file `.http` / `.rest`, pane Files) | `FeatureFiles/{Model/HttpPanelModel,Views/HttpPanel}.swift`, `Router/FilesPane.swift` |
| Test | `RunN1Tests.swift`, `HttpPanelTests.swift`, `RunN1SceneTests.swift` |

- Giá trị env: chỉ giữ 1 giá trị đã hiện, xoá khi đóng sheet (`RunModel.sheet` didSet) hoặc kiểm lại; reply muộn bị bỏ.
- `ccm:libs-check` / `libs-vulns` chỉ gọi khi bấm Kiểm tra phiên bản.
- HTTP: core hỏi confirm, app không hỏi. Header nhạy cảm và cookie che; body và URL không log, không lưu.
- App confirm: đặt SDK, xoá lịch sử, gửi APK.

Chụp màn hình nhiều thiết bị (MAC-N3): `ShotsModel` / `ShotsDialog` / `ShotsTypes`, menu build của `RunToolbar`. Theo `apps/win/src/features/run/shots*.rs`: max 3 máy Android ready; biến thể khác "Giữ nguyên" hỏi 1 lần rồi `dev-variant` apply -> chụp -> restore; đóng hộp thì vẫn restore và dừng build; "Build, cài rồi chụp" đi qua `run-start buildOnly` -> `dev-install` -> `dev-open-app`. `load` luôn `dev-variant sweep`.
